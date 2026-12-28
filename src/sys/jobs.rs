//! Bounded frame compression. Workers own their input, history and scratch
//! state. Only the submitting thread writes to the caller's destination.
use super::*;
use std::collections::VecDeque;
use std::sync::{mpsc, Mutex};
use std::thread;

#[derive(Default)]
struct Job {
    input: Vec<u8>,
    prefix: usize,
    raw: bool,
    output: Vec<u8>,
}

impl Job {
    fn compress(&mut self, stream: &mut FrameStream, prefs: &FramePrefs, dict: Option<&CDictCtx>) {
        let (history, content) = self.input.split_at(self.prefix);
        let block_size = block_max_size(prefs.block_size_id);
        self.output
            .resize(blocks_bound(content.len(), block_size, prefs), 0);
        let written = if !self.raw
            && !prefs.block_independent
            && dict.is_none()
            && prefs.compression_level >= LZ4HC_CLEVEL_MIN
        {
            // The whole linked job is contiguous. Borrow the prefix and all
            // earlier blocks in place instead of rebuilding a history buffer
            // for each block as required for arbitrary streaming input.
            let level = prefs.compression_level;
            let hc = stream.hc.get_or_insert_with(HcStreamCtx::boxed);
            hc.reset_fast(level);
            hc.init_internal(self.input.as_ptr() as usize);
            hc.end = hc.end.wrapping_add(self.input.len());
            let mut window = HcWindow {
                tables: &mut hc.tables,
                offset: hc.dict_limit as u32,
                low: 0,
                base: 0,
                attached: None,
            };
            window
                .tables
                .load(history, window.offset, is_mid_level(level));
            let offset = window.offset;
            let mut end = self.prefix;
            make_blocks(&mut self.output, content, block_size, prefs, |src, dst| {
                let start = end;
                end += src.len();
                // Keep the same 64 KiB lookback as the streaming path.
                let base = start.saturating_sub(LZ4_HISTORY_MAX);
                window.offset = offset + base as u32;
                hc_compress(
                    &mut window,
                    &self.input[base..end],
                    dst,
                    start - base,
                    level,
                    prefs.favor_dec_speed,
                    false,
                )
                .map(|(len, _)| len)
            })
        } else {
            if !self.raw {
                if history.is_empty() {
                    stream.start(prefs, dict, None);
                } else {
                    stream.start(prefs, None, Some(history));
                }
            }
            make_blocks(&mut self.output, content, block_size, prefs, |src, dst| {
                if self.raw {
                    None
                } else {
                    stream.compress(prefs, dict, src, dst)
                }
            })
        }
        .expect("job output has worst-case capacity");
        self.output.truncate(written);
    }
}

struct Work {
    job: Job,
    result: mpsc::Sender<Job>,
}

enum Slot {
    Running(mpsc::Receiver<Job>),
    Ready(Job),
}

pub(super) struct FrameJobs {
    job_size: usize,
    filling: Job,
    recycled: Vec<Job>,
    ordered: VecDeque<Slot>,
    emitted: usize,
    limit: usize,
    sender: Option<mpsc::Sender<Work>>,
    receiver: Arc<Mutex<mpsc::Receiver<Work>>>,
    workers: Vec<thread::JoinHandle<()>>,
    allocated: usize,
}

impl FrameJobs {
    pub(super) fn new(prefs: &FramePrefs) -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            job_size: frame_job_size(block_max_size(prefs.block_size_id)),
            filling: Job::default(),
            recycled: Vec::new(),
            ordered: VecDeque::new(),
            emitted: 0,
            limit: prefs.nb_workers.min(LZ4F_getMaxNbWorkers()) as usize,
            sender: Some(sender),
            receiver: Arc::new(Mutex::new(receiver)),
            workers: Vec::new(),
            allocated: 0,
        }
    }

    pub(super) fn size(&self, prefs: &FramePrefs) -> usize {
        let state_size = if prefs.compression_level < LZ4HC_CLEVEL_MIN {
            size_of::<EncodeStreamCtx>()
        } else {
            size_of::<HcStreamCtx>()
        };
        size_of::<Self>()
            + self.allocated
            + self.workers.len() * state_size
            + self.ordered.capacity() * size_of::<Slot>()
            + self.recycled.capacity() * size_of::<Job>()
    }

    pub(super) fn content_size(&self) -> usize {
        self.filling.input.len() - self.filling.prefix
    }

    pub(super) fn pending(&self) -> bool {
        !self.ordered.is_empty()
    }

    fn spawn(&mut self, prefs: FramePrefs, dict: Option<Arc<CDictCtx>>) {
        let queue = Arc::clone(&self.receiver);
        let worker = thread::Builder::new()
            .name("lz4-frame".into())
            .spawn(move || {
                let mut stream = FrameStream::default();
                loop {
                    // Release the queue lock before starting compression.
                    let next = queue.lock().unwrap().recv();
                    let Ok(mut work) = next else { break };
                    work.job.compress(&mut stream, &prefs, dict.as_deref());
                    let _ = work.result.send(work.job);
                }
            });
        match worker {
            Ok(worker) => self.workers.push(worker),
            Err(_) => self.limit = self.workers.len(),
        }
    }

    fn buffer(&mut self, prefs: &FramePrefs) -> Job {
        if let Some(job) = self.recycled.pop() {
            return job;
        }
        let input = Vec::with_capacity(
            self.job_size
                + if prefs.block_independent {
                    0
                } else {
                    LZ4_HISTORY_MAX
                },
        );
        let output = Vec::with_capacity(blocks_bound(
            self.job_size,
            block_max_size(prefs.block_size_id),
            prefs,
        ));
        self.allocated += input.capacity() + output.capacity();
        Job {
            input,
            output,
            ..Job::default()
        }
    }

    pub(super) fn submit(
        &mut self,
        stream: &mut FrameStream,
        prefs: &FramePrefs,
        dict: Option<&Arc<CDictCtx>>,
        last: bool,
    ) -> Result<(), usize> {
        if self.content_size() == 0 {
            return Ok(());
        }
        let mut job = std::mem::take(&mut self.filling);
        // The next job needs the uncompressed prefix, so it can start
        // before any earlier job has finished.
        if !prefs.block_independent {
            self.filling = self.buffer(prefs);
            let keep = job.input.len().min(LZ4_HISTORY_MAX);
            self.filling
                .input
                .extend_from_slice(&job.input[job.input.len() - keep..]);
            self.filling.prefix = keep;
        }
        if self.limit > 0
            && self.workers.len() < self.limit
            && self.workers.len() <= self.ordered.len()
            && !(last && self.ordered.is_empty())
        {
            self.spawn(*prefs, dict.cloned());
        }
        if self.workers.is_empty() {
            job.compress(stream, prefs, dict.map(Arc::as_ref));
            self.ordered.push_back(Slot::Ready(job));
        } else {
            let (result, ready) = mpsc::channel();
            self.sender
                .as_ref()
                .unwrap()
                .send(Work { job, result })
                .map_err(|_| ERROR_GENERIC)?;
            self.ordered.push_back(Slot::Running(ready));
        }
        Ok(())
    }

    // Updates emit whole jobs. Flush and end may split a job over
    // arbitrarily many destination buffers.
    fn emit_one(&mut self, dst: &mut [u8], wait: bool, partial: bool) -> Result<usize, usize> {
        let Some(slot) = self.ordered.front_mut() else {
            return Ok(0);
        };
        if let Slot::Running(rx) = slot {
            let job = if wait {
                rx.recv().map_err(|_| ERROR_GENERIC)?
            } else {
                match rx.try_recv() {
                    Ok(job) => job,
                    Err(mpsc::TryRecvError::Empty) => return Ok(0),
                    Err(mpsc::TryRecvError::Disconnected) => return Err(ERROR_GENERIC),
                }
            };
            *slot = Slot::Ready(job);
        }
        let Slot::Ready(job) = slot else {
            unreachable!()
        };
        let remaining = &job.output[self.emitted..];
        if !partial && remaining.len() > dst.len() {
            return if wait {
                Err(ERROR_DST_TOO_SMALL)
            } else {
                Ok(0)
            };
        }
        let n = remaining.len().min(dst.len());
        dst[..n].copy_from_slice(&remaining[..n]);
        self.emitted += n;
        if self.emitted == job.output.len() {
            let Some(Slot::Ready(mut job)) = self.ordered.pop_front() else {
                unreachable!()
            };
            self.emitted = 0;
            job.input.clear();
            job.output.clear();
            job.prefix = 0;
            self.recycled.push(job);
        }
        Ok(n)
    }

    pub(super) fn emit(
        &mut self,
        dst: &mut [u8],
        wait: bool,
        partial: bool,
    ) -> Result<usize, usize> {
        let mut pos = 0;
        while self.pending() {
            let n = self.emit_one(&mut dst[pos..], wait, partial)?;
            if n == 0 {
                break;
            }
            pos += n;
        }
        Ok(pos)
    }

    pub(super) fn update(
        &mut self,
        stream: &mut FrameStream,
        prefs: &FramePrefs,
        dict: Option<&Arc<CDictCtx>>,
        dst: &mut [u8],
        mut src: &[u8],
        raw: bool,
    ) -> Result<usize, usize> {
        let mut pos = 0;
        if self.content_size() != 0 && self.filling.raw != raw {
            self.submit(stream, prefs, dict, false)?;
        }
        while !src.is_empty() {
            if self.content_size() == 0 {
                // Backpressure bounds input and output storage even when the
                // oldest job is much slower than all subsequent jobs.
                if self.ordered.len() > 2 * self.limit {
                    pos += self.emit_one(&mut dst[pos..], true, false)?;
                }
                if self.filling.input.capacity() == 0 {
                    self.filling = self.buffer(prefs);
                }
                self.filling.raw = raw;
            }
            let n = src.len().min(self.job_size - self.content_size());
            self.filling.input.extend_from_slice(&src[..n]);
            src = &src[n..];
            if self.content_size() == self.job_size {
                self.submit(stream, prefs, dict, prefs.auto_flush && src.is_empty())?;
            }
        }
        if prefs.auto_flush {
            self.submit(stream, prefs, dict, true)?;
        }
        Ok(pos + self.emit(&mut dst[pos..], prefs.auto_flush, false)?)
    }
}

impl Drop for FrameJobs {
    fn drop(&mut self) {
        self.sender.take();
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}

#[cfg(all(test, not(target_family = "wasm")))]
#[test]
fn launches_workers_on_demand_and_drains_in_order() {
    let prefs = FramePrefs {
        nb_workers: 2,
        block_size_id: 4,
        ..Default::default()
    };
    let mut jobs = FrameJobs::new(&prefs);
    assert!(jobs.workers.is_empty());
    let mut stream = FrameStream::default();
    let src = vec![42; 3 * jobs.job_size + 1];
    assert_eq!(
        jobs.update(&mut stream, &prefs, None, &mut [], &src, false),
        Ok(0)
    );
    assert_eq!(jobs.workers.len(), 2);
    assert_eq!(jobs.content_size(), 1);
    jobs.submit(&mut stream, &prefs, None, true).unwrap();
    while jobs.pending() {
        assert!(jobs.emit(&mut [0; 119], true, true).unwrap() > 0);
    }
    assert_eq!(jobs.recycled.len(), 4);
}

#[test]
fn linked_hc_jobs_match_streaming_history() {
    let mut stream = FrameStream::default();
    let mut job = Job {
        input: (0..LZ4_HISTORY_MAX + 3 * 65536 + 37)
            .map(|i| ((i % 251) ^ ((i / 197) % 17)) as u8)
            .collect(),
        ..Default::default()
    };
    // Span multiple blocks with a run longer than the match window.
    job.input[100_000..235_000].fill(42);
    for (level, prefix) in [
        (12, 0),
        (2, 71),
        (9, LZ4_HISTORY_MAX),
        (10, 3),
        (12, LZ4_HISTORY_MAX),
    ] {
        let prefs = FramePrefs {
            block_size_id: 4,
            compression_level: level,
            block_checksum: true,
            favor_dec_speed: prefix != 0,
            ..Default::default()
        };
        job.prefix = prefix;
        job.compress(&mut stream, &prefs, None);

        let mut reference = FrameStream::default();
        let (history, content) = job.input.split_at(prefix);
        reference.start(&prefs, None, (prefix != 0).then_some(history));
        let mut expected = vec![0; blocks_bound(content.len(), 65536, &prefs)];
        let n = make_blocks(&mut expected, content, 65536, &prefs, |src, dst| {
            reference.compress(&prefs, None, src, dst)
        })
        .unwrap();
        assert!(
            job.output == expected[..n],
            "level {level}, prefix {prefix}"
        );
    }
}
