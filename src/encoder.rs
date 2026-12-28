//! `Write`-based streaming encoder wrapping the LZ4 frame API
//! (`LZ4F_compressBegin` / `LZ4F_compressUpdate` / `LZ4F_compressEnd`).
//!
//! [`Encoder`] consumes an inner [`Write`] sink and emits a complete `.lz4`
//! frame: a frame header (written eagerly on `build`), a sequence of
//! compressed blocks (flushed as the input fills the block-size buffer or on
//! explicit [`flush`](Encoder::flush)), and a frame footer (written by
//! [`finish`](Encoder::finish)). [`EncoderBuilder`] configures the frame
//! preferences (block size, block mode, checksums, compression level, etc.)
//! before constructing the encoder.
//!
//! The API mirrors the `lz4-rs` crate's [`Encoder`] / [`EncoderBuilder`] so
//! that this crate is a drop-in replacement.

use super::liblz4::*;
use super::size_t;
use std::cmp;
use std::io::Result;
use std::io::Write;
use std::ptr;

/// RAII wrapper around an `LZ4F_cctx*` that frees the context on drop.
#[derive(Debug)]
struct EncoderContext {
    c: LZ4FCompressionContext,
}

/// Builder for [`Encoder`] that collects LZ4 frame preferences before
/// constructing the streaming encoder.
///
/// Preferences correspond to the fields of upstream `LZ4F_preferences_t`
/// (see `lz4frame.h`). Defaults match the `lz4-rs` crate, not the upstream
/// `lz4` CLI; for CLI-compatible defaults see `src/bin/lz4.rs`.
#[derive(Clone, Debug)]
pub struct EncoderBuilder {
    block_size: BlockSize,
    block_mode: BlockMode,
    block_checksum: BlockChecksum,
    checksum: ContentChecksum,
    level: u32,
    // 1 == always flush (reduce need for tmp buffer)
    auto_flush: bool,
    favor_dec_speed: bool,
    content_size: u64,
    workers: u32,
    input_buffer_size: usize,
}

/// Streaming LZ4 frame encoder wrapping an inner [`Write`] sink.
///
/// Bytes written to the encoder are buffered up to the configured block
/// size and then handed to `LZ4F_compressUpdate`, which emits compressed
/// blocks into `w`. Always call [`finish`](Encoder::finish) to flush the
/// final block and write the frame footer — dropping the encoder without
/// calling `finish` produces a truncated frame.
#[derive(Debug)]
pub struct Encoder<W> {
    c: EncoderContext,
    w: W,
    limit: usize,
    auto_flush: bool,
    input: Vec<u8>,
    buffer: Box<[u8]>,
    pending: std::ops::Range<usize>,
    deferred_error: Option<std::io::Error>,
}

impl EncoderBuilder {
    /// Returns a builder pre-populated with the same defaults used by the
    /// `lz4-rs` crate (linked blocks, content + block checksums enabled,
    /// fast-mode compression).
    pub fn new() -> Self {
        EncoderBuilder {
            block_size: BlockSize::Default,
            block_mode: BlockMode::Linked,
            checksum: ContentChecksum::ChecksumEnabled,
            block_checksum: BlockChecksum::BlockChecksumEnabled,
            level: 0,
            auto_flush: false,
            favor_dec_speed: false,
            content_size: 0,
            workers: 0,
            input_buffer_size: 0,
        }
    }

    /// Selects the maximum block size (64 KiB, 256 KiB, 1 MiB, or 4 MiB).
    /// Larger blocks generally improve compression ratio at the cost of
    /// memory.
    pub fn block_size(&mut self, block_size: BlockSize) -> &mut Self {
        self.block_size = block_size;
        self
    }

    /// Sets whether blocks may reference data from previous blocks
    /// ([`BlockMode::Linked`]) or must each compress independently
    /// ([`BlockMode::Independent`]).
    pub fn block_mode(&mut self, block_mode: BlockMode) -> &mut Self {
        self.block_mode = block_mode;
        self
    }

    /// Enables or disables the per-block xxHash32 trailer that follows each
    /// compressed block.
    pub fn block_checksum(&mut self, block_checksum: BlockChecksum) -> &mut Self {
        self.block_checksum = block_checksum;
        self
    }

    /// Enables or disables the xxHash32 checksum of the full decompressed
    /// content that is appended to the frame footer.
    pub fn checksum(&mut self, checksum: ContentChecksum) -> &mut Self {
        self.checksum = checksum;
        self
    }

    /// Sets the compression level. `0` selects fast mode; levels `2..=12`
    /// route through HC. Levels above 12 are clamped by the underlying
    /// implementation.
    pub fn level(&mut self, level: u32) -> &mut Self {
        // Raw frame levels are signed and negative values mean acceleration.
        self.level = level.min(LZ4F_compressionLevel_max() as u32);
        self
    }

    /// When `true`, every [`Encoder::write`] call is flushed to the inner
    /// writer instead of being buffered, reducing internal memory usage at
    /// some cost in compression ratio for small writes.
    pub fn auto_flush(&mut self, auto_flush: bool) -> &mut Self {
        self.auto_flush = auto_flush;
        self
    }

    /// Favor decompression speed over compression ratio. Requires compression
    /// level >=10.
    pub fn favor_dec_speed(&mut self, favor_dec_speed: bool) -> &mut Self {
        self.favor_dec_speed = favor_dec_speed;
        self
    }

    /// Records the total uncompressed content size in the frame header.
    /// Use `0` (the default) when the size is unknown ahead of time.
    pub fn content_size(&mut self, content_size: u64) -> &mut Self {
        self.content_size = content_size;
        self
    }

    /// Enable CLI-compatible job boundaries with one worker.
    pub fn frame_jobs(&mut self, enabled: bool) -> &mut Self {
        self.workers(enabled.into())
    }

    /// Set the maximum number of compression workers. Zero (default)
    /// keeps compression on the caller without partitioning the frame.
    pub fn workers(&mut self, count: u32) -> &mut Self {
        self.workers = count;
        self
    }

    /// Batch input into updates of this size, with a minimum of one frame
    /// block (the default). Update boundaries can affect linked compression
    /// when workers are disabled. Auto-flush still emits each write.
    pub fn input_buffer_size(&mut self, size: BlockSize) -> &mut Self {
        self.input_buffer_size = size.get_size();
        self
    }

    /// Consumes the builder, allocates an LZ4 frame compression context,
    /// writes the frame header into `w`, and returns the resulting
    /// streaming encoder.
    pub fn build<W: Write>(&self, w: W) -> Result<Encoder<W>> {
        let block_size = self.block_size.get_size();
        let preferences = LZ4FPreferences {
            frame_info: LZ4FFrameInfo {
                block_size_id: self.block_size.clone(),
                block_mode: self.block_mode.clone(),
                content_checksum_flag: self.checksum.clone(),
                content_size: self.content_size,
                frame_type: FrameType::Frame,
                dict_id: 0,
                block_checksum_flag: self.block_checksum.clone(),
            },
            compression_level: self.level,
            auto_flush: if self.auto_flush { 1 } else { 0 },
            favor_dec_speed: if self.favor_dec_speed { 1 } else { 0 },
            nb_workers: self.workers,
            reserved: [0; 2],
        };
        let limit = block_size.max(self.input_buffer_size);
        let buffer_size = if self.workers != 0 || limit > block_size {
            unsafe { LZ4F_compressBound(limit, &preferences) }
        } else {
            frame_block_output_capacity(
                block_size,
                matches!(self.block_checksum, BlockChecksum::BlockChecksumEnabled),
            )
        };
        let mut encoder = Encoder {
            w,
            c: EncoderContext::new()?,
            limit,
            auto_flush: self.auto_flush,
            input: Vec::new(),
            pending: 0..0,
            deferred_error: None,
            buffer: vec![0; buffer_size].into_boxed_slice(),
        };
        encoder.write_header(&preferences)?;
        Ok(encoder)
    }
}

impl Default for EncoderBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl<W: Write> Encoder<W> {
    fn write_header(&mut self, preferences: &LZ4FPreferences) -> Result<()> {
        let len = check_error(unsafe {
            LZ4F_compressBegin(
                self.c.c,
                self.buffer.as_mut_ptr(),
                self.buffer.len(),
                preferences,
            )
        })?;
        self.w.write_all(&self.buffer[..len])
    }

    fn write_end(&mut self) -> Result<()> {
        self.drain_output()?;
        self.encode_pending()?;
        self.drain_output()?;
        loop {
            let len = check_error(unsafe {
                LZ4F_compressEnd(
                    self.c.c,
                    self.buffer.as_mut_ptr(),
                    self.buffer.len(),
                    ptr::null(),
                )
            })?;
            self.w.write_all(&self.buffer[..len])?;
            if len < self.buffer.len() {
                return Ok(());
            }
        }
    }

    /// Immutable writer reference.
    pub fn writer(&self) -> &W {
        &self.w
    }

    // Compression advances the stream before the sink accepts its output.
    // Keep the unwritten suffix across short writes and retriable errors.
    fn drain_output(&mut self) -> Result<()> {
        if let Some(err) = self.deferred_error.take() {
            return Err(err);
        }
        while !self.pending.is_empty() {
            match self.w.write(&self.buffer[self.pending.clone()]) {
                Ok(0) => return Err(std::io::ErrorKind::WriteZero.into()),
                Ok(n) => self.pending.start += n,
                Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(err) => return Err(err),
            }
        }
        Ok(())
    }

    fn encode_update(&mut self, input: &[u8]) -> Result<()> {
        debug_assert!(self.pending.is_empty());
        self.pending = 0..check_error(unsafe {
            LZ4F_compressUpdate(
                self.c.c,
                self.buffer.as_mut_ptr(),
                self.buffer.len(),
                input.as_ptr(),
                input.len() as size_t,
                ptr::null(),
            )
        })?;
        Ok(())
    }

    fn encode_pending(&mut self) -> Result<()> {
        if !self.input.is_empty() {
            let mut input = std::mem::take(&mut self.input);
            let result = self.encode_update(&input);
            if result.is_ok() {
                input.clear();
            }
            self.input = input;
            result?;
        }
        Ok(())
    }

    /// Finalises the LZ4 frame.
    ///
    /// Flushes any buffered input, invokes `LZ4F_compressEnd` to write the
    /// frame footer (and content checksum if enabled), and returns the
    /// wrapped writer together with the result of writing those final
    /// bytes. Always call this; dropping the encoder without `finish`
    /// produces a truncated, undecodable frame.
    pub fn finish(mut self) -> (W, Result<()>) {
        let result = self.write_end();
        (self.w, result)
    }
}

impl<W: Write> Write for Encoder<W> {
    fn write(&mut self, buffer: &[u8]) -> Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        self.drain_output()?;
        let mut offset = 0;
        while offset < buffer.len() {
            let remaining = &buffer[offset..];
            if self.auto_flush || (self.input.is_empty() && remaining.len() >= self.limit) {
                let size = cmp::min(remaining.len(), self.limit);
                self.encode_update(&remaining[..size])?;
                offset += size;
            } else {
                let size = cmp::min(remaining.len(), self.limit - self.input.len());
                if self.input.capacity() < self.limit {
                    self.input.reserve_exact(self.limit - self.input.len());
                }
                self.input.extend_from_slice(&remaining[..size]);
                offset += size;
                if self.input.len() < self.limit {
                    break;
                }
                self.encode_pending()?;
            }
            if let Err(err) = self.drain_output() {
                // Write::write must report bytes already accepted. Surface the
                // sink error on the next write, flush or finish.
                self.deferred_error = Some(err);
                break;
            }
        }
        Ok(offset)
    }

    fn flush(&mut self) -> Result<()> {
        self.drain_output()?;
        self.encode_pending()?;
        self.drain_output()?;
        loop {
            let len = check_error(unsafe {
                LZ4F_flush(
                    self.c.c,
                    self.buffer.as_mut_ptr(),
                    self.buffer.len(),
                    ptr::null(),
                )
            })?;
            self.pending = 0..len;
            self.drain_output()?;
            if len < self.buffer.len() {
                break;
            }
        }
        self.w.flush()
    }
}

fn frame_block_output_capacity(block_size: usize, block_checksum: bool) -> usize {
    let checksum_len = if block_checksum { 4 } else { 0 };
    let block_bound = unsafe { LZ4_compressBound(block_size as i32) as usize };
    4 + block_bound + checksum_len + 8
}

impl EncoderContext {
    fn new() -> Result<EncoderContext> {
        let mut context = LZ4FCompressionContext(ptr::null_mut());
        check_error(unsafe { LZ4F_createCompressionContext(&mut context, LZ4F_VERSION) })?;
        Ok(EncoderContext { c: context })
    }
}

impl Drop for EncoderContext {
    fn drop(&mut self) {
        unsafe { LZ4F_freeCompressionContext(self.c) };
    }
}

#[cfg(test)]
mod test {
    use super::EncoderBuilder;
    use crate::liblz4::{BlockChecksum, ContentChecksum};
    use std::io::{Read, Write};

    #[test]
    fn worker_count_preserves_frame_across_flush_and_finish() {
        use crate::liblz4::{BlockMode, BlockSize};
        let mut state = 42u32;
        let input: Vec<_> = (0..4_300_031)
            .map(|_| {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                (state >> 24) as u8
            })
            .collect();
        for mode in [BlockMode::Linked, BlockMode::Independent] {
            let encode = |workers| {
                let mut encoder = EncoderBuilder::new()
                    .workers(workers)
                    .block_mode(mode.clone())
                    .block_size(BlockSize::Max256KB)
                    .build(Vec::new())
                    .unwrap();
                encoder.write_all(&input[..2_100_019]).unwrap();
                encoder.flush().unwrap();
                encoder.write_all(&input[2_100_019..]).unwrap();
                let (frame, result) = encoder.finish();
                result.unwrap();
                frame
            };
            let frame = encode(3);
            assert!(frame == encode(1));
            let mut decoded = Vec::new();
            crate::Decoder::new(&frame[..])
                .unwrap()
                .read_to_end(&mut decoded)
                .unwrap();
            assert!(decoded == input);
        }
    }

    #[test]
    fn large_unsigned_levels_select_maximum_compression() {
        let encode = |level| {
            let mut encoder = EncoderBuilder::new()
                .level(level)
                .build(Vec::new())
                .unwrap();
            encoder.write_all(include_bytes!("encoder.rs")).unwrap();
            let (frame, status) = encoder.finish();
            status.unwrap();
            frame
        };
        assert_eq!(encode(u32::MAX), encode(12));
    }

    #[test]
    fn short_write_then_retry_preserves_block() {
        #[derive(Default)]
        struct Sink {
            bytes: Vec<u8>,
            calls: usize,
        }
        impl Write for Sink {
            fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
                self.calls += 1;
                // Accept the header, then only three bytes of the first block.
                match self.calls {
                    2 => self.bytes.write(&buf[..3]),
                    3 => Err(std::io::ErrorKind::WouldBlock.into()),
                    _ => self.bytes.write(buf),
                }
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        for auto in [false, true] {
            let mut encoder = EncoderBuilder::new()
                .auto_flush(auto)
                .build(Sink::default())
                .unwrap();
            let input = b"partial writes can be retried";
            assert_eq!(encoder.write(input).unwrap(), input.len());
            assert_eq!(
                encoder.flush().unwrap_err().kind(),
                std::io::ErrorKind::WouldBlock
            );
            encoder.flush().unwrap();
            encoder.write_all(b"!").unwrap();
            let (sink, result) = encoder.finish();
            result.unwrap();
            let mut decoded = Vec::new();
            crate::Decoder::new(&sink.bytes[..])
                .unwrap()
                .read_to_end(&mut decoded)
                .unwrap();
            assert_eq!(decoded, b"partial writes can be retried!");
        }
    }

    #[test]
    fn test_encoder_smoke() {
        let mut encoder = EncoderBuilder::new().level(1).build(Vec::new()).unwrap();
        encoder.write_all(b"Some ").unwrap();
        encoder.write_all(b"data").unwrap();
        let (_, result) = encoder.finish();
        result.unwrap();
    }

    #[test]
    fn test_encoder_random() {
        let mut encoder = EncoderBuilder::new().level(1).build(Vec::new()).unwrap();
        let mut input = Vec::new();
        let mut rnd: u32 = 42;
        for _ in 0..1024 * 1024 {
            input.push((rnd & 0xFF) as u8);
            rnd = (1664525_u64 * (rnd as u64) + 1013904223_u64) as u32;
        }
        encoder.write_all(&input).unwrap();
        let (compressed, result) = encoder.finish();
        result.unwrap();

        let mut dec = crate::decoder::Decoder::new(&compressed[..]).unwrap();
        let mut output = Vec::new();
        dec.read_to_end(&mut output).unwrap();
        assert_eq!(input, output);
    }

    #[test]
    fn test_encoder_content_size() {
        let mut encoder = EncoderBuilder::new()
            .level(1)
            .content_size(1024 * 1024)
            .build(Vec::new())
            .unwrap();
        let mut input = Vec::new();
        let mut rnd: u32 = 42;
        for _ in 0..1024 * 1024 {
            input.push((rnd & 0xFF) as u8);
            rnd = (1664525_u64 * (rnd as u64) + 1013904223_u64) as u32;
        }
        encoder.write_all(&input).unwrap();
        let (compressed, result) = encoder.finish();
        result.unwrap();

        let mut dec = crate::decoder::Decoder::new(&compressed[..]).unwrap();
        let mut output = Vec::new();
        dec.read_to_end(&mut output).unwrap();
        assert_eq!(input, output);
    }

    #[test]
    fn test_encoder_auto_flush_emits_partial_write() {
        let mut encoder = EncoderBuilder::new()
            .auto_flush(true)
            .block_checksum(BlockChecksum::NoBlockChecksum)
            .checksum(ContentChecksum::NoChecksum)
            .build(Vec::new())
            .unwrap();
        let header_len = encoder.writer().len();
        encoder.write_all(b"partial").unwrap();
        assert!(encoder.writer().len() > header_len);

        let (compressed, result) = encoder.finish();
        result.unwrap();
        let mut dec = crate::decoder::Decoder::new(&compressed[..]).unwrap();
        let mut output = Vec::new();
        dec.read_to_end(&mut output).unwrap();
        assert_eq!(output, b"partial");
    }

    #[test]
    fn test_encoder_send() {
        fn check_send<S: Send>(_: &S) {}
        let enc = EncoderBuilder::new().build(Vec::new());
        check_send(&enc);
    }

    #[test]
    fn test_favor_dec_speed() {
        let mut encoder = EncoderBuilder::new()
            .level(11)
            .favor_dec_speed(true)
            .build(Vec::new())
            .unwrap();
        let mut input = Vec::new();
        let mut rnd: u32 = 42;
        for _ in 0..1024 * 1024 {
            input.push((rnd & 0xFF) as u8);
            rnd = (1664525_u64 * (rnd as u64) + 1013904223_u64) as u32;
        }
        encoder.write_all(&input).unwrap();
        let (compressed, result) = encoder.finish();
        result.unwrap();

        let mut dec = crate::decoder::Decoder::new(&compressed[..]).unwrap();

        let mut output = Vec::new();
        dec.read_to_end(&mut output).unwrap();
        assert_eq!(input, output);
    }
}
