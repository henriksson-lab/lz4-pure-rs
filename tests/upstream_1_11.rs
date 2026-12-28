//! Results compared with the C library 1.12.0, and Rust versions of its tests
//! for what is new or different since 1.10.0.

use lz4::liblz4::*;
use std::ptr;

/// Text, matches, runs and overlapping matches. The C program which printed
/// the table below made the same data.
fn data(len: usize) -> Vec<u8> {
    let mut x = 1u32;
    let mut next = move || {
        x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
        (x >> 16) as usize & 0x7fff
    };
    let mut out: Vec<u8> = Vec::with_capacity(len + 300);
    while out.len() < len {
        let kind = next() % 4;
        let mut n = 1 + next() % [20, 60, 12, 300][kind];
        if kind == 1 && out.len() > 1000 {
            let distance = 1 + next() % out.len().min(32000);
            for _ in 0..n {
                out.push(out[out.len() - distance]);
            }
        } else if kind == 2 {
            let distance = 1 + next() % 9;
            for _ in 0..n {
                let i = out.len();
                out.push(if i > 9 { out[i - distance] } else { 7 });
            }
        } else if kind == 3 && next() % 8 == 0 {
            let byte = next() as u8;
            out.resize(out.len() + n, byte);
        } else {
            n = n.min(20);
            for _ in 0..n {
                out.push(b"etaoin shrdlu\n019"[next() % 17]);
            }
        }
        out.truncate(len);
    }
    out
}

fn hash(data: &[u8]) -> u32 {
    data.iter().fold(0x811c_9dc5, |h, &b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

fn preferences() -> LZ4FPreferences {
    LZ4FPreferences {
        frame_info: LZ4FFrameInfo {
            block_size_id: BlockSize::Default,
            block_mode: BlockMode::Linked,
            content_checksum_flag: ContentChecksum::ChecksumEnabled,
            frame_type: FrameType::Frame,
            content_size: 0,
            dict_id: 0,
            block_checksum_flag: BlockChecksum::NoBlockChecksum,
        },
        compression_level: 0,
        auto_flush: 0,
        favor_dec_speed: 0,
        nb_workers: 0,
        reserved: [0; 2],
    }
}

/// Case, size and hash of the output of C 1.12.0.
#[rustfmt::skip]
const C_RESULTS: &[(&str, usize, u32)] = &[
    ("fast 1", 92693, 0x90d5c520),
    ("fast 2", 99109, 0x1eab34ac),
    ("fast 8", 121774, 0x1787dfbf),
    ("fast 50", 154517, 0xe3531489),
    ("hc 2", 81146, 0x0cebaf66),
    ("hc 3", 74842, 0x1d58953a),
    ("hc 4", 74473, 0xc61d71b6),
    ("hc 5", 74342, 0x3943b4c8),
    ("hc 6", 74192, 0x3c5e91df),
    ("hc 7", 74006, 0x53aecf32),
    ("hc 8", 73911, 0x11480cea),
    ("hc 9", 73859, 0x1e176025),
    ("hc 10", 73977, 0x24a3df65),
    ("hc 11", 73858, 0xe999da0e),
    ("hc 12", 73834, 0x0db3e49e),
    ("dict 1", 48234, 0x2f24ba87),
    ("dict 2", 41985, 0x0a1184cd),
    ("dict 3", 38017, 0x27dfc228),
    ("dict 4", 37801, 0x9c9a5c37),
    ("dict 5", 37738, 0x68f59f42),
    ("dict 6", 37645, 0x7864df93),
    ("dict 7", 37552, 0x323d561d),
    ("dict 8", 37511, 0x6991634f),
    ("dict 9", 37480, 0x7c9b8724),
    ("dict 10", 37538, 0x90ddec4a),
    ("dict 11", 37479, 0x9670d50b),
    ("dict 12", 37469, 0x2ba67e42),
    ("dest 0 42490", 20000, 0x84f95ef7),
    ("dest 2 46334", 20000, 0xfde891a1),
    ("dest 3 48726", 20000, 0x59a73211),
    ("dest 4 48904", 20000, 0xe50f0fd5),
    ("dest 5 48946", 20000, 0x3fdec578),
    ("dest 6 48976", 20000, 0xc249cad7),
    ("dest 7 49062", 19999, 0x87c05607),
    ("dest 8 49162", 20000, 0x3167f210),
    ("dest 9 49174", 20000, 0x0d4f5665),
    ("dest 10 49072", 20000, 0xd14f81f8),
    ("dest 11 49182", 20000, 0x7abeb70c),
    ("dest 12 49182", 20000, 0x94af4a0e),
    ("frame 0", 92747, 0x7e466fb3),
    ("frame 3", 74895, 0xf0638e50),
    ("frame 6", 74245, 0x9f882c5a),
    ("frame 9", 73909, 0xe322dc96),
    ("frame 12", 73881, 0xe2f3ca96),
];

#[test]
fn compressed_bytes_equal_c() {
    let src = data(200_000);
    assert_eq!(hash(&src), 0xc2ba_368c);
    let mut out = vec![0u8; 300_000];
    let cap = out.len() as i32;
    let input = src.as_ptr().cast();
    for &(case, size, expected) in C_RESULTS {
        let mut words = case.split(' ');
        let kind = words.next().unwrap();
        let level: i32 = words.next().unwrap().parse().unwrap();
        let dst = out.as_mut_ptr().cast();
        // SAFETY: all sizes are those of `src` and `out`, the states are valid.
        let n = unsafe {
            match kind {
                "fast" => LZ4_compress_fast(input, dst, 200_000, cap, level),
                "hc" => LZ4_compress_HC(input, dst, 200_000, cap, level),
                "dict" if level == 1 => {
                    let stream = LZ4_createStream();
                    LZ4_loadDict(stream, input, 50_000);
                    let n =
                        LZ4_compress_fast_continue(stream, input.add(60_000), dst, 100_000, cap, 1);
                    LZ4_freeStream(stream);
                    n
                }
                "dict" => {
                    let stream = LZ4_createStreamHC();
                    LZ4_resetStreamHC_fast(stream, level);
                    LZ4_loadDictHC(stream, input, 50_000);
                    let n = LZ4_compress_HC_continue(stream, input.add(60_000), dst, 100_000, cap);
                    LZ4_freeStreamHC(stream);
                    n
                }
                "dest" => {
                    let mut taken = 200_000;
                    let n = if level == 0 {
                        LZ4_compress_destSize(input, dst, &mut taken, 20_000)
                    } else {
                        let stream = LZ4_createStreamHC();
                        let n = LZ4_compress_HC_destSize(
                            stream.cast(),
                            input,
                            dst,
                            &mut taken,
                            20_000,
                            level,
                        );
                        LZ4_freeStreamHC(stream);
                        n
                    };
                    assert_eq!(taken.to_string(), words.next().unwrap(), "{case}");
                    n
                }
                _ => {
                    let mut prefs = preferences();
                    prefs.compression_level = level as u32;
                    LZ4F_compressFrame(dst.cast(), out.len(), input.cast(), src.len(), &prefs)
                        as i32
                }
            }
        };
        assert_eq!(n as usize, size, "{case}");
        assert_eq!(hash(&out[..size]), expected, "{case}");
    }
}

#[test]
fn version_is_that_of_the_translated_library() {
    assert_eq!(lz4::version(), 11200);
    // SAFETY: a static string.
    let text = unsafe { std::ffi::CStr::from_ptr(LZ4_versionString()) };
    assert_eq!(text.to_str(), Ok("1.12.0"));
}

/// Upstream documents three errors since 1.11.0.
#[test]
fn block_decoder_tells_the_kind_of_error() {
    let decode = |block: &[u8], capacity: usize| {
        let mut out = vec![0u8; capacity];
        // SAFETY: the sizes are right.
        unsafe {
            LZ4_decompress_safe(
                block.as_ptr().cast(),
                out.as_mut_ptr().cast(),
                block.len() as i32,
                capacity as i32,
            )
        }
    };
    let good = b"\x14a\x01\x00\x50bcdef";
    assert_eq!(decode(good, 14), 14);
    assert_eq!(decode(good, 100), 14);
    assert_eq!(decode(&good[..9], 14), -1);
    assert_eq!(decode(b"", 14), -1);
    assert_eq!(decode(good, 13), -2);
    assert_eq!(decode(good, 0), -2);
    assert_eq!(decode(b"\x14a\x02\x00\x50bcdef", 14), -3);
}

/// Offset 0 is invalid, but the decoder accepts it. The output must be zeros
/// instead of what was in the buffer before.
#[test]
fn offset_zero_gives_zeros() {
    for length in [4usize, 18, 19, 100, 1000] {
        let mut block = vec![0x10 | (length - 4).min(15) as u8, b'a', 0, 0];
        if length >= 19 {
            let mut rest = length - 19;
            while rest >= 255 {
                block.push(255);
                rest -= 255;
            }
            block.push(rest as u8);
        }
        block.extend_from_slice(b"\xc0bcdefghijklm");
        for spare in [0, 200] {
            let mut out = vec![0xa5u8; length + 13 + spare];
            // SAFETY: the sizes are right.
            let n = unsafe {
                LZ4_decompress_safe(
                    block.as_ptr().cast(),
                    out.as_mut_ptr().cast(),
                    block.len() as i32,
                    out.len() as i32,
                )
            };
            assert_eq!(n as usize, length + 13);
            assert!(
                out[1..length + 1].iter().all(|&b| b == 0),
                "{length} {spare}"
            );
        }
    }
}

struct Frames(LZ4FCompressionContext, LZ4FDecompressionContext);

impl Frames {
    fn new() -> Self {
        let mut c = LZ4FCompressionContext(ptr::null_mut());
        let mut d = LZ4FDecompressionContext(ptr::null_mut());
        // SAFETY: valid pointers.
        unsafe {
            assert_eq!(LZ4F_createCompressionContext(&mut c, LZ4F_VERSION), 0);
            assert_eq!(LZ4F_createDecompressionContext(&mut d, LZ4F_VERSION), 0);
        }
        Self(c, d)
    }

    fn begin(&self, prefs: &LZ4FPreferences) -> Vec<u8> {
        let mut out = vec![0; 19];
        // SAFETY: as in all functions here, the sizes are those of the slices.
        let n = unsafe { LZ4F_compressBegin(self.0, out.as_mut_ptr(), out.len(), prefs) };
        out.truncate(check_error(n).unwrap());
        out
    }

    fn update(&self, src: &[u8], uncompressed: bool, out: &mut Vec<u8>) {
        let options = LZ4FCompressOptions {
            stable_src: 0,
            uncompressed: uncompressed.into(),
            reserved: [0; 2],
        };
        let old = out.len();
        let capacity = src.len() + 5 * 1024 * 1024;
        out.resize(old + capacity, 0);
        let n = unsafe {
            LZ4F_compressUpdate(
                self.0,
                out.as_mut_ptr().add(old),
                capacity,
                src.as_ptr(),
                src.len(),
                &options,
            )
        };
        out.truncate(old + check_error(n).unwrap());
    }

    /// `LZ4F_compressEnd()` with little room, as often as needed.
    fn end(&self, capacity: usize, out: &mut Vec<u8>) {
        loop {
            let mut piece = vec![0; capacity];
            let n = unsafe { LZ4F_compressEnd(self.0, piece.as_mut_ptr(), capacity, ptr::null()) };
            let n = check_error(n).unwrap();
            out.extend_from_slice(&piece[..n]);
            if n < capacity {
                return;
            }
        }
    }

    /// One call of `LZ4F_decompress()`: input used and next size.
    fn decode(&self, src: &[u8], capacity: usize, out: &mut Vec<u8>) -> (usize, usize) {
        let old = out.len();
        out.resize(old + capacity, 0);
        let (mut used, mut written) = (src.len(), capacity);
        let hint = unsafe {
            LZ4F_decompress(
                self.1,
                out.as_mut_ptr().add(old),
                &mut written,
                src.as_ptr(),
                &mut used,
                ptr::null(),
            )
        };
        out.truncate(old + written);
        (used, check_error(hint).unwrap())
    }

    fn decode_all(&self, src: &[u8], capacity: usize) -> Vec<u8> {
        let mut out = Vec::new();
        let (used, hint) = self.decode(src, capacity, &mut out);
        assert_eq!((used, hint), (src.len(), 0));
        out
    }
}

impl Drop for Frames {
    fn drop(&mut self) {
        // SAFETY: created in `new()`.
        unsafe {
            LZ4F_freeCompressionContext(self.0);
            LZ4F_freeDecompressionContext(self.1);
        }
    }
}

/// The frame does not depend on the number of workers, and the output buffer
/// can be smaller than the pending data at the end.
#[test]
fn frames_with_workers_and_small_output_buffers() {
    let src = data(3_000_000);
    let frames = Frames::new();
    let mut previous: Option<Vec<u8>> = None;
    for (workers, capacity) in [(1, 1 << 20), (4, 1000), (2, 77)] {
        let mut prefs = preferences();
        prefs.nb_workers = workers;
        let mut out = frames.begin(&prefs);
        for piece in src.chunks(700_001) {
            frames.update(piece, false, &mut out);
        }
        frames.end(capacity, &mut out);
        assert!(frames.decode_all(&out, src.len()) == src);
        if let Some(previous) = &previous {
            assert!(&out == previous, "{workers} {capacity}");
        }
        previous = Some(out);
    }
}

/// Uncompressed and compressed blocks can alternate, also when linked.
#[test]
fn uncompressed_blocks_within_a_frame() {
    let src = data(1_000_000);
    let frames = Frames::new();
    for level in [1, 2, 9, 12] {
        let mut prefs = preferences();
        prefs.compression_level = level;
        let mut out = frames.begin(&prefs);
        for (i, piece) in src.chunks(50_001).enumerate() {
            frames.update(piece, i % 3 == 0, &mut out);
        }
        frames.end(1 << 20, &mut out);
        assert!(out.len() > src.len() / 3 && out.len() < src.len());
        assert!(frames.decode_all(&out, src.len()) == src);
    }
}

/// Start decoding from each block of a frame, with the history which the
/// first pass gave.
#[test]
fn frames_resume_from_any_block() {
    let src = data(400_000);
    let frames = Frames::new();
    for block_mode in [BlockMode::Linked, BlockMode::Independent] {
        let mut prefs = preferences();
        let linked = matches!(block_mode, BlockMode::Linked);
        prefs.frame_info.block_mode = block_mode;
        prefs.frame_info.block_checksum_flag = BlockChecksum::BlockChecksumEnabled;
        prefs.frame_info.content_size = src.len() as u64;
        let mut frame = frames.begin(&prefs);
        frames.update(&src, false, &mut frame);
        frames.end(1 << 20, &mut frame);

        let mut info = prefs.frame_info.clone();
        let mut pos = frame.len();
        let hint = unsafe { LZ4F_getFrameInfo(frames.1, &mut info, frame.as_ptr(), &mut pos) };
        let mut hint = check_error(hint).unwrap();
        let mut decoded = Vec::new();
        let mut blocks = Vec::new();
        while hint != 0 {
            let (used, next) = frames.decode(&frame[pos..pos + hint], src.len(), &mut decoded);
            // The hint ends after the header of the next block.
            assert_eq!(used, hint);
            pos += used;
            hint = next;
            blocks.push((pos - 4, decoded.len()));
        }
        assert!(decoded == src);
        blocks.pop(); // The end of the frame.
        assert_eq!(blocks.len(), 8);

        let resume = |info: &LZ4FFrameInfo, at: usize, dict: &[u8]| unsafe {
            LZ4F_resumeFrame(frames.1, info, at as u64, dict.as_ptr().cast(), dict.len())
        };
        for &(start, at) in &blocks {
            let history = &src[at.saturating_sub(65536)..at];
            let history = if linked { history } else { &[] };
            assert_eq!(resume(&info, at, history), 0);
            assert!(frames.decode_all(&frame[start..], src.len()) == src[at..]);
        }

        let error = |code| check_error(code).unwrap_err().to_string();
        assert!(error(resume(&info, src.len() + 1, &[])).contains("frameSize_wrong"));
        info.block_size_id = BlockSize::Default;
        assert!(error(resume(&info, 0, &[])).contains("maxBlockSize_invalid"));
        info.frame_type = FrameType::SkippableFrame;
        assert!(error(resume(&info, 0, &[])).contains("frameType_unknown"));
        unsafe { LZ4F_resetDecompressionContext(frames.1) };
    }
}

/// `LZ4_compress_HC_continue_destSize()` used to keep the hash of data which
/// it did not compress. A later block could then refer to other data.
#[test]
fn hc_stream_with_partial_blocks_round_trips() {
    let src = data(200_000);
    for level in 2..=12 {
        // SAFETY: the positions stay within the buffers.
        unsafe {
            let encoder = LZ4_createStreamHC();
            LZ4_resetStreamHC_fast(encoder, level);
            let decoder = LZ4_createStreamDecode();
            let mut out = vec![0u8; src.len()];
            let mut block = [0u8; 700];
            let mut pos = 0;
            while pos < src.len() {
                let mut taken = (src.len() - pos).min(5000) as i32;
                let size = LZ4_compress_HC_continue_destSize(
                    encoder,
                    src.as_ptr().add(pos).cast(),
                    block.as_mut_ptr().cast(),
                    &mut taken,
                    if pos % 2 == 0 { 100 } else { 700 },
                );
                assert!(size > 0 && taken > 0);
                let n = LZ4_decompress_safe_continue(
                    decoder,
                    block.as_ptr().cast(),
                    out.as_mut_ptr().add(pos).cast(),
                    size,
                    (src.len() - pos) as i32,
                );
                assert_eq!(n, taken, "level {level}, position {pos}");
                pos += taken as usize;
            }
            assert!(out == src, "level {level}");
            LZ4_freeStreamHC(encoder);
            LZ4_freeStreamDecode(decoder);
        }
    }
}

#[test]
fn incomplete_sequences_resume_with_prefix_history() {
    // One literal and a run of eight 'a's, then six final literals.
    let block = [0x14, b'a', 1, 0, 0x60, 1, 2, 3, 4, 5, 6];
    let mut dst = [0u8; 15];
    for available in 0..=block.len() {
        let mut used = available as i32;
        let written = unsafe {
            LZ4_decompress_incomplete(
                block.as_ptr().cast(),
                dst.as_mut_ptr().cast(),
                &mut used,
                15,
                ptr::null(),
                0,
            )
        };
        assert_eq!(
            (used, written),
            if available < 10 { (0, 0) } else { (4, 9) }
        );
    }
    let n = unsafe {
        LZ4_decompress_safe(
            block.as_ptr().add(4).cast(),
            dst.as_mut_ptr().add(9).cast(),
            7,
            6,
        )
    };
    assert_eq!(n, 6);
    assert_eq!(&dst, b"aaaaaaaaa\x01\x02\x03\x04\x05\x06");
    for token in 0u8..16 {
        assert_eq!(
            unsafe {
                LZ4_decompress_safe((&token as *const u8).cast(), dst.as_mut_ptr().cast(), 1, 0)
            },
            0
        );
    }
}

#[test]
fn progressive_output_and_read_only_frame_info() {
    let src = data(60_000);
    for checksum in [false, true] {
        let frames = Frames::new();
        let mut prefs = preferences();
        prefs.frame_info.content_size = src.len() as u64;
        if checksum {
            prefs.frame_info.block_checksum_flag = BlockChecksum::BlockChecksumEnabled;
        }
        let mut frame = frames.begin(&prefs);
        frames.update(&src, false, &mut frame);
        frames.end(100_000, &mut frame);
        unsafe { LZ4F_setProgressiveDecoding(frames.1, 1) };
        let mut out = Vec::new();
        let (used, hint) = frames.decode(&frame[..frame.len() / 2], src.len(), &mut out);
        assert_eq!(out.is_empty(), checksum);
        assert_eq!(&out, &src[..out.len()]);
        let mut info = preferences().frame_info;
        let mut zero = 0;
        for _ in 0..2 {
            assert_eq!(
                unsafe { LZ4F_getFrameInfo(frames.1, &mut info, ptr::null(), &mut zero) },
                hint
            );
        }
        let remaining = src.len() - out.len();
        assert_eq!(
            frames.decode(&frame[used..], remaining, &mut out),
            (frame.len() - used, 0)
        );
        assert_eq!(out, src);
        info.content_size = 0;
        assert_eq!(
            unsafe { LZ4F_getFrameInfo(frames.1, &mut info, ptr::null(), &mut zero) },
            0
        );
        assert_eq!(info.content_size, src.len() as u64);
    }
}

#[test]
fn selective_checksum_errors_require_reset() {
    let src = data(4096);
    let mut prefs = preferences();
    prefs.frame_info.block_checksum_flag = BlockChecksum::BlockChecksumEnabled;
    let frames = Frames::new();
    let mut frame = frames.begin(&prefs);
    frames.update(&src, false, &mut frame);
    frames.end(10_000, &mut frame);
    let mut dst = vec![0; src.len()];
    for (from_end, error, skip) in [
        (9, 7, LZ4F_skipBlockChecksums),
        (1, 18, LZ4F_skipContentChecksum),
    ] {
        let at = frame.len() - from_end;
        frame[at] ^= 1;
        for choice in 0..=3 {
            let options = LZ4FDecompressOptions {
                stable_dst: 0,
                skipChecksums: choice,
                reserved: [0; 2],
            };
            let mut decode = || {
                let (mut n, mut m) = (frame.len(), dst.len());
                unsafe {
                    LZ4F_decompress(
                        frames.1,
                        dst.as_mut_ptr(),
                        &mut m,
                        frame.as_ptr(),
                        &mut n,
                        &options,
                    )
                }
            };
            if choice == skip || choice == LZ4F_skipAllChecksums {
                assert_eq!(decode(), 0);
            } else {
                assert_eq!(decode(), LZ4F_encodeError(error));
                assert_eq!(
                    LZ4F_getErrorCode(decode()),
                    LZ4F_ERROR_decompressionState_needsReset
                );
                let mut n = frame.len();
                assert_eq!(
                    unsafe {
                        LZ4F_getFrameInfo(frames.1, &mut prefs.frame_info, frame.as_ptr(), &mut n)
                    },
                    LZ4F_encodeError(24)
                );
                assert_eq!(n, 0);
                unsafe { LZ4F_resetDecompressionContext(frames.1) };
            }
        }
        frame[at] ^= 1;
    }
    assert_eq!(frames.decode_all(&frame, src.len()), src);
    for code in 0..25 {
        assert_eq!(LZ4F_getErrorCode(LZ4F_encodeError(code)), code);
    }
    assert_eq!(LZ4F_encodeError(25), LZ4F_encodeError(1));
    assert_eq!(LZ4F_encodeError(u32::MAX), LZ4F_encodeError(1));
}

#[test]
fn in_place_block_round_trip() {
    let source = data(150_000);
    let capacity = unsafe { LZ4_compressBound(source.len() as i32) };
    let mut buffer = vec![0u8; LZ4_COMPRESS_INPLACE_BUFFER_SIZE(capacity as usize)];
    for level in [0, 9, 10] {
        let start = buffer.len() - source.len();
        buffer[start..].copy_from_slice(&source);
        let dst = buffer.as_mut_ptr().cast::<c_char>();
        let src = unsafe { dst.add(start) };
        let written = unsafe {
            if level == 0 {
                LZ4_compress_default(src, dst, source.len() as i32, capacity)
            } else {
                LZ4_compress_HC(src, dst, source.len() as i32, capacity, level)
            }
        };
        assert!(written > 0 && written < source.len() as i32);
        let start = LZ4_DECOMPRESS_INPLACE_BUFFER_SIZE(source.len()) - written as usize;
        buffer.copy_within(..written as usize, start);
        let out = buffer.as_mut_ptr().cast::<c_char>();
        assert_eq!(
            unsafe { LZ4_decompress_safe(out.add(start), out, written, source.len() as i32) },
            source.len() as i32
        );
        assert_eq!(&buffer[..source.len()], source);
    }
}

#[test]
fn rejects_invalid_frame_descriptor_bits() {
    let frames = Frames::new();
    let mut dst = [0; 32];
    for (field, expected) in [(0, 2), (1, 3), (2, 4), (3, 4)] {
        let mut prefs = preferences();
        let info = &mut prefs.frame_info;
        let raw = match field {
            0 => ptr::addr_of_mut!(info.block_size_id).cast::<u32>(),
            1 => ptr::addr_of_mut!(info.block_mode).cast::<u32>(),
            2 => ptr::addr_of_mut!(info.block_checksum_flag).cast::<u32>(),
            _ => ptr::addr_of_mut!(info.content_checksum_flag).cast::<u32>(),
        };
        let prefs_ptr = ptr::addr_of!(prefs);
        // Model a C caller with an out-of-range enum. No Rust enum value is read.
        unsafe {
            let old = raw.read();
            raw.write(2);
            let result = LZ4F_compressBegin(frames.0, dst.as_mut_ptr(), dst.len(), prefs_ptr);
            raw.write(old);
            assert_eq!(LZ4F_getErrorCode(result), expected);
        }
    }
}
