#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(clippy::missing_safety_doc)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_range_loop)]

pub use core::ffi::{c_char, c_int, c_uint, c_ulonglong, c_void};
use std::cmp;
use std::ptr;
use std::slice;

/// C `size_t`. The `libc` crate does not define it for `wasm32-unknown-unknown`.
pub type size_t = usize;

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct LZ4FCompressionContext(pub *mut c_void);
unsafe impl Send for LZ4FCompressionContext {}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct LZ4FDecompressionContext(pub *mut c_void);
unsafe impl Send for LZ4FDecompressionContext {}

pub type LZ4FErrorCode = size_t;

#[derive(Clone, Debug)]
#[repr(u32)]
pub enum BlockSize {
    Default = 0,
    Max64KB = 4,
    Max256KB = 5,
    Max1MB = 6,
    Max4MB = 7,
}

impl BlockSize {
    pub fn get_size(&self) -> usize {
        match self {
            BlockSize::Default | BlockSize::Max64KB => 64 * 1024,
            BlockSize::Max256KB => 256 * 1024,
            BlockSize::Max1MB => 1024 * 1024,
            BlockSize::Max4MB => 4 * 1024 * 1024,
        }
    }
}

#[derive(Clone, Debug)]
#[repr(u32)]
pub enum BlockMode {
    Linked = 0,
    Independent,
}

#[derive(Clone, Debug)]
#[repr(u32)]
pub enum ContentChecksum {
    NoChecksum = 0,
    ChecksumEnabled,
}

#[derive(Clone, Debug)]
#[repr(u32)]
pub enum FrameType {
    Frame = 0,
    SkippableFrame,
}

#[derive(Clone, Debug)]
#[repr(u32)]
pub enum BlockChecksum {
    NoBlockChecksum = 0,
    BlockChecksumEnabled,
}

#[derive(Clone, Debug)]
#[repr(C)]
pub struct LZ4FFrameInfo {
    pub block_size_id: BlockSize,
    pub block_mode: BlockMode,
    pub content_checksum_flag: ContentChecksum,
    pub frame_type: FrameType,
    pub content_size: c_ulonglong,
    pub dict_id: c_uint,
    pub block_checksum_flag: BlockChecksum,
}

#[derive(Clone, Debug)]
#[repr(C)]
pub struct LZ4FPreferences {
    pub frame_info: LZ4FFrameInfo,
    pub compression_level: c_uint,
    pub auto_flush: c_uint,
    pub favor_dec_speed: c_uint,
    pub reserved: [c_uint; 3],
}

#[derive(Debug)]
#[repr(C)]
pub struct LZ4FCompressOptions {
    pub stable_src: c_uint,
    pub reserved: [c_uint; 3],
}

#[derive(Debug)]
#[repr(C)]
pub struct LZ4FDecompressOptions {
    /// Matches the lz4-rs binding shape. Upstream uses this as a performance
    /// pledge for linked-block history; this pure implementation keeps history
    /// in owned context storage, so the flag is accepted but has no behavioral
    /// effect.
    pub stable_dst: c_uint,
    /// Skip content and raw block checksums. Upstream always verifies compressed blocks.
    pub skipChecksums: c_uint,
    pub reserved: [c_uint; 2],
}

#[derive(Debug)]
#[repr(C)]
pub struct LZ4StreamEncode {
    _private: [u8; 0],
}

#[derive(Debug)]
#[repr(C)]
pub struct LZ4StreamDecode {
    _private: [u8; 0],
}

#[derive(Debug)]
#[repr(C)]
pub struct LZ4StreamHC {
    _private: [u8; 0],
}

#[derive(Debug)]
#[repr(C)]
pub struct LZ4FCDict {
    _private: [u8; 0],
}

pub const LZ4F_VERSION: c_uint = 100;

const LZ4_VERSION_NUMBER: c_int = 11000;
const MINMATCH: usize = 4;
const LZ4_HASH_BITS: usize = 12;
const LZ4_HASH_BITS_U16: usize = LZ4_HASH_BITS + 1;
/// From this input size, clearing the hash table is faster than rejecting its
/// stale entries (`LZ4_CLEAR_TABLE_THRESHOLD`).
const LZ4_CLEAR_TABLE_THRESHOLD: usize = (4 << LZ4_HASH_BITS) / 16;
const LZ4_64K_LIMIT: usize = 64 * 1024 + MFLIMIT - 1;
const HASH_UNIT: usize = std::mem::size_of::<usize>();
const LZ4HC_HASH_BITS: usize = 15;
const LZ4HC_HASH_SIZE: usize = 1 << LZ4HC_HASH_BITS;
const LZ4MID_HASH_BITS: usize = LZ4HC_HASH_BITS - 1;
const LZ4MID_HASH_SIZE: usize = 1 << LZ4MID_HASH_BITS;
const LZ4MID_HASHSIZE: usize = 8;
const LZ4_OPT_NUM: usize = 1 << 12;
const LZ4_DISTANCE_MAX: usize = 64 * 1024 - 1;
const LAST_LITERALS: usize = 5;
const MFLIMIT: usize = 12;
const OPTIMAL_ML: usize = 18;
const LZ4_MAX_INPUT_SIZE: c_int = 0x7E00_0000;
const LZ4HC_CLEVEL_MIN: c_int = 2;
const LZ4HC_CLEVEL_DEFAULT: c_int = 9;
const LZ4HC_CLEVEL_MAX: c_int = 12;
const LZ4F_MAGIC: [u8; 4] = [0x04, 0x22, 0x4D, 0x18];
const LZ4F_SKIPPABLE_MAGIC_MIN: u32 = 0x184D_2A50;
const LZ4F_SKIPPABLE_MAGIC_MAX: u32 = 0x184D_2A5F;
const LZ4F_ERROR_MAX_CODE: usize = 24;
const LZ4F_ERROR_GENERIC_CODE: usize = 1;
const LZ4F_ERROR_MAX_BLOCK_SIZE_INVALID_CODE: usize = 2;
const LZ4F_ERROR_BLOCK_MODE_INVALID_CODE: usize = 3;
const LZ4F_ERROR_PARAMETER_INVALID_CODE: usize = 4;
const LZ4F_ERROR_COMPRESSION_LEVEL_INVALID_CODE: usize = 5;
const LZ4F_ERROR_HEADER_VERSION_WRONG_CODE: usize = 6;
const LZ4F_ERROR_BLOCK_CHECKSUM_INVALID_CODE: usize = 7;
const LZ4F_ERROR_RESERVED_FLAG_SET_CODE: usize = 8;
const LZ4F_ERROR_ALLOCATION_FAILED_CODE: usize = 9;
const LZ4F_ERROR_SRC_SIZE_TOO_LARGE_CODE: usize = 10;
const LZ4F_ERROR_FRAME_SIZE_WRONG_CODE: usize = 14;
const LZ4F_ERROR_FRAME_TYPE_UNKNOWN_CODE: usize = 13;
const LZ4F_ERROR_SRC_PTR_WRONG_CODE: usize = 15;
const LZ4F_ERROR_DECOMPRESSION_FAILED_CODE: usize = 16;
const LZ4F_ERROR_HEADER_CHECKSUM_INVALID_CODE: usize = 17;
const LZ4F_ERROR_DST_MAX_SIZE_TOO_SMALL_CODE: usize = 11;
const LZ4F_ERROR_FRAME_HEADER_INCOMPLETE_CODE: usize = 12;
const LZ4F_ERROR_CONTENT_CHECKSUM_INVALID_CODE: usize = 18;
const LZ4F_ERROR_FRAME_DECODING_ALREADY_STARTED_CODE: usize = 19;
const LZ4F_ERROR_COMPRESSION_STATE_UNINITIALIZED_CODE: usize = 20;
const LZ4F_ERROR_PARAMETER_NULL_CODE: usize = 21;
const LZ4F_ERROR_IO_WRITE_CODE: usize = 22;
const LZ4F_ERROR_IO_READ_CODE: usize = 23;
const ERROR_GENERIC: usize = lz4f_error(LZ4F_ERROR_GENERIC_CODE);
const ERROR_MAX_BLOCK_SIZE_INVALID: usize = lz4f_error(LZ4F_ERROR_MAX_BLOCK_SIZE_INVALID_CODE);
const ERROR_BLOCK_MODE_INVALID: usize = lz4f_error(LZ4F_ERROR_BLOCK_MODE_INVALID_CODE);
const ERROR_PARAMETER_INVALID: usize = lz4f_error(LZ4F_ERROR_PARAMETER_INVALID_CODE);
const ERROR_COMPRESSION_LEVEL_INVALID: usize =
    lz4f_error(LZ4F_ERROR_COMPRESSION_LEVEL_INVALID_CODE);
const ERROR_HEADER_VERSION_WRONG: usize = lz4f_error(LZ4F_ERROR_HEADER_VERSION_WRONG_CODE);
const ERROR_BLOCK_CHECKSUM_INVALID: usize = lz4f_error(LZ4F_ERROR_BLOCK_CHECKSUM_INVALID_CODE);
const ERROR_RESERVED_FLAG_SET: usize = lz4f_error(LZ4F_ERROR_RESERVED_FLAG_SET_CODE);
const ERROR_ALLOCATION_FAILED: usize = lz4f_error(LZ4F_ERROR_ALLOCATION_FAILED_CODE);
const ERROR_SRC_SIZE_TOO_LARGE: usize = lz4f_error(LZ4F_ERROR_SRC_SIZE_TOO_LARGE_CODE);
const ERROR_FRAME_SIZE_WRONG: usize = lz4f_error(LZ4F_ERROR_FRAME_SIZE_WRONG_CODE);
const ERROR_FRAME_TYPE_UNKNOWN: usize = lz4f_error(LZ4F_ERROR_FRAME_TYPE_UNKNOWN_CODE);
const ERROR_SRC_PTR_WRONG: usize = lz4f_error(LZ4F_ERROR_SRC_PTR_WRONG_CODE);
const ERROR_DECOMPRESSION_FAILED: usize = lz4f_error(LZ4F_ERROR_DECOMPRESSION_FAILED_CODE);
const ERROR_HEADER_CHECKSUM_INVALID: usize = lz4f_error(LZ4F_ERROR_HEADER_CHECKSUM_INVALID_CODE);
const ERROR_DST_TOO_SMALL: usize = lz4f_error(LZ4F_ERROR_DST_MAX_SIZE_TOO_SMALL_CODE);
const ERROR_BAD_HEADER: usize = lz4f_error(LZ4F_ERROR_FRAME_HEADER_INCOMPLETE_CODE);
const ERROR_CHECKSUM_INVALID: usize = lz4f_error(LZ4F_ERROR_CONTENT_CHECKSUM_INVALID_CODE);
const ERROR_FRAME_DECODING_ALREADY_STARTED: usize =
    lz4f_error(LZ4F_ERROR_FRAME_DECODING_ALREADY_STARTED_CODE);
const ERROR_COMPRESSION_STATE_UNINITIALIZED: usize =
    lz4f_error(LZ4F_ERROR_COMPRESSION_STATE_UNINITIALIZED_CODE);
const ERROR_PARAMETER_NULL: usize = lz4f_error(LZ4F_ERROR_PARAMETER_NULL_CODE);
const ERROR_IO_WRITE: usize = lz4f_error(LZ4F_ERROR_IO_WRITE_CODE);
const ERROR_IO_READ: usize = lz4f_error(LZ4F_ERROR_IO_READ_CODE);

static ERROR_GENERIC_NAME: &[u8] = b"ERROR_GENERIC\0";
static ERROR_MAX_BLOCK_SIZE_NAME: &[u8] = b"ERROR_maxBlockSize_invalid\0";
static ERROR_BLOCK_MODE_NAME: &[u8] = b"ERROR_blockMode_invalid\0";
static ERROR_PARAMETER_INVALID_NAME: &[u8] = b"ERROR_parameter_invalid\0";
static ERROR_COMPRESSION_LEVEL_NAME: &[u8] = b"ERROR_compressionLevel_invalid\0";
static ERROR_HEADER_VERSION_NAME: &[u8] = b"ERROR_headerVersion_wrong\0";
static ERROR_BLOCK_CHECKSUM_NAME: &[u8] = b"ERROR_blockChecksum_invalid\0";
static ERROR_RESERVED_FLAG_NAME: &[u8] = b"ERROR_reservedFlag_set\0";
static ERROR_ALLOCATION_FAILED_NAME: &[u8] = b"ERROR_allocation_failed\0";
static ERROR_SRC_SIZE_TOO_LARGE_NAME: &[u8] = b"ERROR_srcSize_tooLarge\0";
static ERROR_FRAME_SIZE_NAME: &[u8] = b"ERROR_frameSize_wrong\0";
static ERROR_FRAME_TYPE_NAME: &[u8] = b"ERROR_frameType_unknown\0";
static ERROR_SRC_PTR_NAME: &[u8] = b"ERROR_srcPtr_wrong\0";
static ERROR_DECOMPRESSION_FAILED_NAME: &[u8] = b"ERROR_decompressionFailed\0";
static ERROR_HEADER_CHECKSUM_NAME: &[u8] = b"ERROR_headerChecksum_invalid\0";
static ERROR_DST_NAME: &[u8] = b"ERROR_dstMaxSize_tooSmall\0";
static ERROR_BAD_HEADER_NAME: &[u8] = b"ERROR_frameHeader_incomplete\0";
static ERROR_CHECKSUM_NAME: &[u8] = b"ERROR_contentChecksum_invalid\0";
static ERROR_FRAME_DECODING_ALREADY_STARTED_NAME: &[u8] = b"ERROR_frameDecoding_alreadyStarted\0";
static ERROR_COMPRESSION_STATE_UNINITIALIZED_NAME: &[u8] =
    b"ERROR_compressionState_uninitialized\0";
static ERROR_PARAMETER_NULL_NAME: &[u8] = b"ERROR_parameter_null\0";
static ERROR_IO_WRITE_NAME: &[u8] = b"ERROR_io_write\0";
static ERROR_IO_READ_NAME: &[u8] = b"ERROR_io_read\0";
static ERROR_UNSPECIFIED_NAME: &[u8] = b"Unspecified error code\0";
static LZ4_VERSION_STRING_BYTES: &[u8] = b"1.10.0\0";

const fn lz4f_error(code: usize) -> usize {
    usize::MAX - (code - 1)
}

#[derive(Debug)]
struct CompressionCtx {
    prefs: FramePrefs,
    content_hasher: XxHash32,
    dictionary: Vec<u8>,
    pending: Vec<u8>,
    total_input: u64,
    external_dictionary: bool,
    fast: Option<Box<EncodeStreamCtx>>,
    mid: Option<Box<MidTables>>,
    hc_cdict: Option<HcTables<'static>>,
    // Model the upstream tmpIn cursor independently of Vec reallocations.
    buffered_history: bool,
    prefix_len: usize,
    last_end: usize,
    raw: bool,
    started: bool,
}

#[derive(Clone, Copy, Debug)]
struct FramePrefs {
    block_size_id: u8,
    block_independent: bool,
    block_checksum: bool,
    content_checksum: bool,
    content_size: u64,
    dict_id: c_uint,
    compression_level: c_int,
    auto_flush: bool,
    favor_dec_speed: bool,
}

impl Default for FramePrefs {
    fn default() -> Self {
        // Matches upstream `LZ4F_INIT_FRAMEINFO` (lz4frame.h:186): a NULL
        // `LZ4F_preferences_t*` and a zero-initialised one both decode to
        // `LZ4F_blockLinked = 0`, not Independent.
        Self {
            block_size_id: 4,
            block_independent: false,
            block_checksum: false,
            content_checksum: false,
            content_size: 0,
            dict_id: 0,
            compression_level: 0,
            auto_flush: false,
            favor_dec_speed: false,
        }
    }
}

/// Translation of upstream `LZ4F_dctx_s` (lz4frame.c). Frame info fields
/// mirror `dctx->frameInfo`; `dictionary` owns the decoding history (external
/// dictionary and/or linked-block history) instead of upstream's `dict`
/// pointer into `dst` / `tmpOutBuffer`.
#[derive(Debug)]
struct DecompressionCtx {
    stage: DStage,
    skippable: bool,
    block_size_id: u8,
    block_independent: bool,
    block_checksum: bool,
    content_checksum: bool,
    content_size: u64,
    dict_id: c_uint,
    frame_remaining: u64,
    max_block: usize,
    tmp_in: Vec<u8>,
    tmp_in_size: usize,
    tmp_in_target: usize,
    tmp_out: Vec<u8>,
    tmp_out_start: usize,
    tmp_out_size: usize,
    dictionary: Vec<u8>,
    content_hasher: XxHash32,
    block_hasher: XxHash32,
    skip_checksums: bool,
    header: [u8; LZ4F_MAX_FH_SIZE],
}

/// Upstream's 64 KB history window (`64 KB` in lz4.c / lz4hc.c). Distinct from
/// `LZ4_DISTANCE_MAX` (65535), which only bounds match offsets.
const LZ4_HISTORY_MAX: usize = 64 * 1024;

/// HC streaming state. Plain-old-data (no heap ownership) so that the
/// upstream "initialize arbitrary memory" entry points (`LZ4_initStreamHC`,
/// `LZ4_resetStreamHC`, `LZ4_resetStreamStateHC`, `LZ4_compress_HC_extStateHC`)
/// can overwrite a state without leaking, whatever it previously held.
///
/// The address fields mirror `LZ4HC_CCtx_internal`'s pointers (`prefixStart`,
/// `end`, `dictStart`) as plain integers: they are only compared, never
/// dereferenced. The referenceable bytes themselves are copied into `history`.
struct HcStreamCtx {
    compression_level: c_int,
    favor_dec_speed: bool,
    /// Upstream `dirty`: a compression failed, so the next
    /// `LZ4_resetStreamHC_fast()` must perform a full re-initialization.
    dirty: bool,
    /// Emulates upstream `dictCtx`: the leading `history_len - own_len` bytes
    /// of `history` come from an attached dictionary stream.
    attached_dictionary: bool,
    attached_mid: bool,
    attached_end: usize,
    /// `prefixStart` (0 == NULL, i.e. not initialized).
    prefix_start: usize,
    /// `end`.
    end: usize,
    /// `dictStart`.
    dict_start: usize,
    /// `dictLimit - lowLimit`: length of the external dictionary segment.
    ext_len: usize,
    /// `dictLimit`.
    dict_limit: usize,
    // Level 2 keeps its actual probes between blocks. Re-seeding every
    // history byte would produce a different set of candidate matches.
    mid: Option<MidTables>,
    /// Length of the retained tail of the attached dictionary, external dictionary and prefix.
    history_len: usize,
    history: [u8; LZ4_HISTORY_MAX],
}

impl std::fmt::Debug for HcStreamCtx {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HcStreamCtx")
            .field("compression_level", &self.compression_level)
            .field("favor_dec_speed", &self.favor_dec_speed)
            .field("attached_dictionary", &self.attached_dictionary)
            .field("history_len", &self.history_len)
            .finish_non_exhaustive()
    }
}

// Caller-owned stream storage can be reinitialized at any time. Keep both
// the hash table and the copied history inline so a reset needs no destructor.
#[derive(Default)]
#[repr(C)]
struct FastStream {
    active: EncodeStreamCtx,
    // Snapshot the pending attachment separately. Detaching it must not
    // discard the active prefix, and saveDict only sees the active stream.
    attached: Option<EncodeStreamCtx>,
}

/// What the hash table of a stream holds, see `EncodeStreamCtx::prepare_table`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
enum TableType {
    #[default]
    Cleared,
    ByU32,
    ByU16,
}

#[derive(Clone, Debug)]
#[repr(C)]
struct EncodeStreamCtx {
    hash_table: [u32; 1 << LZ4_HASH_BITS],
    // Index of the next input byte. Non-zero after a reset without clearing:
    // older table entries then fall below the history and are rejected.
    current_offset: u32,
    table_type: TableType,
    dict_size: u32,
    // Address for contiguity and overlap checks only. All reads use history.
    dict_ptr: usize,
    attached_dictionary: bool,
    history: [u8; LZ4_HISTORY_MAX],
}

impl Default for EncodeStreamCtx {
    fn default() -> Self {
        Self {
            hash_table: [0; 1 << LZ4_HASH_BITS],
            current_offset: 0,
            table_type: TableType::Cleared,
            dict_size: 0,
            dict_ptr: 0,
            attached_dictionary: false,
            history: [0; LZ4_HISTORY_MAX],
        }
    }
}

impl EncodeStreamCtx {
    /// `LZ4_prepareTable(.., byU32)`: start a stream without history. Small
    /// inputs keep the old table and move the index space instead, so that all
    /// old entries are out of reach.
    fn prepare_table(&mut self, input_size: usize) {
        if self.table_type != TableType::Cleared
            && (self.table_type != TableType::ByU32
                || self.current_offset > 1 << 30
                || input_size >= LZ4_CLEAR_TABLE_THRESHOLD)
        {
            self.hash_table.fill(0);
            self.current_offset = 0;
            self.table_type = TableType::Cleared;
        }
        if self.current_offset != 0 {
            self.current_offset += LZ4_HISTORY_MAX as u32;
        }
        self.dict_size = 0;
        self.dict_ptr = 0;
        self.attached_dictionary = false;
    }

    fn load_dict(&mut self, dict: &[u8], slow: bool) {
        self.hash_table.fill(0);
        self.current_offset = LZ4_HISTORY_MAX as u32;
        self.table_type = TableType::ByU32;
        self.dict_size = 0;
        self.dict_ptr = 0;
        self.attached_dictionary = false;
        if dict.len() < HASH_UNIT {
            return;
        }
        let dict = &dict[dict.len().saturating_sub(LZ4_HISTORY_MAX)..];
        self.history[..dict.len()].copy_from_slice(dict);
        self.dict_size = dict.len() as u32;
        self.dict_ptr = dict.as_ptr() as usize;
        let base = self.current_offset - self.dict_size;
        for pos in (0..=dict.len() - HASH_UNIT).step_by(3) {
            self.hash_table[hash_fast(dict, pos, false)] = base + pos as u32;
        }
        if slow {
            for pos in 0..=dict.len() - HASH_UNIT {
                let slot = &mut self.hash_table[hash_fast(dict, pos, false)];
                if *slot == 0 {
                    *slot = base + pos as u32;
                }
            }
        }
    }
}

#[derive(Debug, Default)]
struct DecodeStreamCtx {
    dictionary: Vec<u8>,
    prefix_end: usize,
    prefix_len: usize,
}

impl DecodeStreamCtx {
    // When the destination moves, the current prefix becomes the only
    // external dictionary. Addresses are used solely to detect adjacency.
    fn history_for(&self, dst: usize) -> &[u8] {
        if self.prefix_end == dst {
            &self.dictionary
        } else {
            &self.dictionary[self.dictionary.len() - self.prefix_len..]
        }
    }

    fn record(&mut self, output: &[u8]) {
        let start = output.as_ptr() as usize;
        if self.prefix_end != start {
            self.dictionary
                .drain(..self.dictionary.len() - self.prefix_len);
            self.prefix_len = 0;
        }
        append_hc_dictionary(&mut self.dictionary, output);
        self.prefix_len = (self.prefix_len + output.len()).min(self.dictionary.len());
        self.prefix_end = start.wrapping_add(output.len());
    }
}

#[derive(Debug, Default)]
struct CDictCtx {
    dictionary: Vec<u8>,
}

impl Default for HcStreamCtx {
    fn default() -> Self {
        Self {
            compression_level: LZ4HC_CLEVEL_DEFAULT,
            favor_dec_speed: false,
            dirty: false,
            attached_dictionary: false,
            attached_mid: false,
            attached_end: 0,
            prefix_start: 0,
            end: 0,
            dict_start: 0,
            ext_len: 0,
            dict_limit: 0,
            mid: None,
            history_len: 0,
            history: [0u8; LZ4_HISTORY_MAX],
        }
    }
}

impl Default for DecompressionCtx {
    fn default() -> Self {
        Self {
            stage: DStage::GetFrameHeader,
            skippable: false,
            block_size_id: 0,
            block_independent: false,
            block_checksum: false,
            content_checksum: false,
            content_size: 0,
            dict_id: 0,
            frame_remaining: 0,
            max_block: 0,
            tmp_in: Vec::new(),
            tmp_in_size: 0,
            tmp_in_target: 0,
            tmp_out: Vec::new(),
            tmp_out_start: 0,
            tmp_out_size: 0,
            dictionary: Vec::new(),
            content_hasher: XxHash32::new(0),
            block_hasher: XxHash32::new(0),
            skip_checksums: false,
            header: [0; LZ4F_MAX_FH_SIZE],
        }
    }
}

/// Library version number; useful to check dll version. Requires v1.3.0+.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_versionNumber() -> c_int {
    LZ4_VERSION_NUMBER
}

/// Library version string; useful to check dll version. Requires v1.7.5+.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub extern "C" fn LZ4_versionString() -> *const c_char {
    LZ4_VERSION_STRING_BYTES.as_ptr() as *const c_char
}

/// `LZ4_compressBound()` :
/// Provides the maximum size that LZ4 compression may output in a "worst case" scenario
/// (input data not compressible). This function is primarily useful for memory allocation
/// purposes (destination buffer size). Note that `LZ4_compress_default()` compresses faster
/// when `dstCapacity` is `>= LZ4_compressBound(srcSize)`.
///
/// - `inputSize` : max supported value is `LZ4_MAX_INPUT_SIZE`
/// - return : maximum output size in a "worst case" scenario,
///   or 0 if input size is incorrect (too large or negative)
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compressBound(size: c_int) -> c_int {
    if !(0..=LZ4_MAX_INPUT_SIZE).contains(&size) {
        0
    } else {
        size + (size / 255) + 16
    }
}

/// `LZ4_compress_default()` :
/// Compresses `srcSize` bytes from buffer `src` into already-allocated `dst` buffer of size
/// `dstCapacity`. Compression is guaranteed to succeed if `dstCapacity >= LZ4_compressBound(srcSize)`.
/// It also runs faster, so it's a recommended setting.
/// If the function cannot compress `src` into a more limited `dst` budget, compression stops
/// *immediately*, and the function result is zero. In which case, `dst` content is undefined (invalid).
///
/// - `srcSize` : max supported value is `LZ4_MAX_INPUT_SIZE`.
/// - `dstCapacity` : size of buffer `dst` (which must be already allocated).
/// - return : the number of bytes written into buffer `dst` (necessarily `<= dstCapacity`)
///   or 0 if compression fails.
///
/// Note : This function is protected against buffer overflow scenarios
/// (never writes outside `dst` buffer, nor reads outside `source` buffer).
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress_default(
    source: *const c_char,
    dest: *mut c_char,
    sourceSize: c_int,
    maxDestSize: c_int,
) -> c_int {
    LZ4_compress_fast(source, dest, sourceSize, maxDestSize, 1)
}

/// Obsolete compression function (since v1.7.3). Use `LZ4_compress_default()` instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress(
    source: *const c_char,
    dest: *mut c_char,
    sourceSize: c_int,
) -> c_int {
    LZ4_compress_default(source, dest, sourceSize, LZ4_compressBound(sourceSize))
}

/// Obsolete compression function (since v1.7.3). Use `LZ4_compress_default()` instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress_limitedOutput(
    source: *const c_char,
    dest: *mut c_char,
    sourceSize: c_int,
    maxOutputSize: c_int,
) -> c_int {
    LZ4_compress_default(source, dest, sourceSize, maxOutputSize)
}

/// Obsolete compression function (since v1.7.3). Use `LZ4_compress_fast_extState()` instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress_withState(
    state: *mut c_void,
    source: *const c_char,
    dest: *mut c_char,
    inputSize: c_int,
) -> c_int {
    LZ4_compress_fast_extState(
        state,
        source,
        dest,
        inputSize,
        LZ4_compressBound(inputSize),
        1,
    )
}

/// Obsolete compression function (since v1.7.3). Use `LZ4_compress_fast_extState()` instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress_limitedOutput_withState(
    state: *mut c_void,
    source: *const c_char,
    dest: *mut c_char,
    inputSize: c_int,
    maxOutputSize: c_int,
) -> c_int {
    LZ4_compress_fast_extState(state, source, dest, inputSize, maxOutputSize, 1)
}

/// `LZ4_compress_fast()` :
/// Same as `LZ4_compress_default()`, but allows selection of "acceleration" factor.
/// The larger the acceleration value, the faster the algorithm, but also the lesser the
/// compression. It's a trade-off. It can be fine tuned, with each successive value providing
/// roughly +~3% to speed. An acceleration value of "1" is the same as regular
/// `LZ4_compress_default()`. Values `<= 0` will be replaced by `LZ4_ACCELERATION_DEFAULT`
/// (currently == 1). Values `> LZ4_ACCELERATION_MAX` will be replaced by `LZ4_ACCELERATION_MAX`
/// (currently == 65537).
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress_fast(
    source: *const c_char,
    dest: *mut c_char,
    sourceSize: c_int,
    maxDestSize: c_int,
    acceleration: c_int,
) -> c_int {
    if !(0..=LZ4_MAX_INPUT_SIZE).contains(&sourceSize)
        || maxDestSize <= 0
        || (sourceSize > 0 && source.is_null())
        || dest.is_null()
    {
        return 0;
    }
    let src = if sourceSize == 0 {
        &[]
    } else {
        slice::from_raw_parts(source as *const u8, sourceSize as usize)
    };
    let dst = slice::from_raw_parts_mut(dest as *mut u8, maxDestSize as usize);
    compress_block(src, dst, normalize_acceleration(acceleration)).map_or(0, |n| n as c_int)
}

/// Returns the size in bytes required for an `LZ4_compress_fast_extState()` state buffer.
/// Allocate on 8-byte boundaries (a normal `malloc()` is sufficient).
#[cfg_attr(feature = "c-abi", no_mangle)]
pub extern "C" fn LZ4_sizeofState() -> c_int {
    std::mem::size_of::<FastStream>() as c_int
}

/// `LZ4_compress_fast_extState()` :
/// Same as `LZ4_compress_fast()`, using an externally allocated memory space for its state.
/// Use `LZ4_sizeofState()` to know how much memory must be allocated, and allocate it on
/// 8-byte boundaries (using `malloc()` typically). Then, provide this buffer as `state` to
/// the compression function.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress_fast_extState(
    state: *mut c_void,
    source: *const c_char,
    dest: *mut c_char,
    sourceSize: c_int,
    maxDestSize: c_int,
    acceleration: c_int,
) -> c_int {
    if !(0..=LZ4_MAX_INPUT_SIZE).contains(&sourceSize)
        || maxDestSize <= 0
        || (sourceSize > 0 && source.is_null())
        || dest.is_null()
        || state.is_null()
    {
        return 0;
    }
    let src = if sourceSize == 0 {
        &[]
    } else {
        slice::from_raw_parts(source as *const u8, sourceSize as usize)
    };
    let dst = slice::from_raw_parts_mut(dest as *mut u8, maxDestSize as usize);
    compress_block_ext_state(state, src, dst, normalize_acceleration(acceleration))
        .map_or(0, |n| n as c_int)
}

/// `LZ4_compress_fast_extState_fastReset()` :
/// A variant of `LZ4_compress_fast_extState()`.
///
/// Using this variant avoids an expensive initialization step. It is only safe to call if
/// the state buffer is known to be correctly initialized already (see `LZ4_resetStream_fast()`
/// for a definition of "correctly initialized"). From a high level, the difference is that
/// this function initializes the provided state with a call to something like
/// `LZ4_resetStream_fast()` while `LZ4_compress_fast_extState()` starts with a call to
/// `LZ4_resetStream()`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress_fast_extState_fastReset(
    state: *mut c_void,
    source: *const c_char,
    dest: *mut c_char,
    sourceSize: c_int,
    maxDestSize: c_int,
    acceleration: c_int,
) -> c_int {
    LZ4_compress_fast_extState(state, source, dest, sourceSize, maxDestSize, acceleration)
}

// A null pointer represents an empty input in the block APIs. Avoid
// constructing a Rust slice from it, even with a length of zero.
unsafe fn block_input<'a>(src: *const c_char, size: c_int) -> Option<&'a [u8]> {
    if size == 0 {
        Some(&[])
    } else if src.is_null() || !(1..=LZ4_MAX_INPUT_SIZE).contains(&size) {
        None
    } else {
        Some(slice::from_raw_parts(src.cast(), size as usize))
    }
}

unsafe fn compress_dest_size_entry(
    src: *const c_char,
    dst: *mut c_char,
    size: *mut c_int,
    capacity: c_int,
    acceleration: c_int,
) -> c_int {
    if dst.is_null() || size.is_null() || capacity <= 0 {
        return 0;
    }
    let Some(input) = block_input(src, *size) else {
        return 0;
    };
    let output = slice::from_raw_parts_mut(dst.cast(), capacity as usize);
    let acceleration = normalize_acceleration(acceleration);
    if capacity >= LZ4_compressBound(*size) {
        return compress_block(input, output, acceleration).map_or(0, |n| n as c_int);
    }
    let Some((consumed, written)) = compress_dest_size(input, output, acceleration) else {
        return 0;
    };
    *size = consumed as c_int;
    written as c_int
}

/// `LZ4_compress_destSize()` :
/// Reverse the logic: compresses as much data as possible from `src` buffer into already
/// allocated buffer `dst`, of size `>= dstCapacity`. This function either compresses the
/// entire `src` content into `dst` if it's large enough, or fills `dst` buffer completely
/// with as much data as possible from `src`. Note: acceleration parameter is fixed to "default".
///
/// - `*srcSizePtr` : in+out parameter. Initially contains size of input. Will be modified to
///   indicate how many bytes were read from `src` to fill `dst`. New value is
///   necessarily `<=` input value.
/// - return : Nb bytes written into `dst` (necessarily `<= dstCapacity`) or 0 if compression
///   fails.
///
/// Note : `targetDstSize` must be `>= 1`, because it's the smallest valid lz4 payload.
///
/// Note 2 : from v1.8.2 to v1.9.1, this function had a bug (fixed in v1.9.2+): the produced
///          compressed content could, in rare circumstances, require to be decompressed into
///          a destination buffer larger by at least 1 byte than `decompressedSize`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress_destSize(
    src: *const c_char,
    dst: *mut c_char,
    srcSizePtr: *mut c_int,
    targetDstSize: c_int,
) -> c_int {
    compress_dest_size_entry(src, dst, srcSizePtr, targetDstSize, 1)
}

/// `LZ4_compress_destSize_extState()` : introduced in v1.10.0.
/// Same as `LZ4_compress_destSize()`, but using an externally allocated state. Also exposes
/// `acceleration`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress_destSize_extState(
    state: *mut c_void,
    src: *const c_char,
    dst: *mut c_char,
    srcSizePtr: *mut c_int,
    targetDstSize: c_int,
    acceleration: c_int,
) -> c_int {
    // lz4.c:1493 leaves the external state clean on every return. Our
    // fill parser uses local scratch space, so initialize the caller's
    // stream once and leave it untouched during compression.
    if LZ4_initStream(state, LZ4_sizeofState() as usize).is_null() {
        return 0;
    }
    compress_dest_size_entry(src, dst, srcSizePtr, targetDstSize, acceleration)
}

/// `LZ4_compress_HC()` :
/// Compress data from `src` into `dst`, using the powerful but slower "HC" algorithm.
/// `dst` must be already allocated. Compression is guaranteed to succeed if
/// `dstCapacity >= LZ4_compressBound(srcSize)`. Max supported `srcSize` value is
/// `LZ4_MAX_INPUT_SIZE`. `compressionLevel` : any value between 1 and `LZ4HC_CLEVEL_MAX`
/// will work. Values `> LZ4HC_CLEVEL_MAX` behave the same as `LZ4HC_CLEVEL_MAX`.
///
/// - return : the number of bytes written into `dst` or 0 if compression fails.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress_HC(
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
    dstCapacity: c_int,
    compressionLevel: c_int,
) -> c_int {
    let Some(src_slice) = block_input(src, srcSize) else {
        return 0;
    };
    if dstCapacity <= 0 || dst.is_null() {
        return 0;
    }
    let dst = slice::from_raw_parts_mut(dst as *mut u8, dstCapacity as usize);
    compress_block_hc(src_slice, dst, compressionLevel, false).map_or(0, |n| n as c_int)
}

/// Returns the size in bytes required for an `LZ4_compress_HC_extStateHC()` state buffer.
/// Memory segment must be aligned on 8-byte boundaries.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub extern "C" fn LZ4_sizeofStateHC() -> c_int {
    cmp::max(
        std::mem::size_of::<HcStreamCtx>(),
        std::mem::align_of::<HcStreamCtx>(),
    ) as c_int
}

/// `LZ4_compress_HC_extStateHC()` :
/// Same as `LZ4_compress_HC()`, but using an externally allocated memory segment for `state`.
/// `state` size is provided by `LZ4_sizeofStateHC()`. Memory segment must be aligned on
/// 8-byte boundaries (which a normal `malloc()` should do properly).
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress_HC_extStateHC(
    stateHC: *mut c_void,
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
    maxDstSize: c_int,
    compressionLevel: c_int,
) -> c_int {
    // Mirror lz4hc.c:1561: full init (which validates size and alignment),
    // then the fast-reset path. `HcStreamCtx` owns no heap memory, so
    // re-initializing a previously used state does not leak.
    if LZ4_initStreamHC(stateHC, LZ4_sizeofStateHC() as size_t).is_null() {
        return 0;
    }
    LZ4_compress_HC_extStateHC_fastReset(stateHC, src, dst, srcSize, maxDstSize, compressionLevel)
}

/// `LZ4_compress_HC_extStateHC_fastReset()` :
/// A variant of `LZ4_compress_HC_extStateHC()`.
///
/// Using this variant avoids an expensive initialization step. It is only safe to call if
/// the state buffer is known to be correctly initialized already. The difference is that
/// this function initializes the provided state with a call to `LZ4_resetStreamHC_fast()`
/// while `LZ4_compress_HC_extStateHC()` starts with a call to `LZ4_resetStreamHC()`.
/// Returns 0 if `state` is not correctly aligned.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress_HC_extStateHC_fastReset(
    state: *mut c_void,
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
    dstCapacity: c_int,
    compressionLevel: c_int,
) -> c_int {
    if state.is_null() || !(state as usize).is_multiple_of(std::mem::align_of::<HcStreamCtx>()) {
        return 0;
    }
    if srcSize < 0 || dstCapacity <= 0 || (srcSize > 0 && src.is_null()) || dst.is_null() {
        return 0;
    }
    // Mirror lz4hc.c:1549: LZ4_resetStreamHC_fast() + LZ4HC_init_internal(src),
    // so no previous history is referenced: each call is independent.
    let ctx = &mut *(state as *mut HcStreamCtx);
    ctx.reset_fast(compressionLevel);
    ctx.init_internal(src as usize);
    let src_slice: &[u8] = if srcSize == 0 {
        &[]
    } else {
        slice::from_raw_parts(src as *const u8, srcSize as usize)
    };
    let dst_slice = slice::from_raw_parts_mut(dst as *mut u8, dstCapacity as usize);
    compress_hc_stream_block(
        ctx,
        src_slice,
        dst_slice,
        normalize_hc_level(compressionLevel),
    )
}

/// `LZ4_compress_HC_destSize()` : v1.9.0+
/// Will compress as much data as possible from `src` to fit into `targetDstSize` budget.
/// Result is provided in 2 parts :
/// - return : the number of bytes written into `dst` (necessarily `<= targetDstSize`) or 0
///   if compression fails.
/// - `*srcSizePtr` : on success, updated to indicate how many bytes were read from `src`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress_HC_destSize(
    stateHC: *mut c_void,
    src: *const c_char,
    dst: *mut c_char,
    srcSizePtr: *mut c_int,
    targetDstSize: c_int,
    compressionLevel: c_int,
) -> c_int {
    if stateHC.is_null()
        || dst.is_null()
        || srcSizePtr.is_null()
        || (*srcSizePtr != 0 && src.is_null())
        || *srcSizePtr < 0
        || *srcSizePtr > LZ4_MAX_INPUT_SIZE
        || targetDstSize <= 0
    {
        return 0;
    }

    let stream = LZ4_initStreamHC(stateHC, LZ4_sizeofStateHC() as usize);
    if stream.is_null() {
        return 0;
    }
    LZ4_setCompressionLevel(stream, compressionLevel);
    LZ4_compress_HC_continue_destSize(stream, src, dst, srcSizePtr, targetDstSize)
}

/// Deprecated HC compression function. Use `LZ4_compress_HC()` instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compressHC(
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
) -> c_int {
    LZ4_compress_HC(src, dst, srcSize, LZ4_compressBound(srcSize), 0)
}

/// Deprecated HC compression function. Use `LZ4_compress_HC()` instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compressHC_limitedOutput(
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
    maxDstSize: c_int,
) -> c_int {
    LZ4_compress_HC(src, dst, srcSize, maxDstSize, 0)
}

/// Deprecated HC compression function. Use `LZ4_compress_HC()` instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compressHC2(
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
    cLevel: c_int,
) -> c_int {
    LZ4_compress_HC(src, dst, srcSize, LZ4_compressBound(srcSize), cLevel)
}

/// Deprecated HC compression function. Use `LZ4_compress_HC()` instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compressHC2_limitedOutput(
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
    maxDstSize: c_int,
    cLevel: c_int,
) -> c_int {
    LZ4_compress_HC(src, dst, srcSize, maxDstSize, cLevel)
}

/// Deprecated HC compression function. Use `LZ4_compress_HC_extStateHC()` instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compressHC_withStateHC(
    state: *mut c_void,
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
) -> c_int {
    LZ4_compress_HC_extStateHC(state, src, dst, srcSize, LZ4_compressBound(srcSize), 0)
}

/// Deprecated HC compression function. Use `LZ4_compress_HC_extStateHC()` instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compressHC_limitedOutput_withStateHC(
    state: *mut c_void,
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
    maxDstSize: c_int,
) -> c_int {
    LZ4_compress_HC_extStateHC(state, src, dst, srcSize, maxDstSize, 0)
}

/// Deprecated HC compression function. Use `LZ4_compress_HC_extStateHC()` instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compressHC2_withStateHC(
    state: *mut c_void,
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
    cLevel: c_int,
) -> c_int {
    LZ4_compress_HC_extStateHC(state, src, dst, srcSize, LZ4_compressBound(srcSize), cLevel)
}

/// Deprecated HC compression function. Use `LZ4_compress_HC_extStateHC()` instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compressHC2_limitedOutput_withStateHC(
    state: *mut c_void,
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
    maxDstSize: c_int,
    cLevel: c_int,
) -> c_int {
    LZ4_compress_HC_extStateHC(state, src, dst, srcSize, maxDstSize, cLevel)
}

/// `LZ4_decompress_safe()` :
/// - `compressedSize` : is the exact complete size of the compressed block.
/// - `dstCapacity` : is the size of destination buffer (which must be already allocated),
///   presumed an upper bound of decompressed size.
/// - return : the number of bytes decompressed into destination buffer (necessarily
///   `<= dstCapacity`). If destination buffer is not large enough, decoding will
///   stop and output an error code (negative value). If the source stream is
///   detected malformed, the function will stop decoding and return a negative result.
///
/// Note 1 : This function is protected against malicious data packets: it will never write
/// outside `dst` buffer, nor read outside `source` buffer, even if the compressed block is
/// maliciously modified to order the decoder to do these actions. In such case, the decoder
/// stops immediately, and considers the compressed block malformed.
///
/// Note 2 : `compressedSize` and `dstCapacity` must be provided to the function, the
/// compressed block does not contain them.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_decompress_safe(
    source: *const c_char,
    dest: *mut c_char,
    compressedSize: c_int,
    maxDecompressedSize: c_int,
) -> c_int {
    if source.is_null()
        || compressedSize < 0
        || maxDecompressedSize < 0
        || (dest.is_null() && maxDecompressedSize > 0)
    {
        return -1;
    }
    // Mirrors upstream `LZ4_decompress_safe` (lz4.c:2447).
    decompress_generic::<false, false>(
        source as *const u8,
        dest as *mut u8,
        compressedSize as usize,
        maxDecompressedSize as usize,
        0,
        ptr::null(),
        0,
    )
}

/// `LZ4_decompress_safe_usingDict()` :
/// Works the same as a combination of `LZ4_setStreamDecode()` followed by
/// `LZ4_decompress_safe_continue()`. However, it's stateless: it doesn't need any
/// `LZ4_streamDecode_t` state. Dictionary is presumed stable: it must remain accessible
/// and unmodified during decompression.
///
/// Performance tip : Decompression speed can be substantially increased when
/// `dst == dictStart + dictSize`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_decompress_safe_usingDict(
    source: *const c_char,
    dest: *mut c_char,
    compressedSize: c_int,
    maxDecompressedSize: c_int,
    dictStart: *const c_char,
    dictSize: c_int,
) -> c_int {
    // Mirrors upstream `LZ4_decompress_safe_usingDict` (lz4.c:2715-2727):
    // dispatch by dict layout to the corresponding specialised decoder.
    if dictSize == 0 {
        return LZ4_decompress_safe(source, dest, compressedSize, maxDecompressedSize);
    }
    if compressedSize < 0
        || maxDecompressedSize < 0
        || dictSize < 0
        || source.is_null()
        || (dest.is_null() && maxDecompressedSize > 0)
        || dictStart.is_null()
    {
        return -1;
    }
    if (dictStart as *const u8).wrapping_add(dictSize as usize) == dest as *const u8 {
        if dictSize as usize >= 64 * 1024 - 1 {
            return LZ4_decompress_safe_withPrefix64k(
                source,
                dest,
                compressedSize,
                maxDecompressedSize,
            );
        }
        // `LZ4_decompress_safe_withSmallPrefix`.
        return decompress_generic::<false, false>(
            source as *const u8,
            dest as *mut u8,
            compressedSize as usize,
            maxDecompressedSize as usize,
            dictSize as usize,
            ptr::null(),
            0,
        );
    }
    // `LZ4_decompress_safe_forceExtDict`.
    decompress_generic::<false, true>(
        source as *const u8,
        dest as *mut u8,
        compressedSize as usize,
        maxDecompressedSize as usize,
        0,
        dictStart as *const u8,
        dictSize as usize,
    )
}

/// `LZ4_decompress_safe_partial()` :
/// Decompress an LZ4 compressed block, of size `srcSize` at position `src`, into destination
/// buffer `dst` of size `dstCapacity`. Up to `targetOutputSize` bytes will be decoded. The
/// function stops decoding on reaching this objective. This can be useful to boost performance
/// whenever only the beginning of a block is required.
///
/// - return : the number of bytes decoded in `dst` (necessarily `<= targetOutputSize`). If
///   source stream is detected malformed, function returns a negative result.
///
/// Note 1 : return can be `< targetOutputSize`, if compressed block contains less data.
/// Note 2 : `targetOutputSize` must be `<= dstCapacity`.
/// Note 3 : If `srcSize` is the exact size of the block, then `targetOutputSize` can be any
///          value, including larger than the block's decompressed size. The function will,
///          at most, generate block's decompressed size.
/// Note 4 : If `srcSize` is _larger_ than block's compressed size, then `targetOutputSize`
///          **MUST** be `<=` block's decompressed size. Otherwise, *silent corruption will occur*.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_decompress_safe_partial(
    source: *const c_char,
    dest: *mut c_char,
    compressedSize: c_int,
    targetOutputSize: c_int,
    dstCapacity: c_int,
) -> c_int {
    // Mirrors upstream `LZ4_decompress_safe_partial` (lz4.c:2455).
    let out = cmp::min(targetOutputSize, dstCapacity);
    if source.is_null() || compressedSize < 0 || out < 0 || (dest.is_null() && out > 0) {
        return -1;
    }
    decompress_generic::<true, false>(
        source as *const u8,
        dest as *mut u8,
        compressedSize as usize,
        out as usize,
        0,
        ptr::null(),
        0,
    )
}

/// `LZ4_decompress_safe_partial_usingDict()` :
/// Behaves the same as `LZ4_decompress_safe_partial()` with the added ability to specify a
/// memory segment for past data.
///
/// Performance tip : Decompression speed can be substantially increased when
/// `dst == dictStart + dictSize`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_decompress_safe_partial_usingDict(
    source: *const c_char,
    dest: *mut c_char,
    compressedSize: c_int,
    targetOutputSize: c_int,
    dstCapacity: c_int,
    dictStart: *const c_char,
    dictSize: c_int,
) -> c_int {
    // Mirrors upstream `LZ4_decompress_safe_partial_usingDict` (lz4.c:2730-2743).
    if dictSize == 0 {
        return LZ4_decompress_safe_partial(
            source,
            dest,
            compressedSize,
            targetOutputSize,
            dstCapacity,
        );
    }
    let out = cmp::min(targetOutputSize, dstCapacity);
    if source.is_null()
        || compressedSize < 0
        || out < 0
        || dictSize < 0
        || (dest.is_null() && out > 0)
        || dictStart.is_null()
    {
        return -1;
    }
    if (dictStart as *const u8).wrapping_add(dictSize as usize) == dest as *const u8 {
        // `LZ4_decompress_safe_partial_withPrefix64k` (lowPrefix = dest - 64 KB)
        // or `LZ4_decompress_safe_partial_withSmallPrefix`.
        let prefix = if dictSize as usize >= 64 * 1024 - 1 {
            64 * 1024
        } else {
            dictSize as usize
        };
        return decompress_generic::<true, false>(
            source as *const u8,
            dest as *mut u8,
            compressedSize as usize,
            out as usize,
            prefix,
            ptr::null(),
            0,
        );
    }
    // `LZ4_decompress_safe_partial_forceExtDict`.
    decompress_generic::<true, true>(
        source as *const u8,
        dest as *mut u8,
        compressedSize as usize,
        out as usize,
        0,
        dictStart as *const u8,
        dictSize as usize,
    )
}

/// `LZ4_decoderRingBufferSize()` : v1.8.2+
/// Note : in a ring buffer scenario (optional), blocks are presumed decompressed next to each
/// other up to the moment there is not enough remaining space for next block
/// (`remainingSize < maxBlockSize`), at which stage it resumes from beginning of ring buffer.
/// When setting such a ring buffer for streaming decompression, provides the minimum size of
/// this ring buffer to be compatible with any source respecting `maxBlockSize` condition.
///
/// - return : minimum ring buffer size, or 0 if there is an error (invalid `maxBlockSize`).
#[cfg_attr(feature = "c-abi", no_mangle)]
pub extern "C" fn LZ4_decoderRingBufferSize(maxBlockSize: c_int) -> c_int {
    if !(0..=LZ4_MAX_INPUT_SIZE).contains(&maxBlockSize) {
        return 0;
    }
    let max_block_size = cmp::max(maxBlockSize, 16);
    max_block_size.saturating_add((LZ4_DISTANCE_MAX + 1 + 14) as c_int)
}

/// Deprecated since v1.9.0; use `LZ4_decompress_safe_partial()` instead.
///
/// `LZ4_decompress_fast()` decompresses a block knowing only the uncompressed size. It is
/// no longer faster than `LZ4_decompress_safe()` and is not protected against malformed or
/// malicious inputs.
///
/// - `originalSize` : the uncompressed size to regenerate. `dst` must be already allocated,
///   its size must be `>= originalSize` bytes.
/// - return : number of bytes read from source buffer (== compressed size). The function
///   expects to finish at block's end exactly. If the source stream is detected
///   malformed, the function stops decoding and returns a negative result.
///
/// Note : since `LZ4_decompress_fast*()` doesn't know its `src` size, it may read an unknown
/// amount of input, past input buffer bounds. Match offsets are not validated, so match reads
/// from `src` may underflow too. Use these functions in trusted environments with trusted
/// data **only**.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_decompress_fast(
    source: *const c_char,
    dest: *mut c_char,
    originalSize: c_int,
) -> c_int {
    if originalSize < 0 || source.is_null() || (dest.is_null() && originalSize > 0) {
        return -1;
    }
    // Mirrors upstream `LZ4_decompress_fast` (lz4.c:2464).
    decompress_unsafe_generic(
        source as *const u8,
        dest as *mut u8,
        originalSize as usize,
        0,
        ptr::null(),
        0,
    )
}

/// Deprecated; use `LZ4_decompress_safe_partial_usingDict()` instead.
/// Variant of `LZ4_decompress_fast()` accepting an external dictionary. Same security
/// caveats apply: only use with trusted data.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_decompress_fast_usingDict(
    source: *const c_char,
    dest: *mut c_char,
    originalSize: c_int,
    dictStart: *const c_char,
    dictSize: c_int,
) -> c_int {
    if originalSize < 0
        || dictSize < 0
        || source.is_null()
        || (dest.is_null() && originalSize > 0)
        || (dictSize > 0 && dictStart.is_null())
    {
        return -1;
    }
    // Mirrors upstream `LZ4_decompress_fast_usingDict` (lz4.c:2745).
    if dictSize == 0
        || (dictStart as *const u8).wrapping_add(dictSize as usize) == dest as *const u8
    {
        return decompress_unsafe_generic(
            source as *const u8,
            dest as *mut u8,
            originalSize as usize,
            dictSize as usize,
            ptr::null(),
            0,
        );
    }
    // `LZ4_decompress_fast_extDict`.
    decompress_unsafe_generic(
        source as *const u8,
        dest as *mut u8,
        originalSize as usize,
        0,
        dictStart as *const u8,
        dictSize as usize,
    )
}

/// Obsolete decompression function (since v1.8.0). Use `LZ4_decompress_fast()` instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_uncompress(
    source: *const c_char,
    dest: *mut c_char,
    outputSize: c_int,
) -> c_int {
    LZ4_decompress_fast(source, dest, outputSize)
}

/// Obsolete decompression function (since v1.8.0). Use `LZ4_decompress_safe()` instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_uncompress_unknownOutputSize(
    source: *const c_char,
    dest: *mut c_char,
    isize: c_int,
    maxOutputSize: c_int,
) -> c_int {
    LZ4_decompress_safe(source, dest, isize, maxOutputSize)
}

/// Obsolete streaming decoding function (since v1.7.0). Use `LZ4_decompress_safe_usingDict()`
/// instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_decompress_safe_withPrefix64k(
    source: *const c_char,
    dest: *mut c_char,
    compressedSize: c_int,
    maxDstSize: c_int,
) -> c_int {
    if source.is_null()
        || compressedSize < 0
        || maxDstSize < 0
        || (dest.is_null() && maxDstSize > 0)
    {
        return -1;
    }
    // Mirrors upstream (lz4.c:2475): `withPrefix64k`, lowPrefix = dest - 64 KB.
    // The caller guarantees the 64 KiB preceding `dest` are readable.
    decompress_generic::<false, false>(
        source as *const u8,
        dest as *mut u8,
        compressedSize as usize,
        maxDstSize as usize,
        64 * 1024,
        ptr::null(),
        0,
    )
}

/// Obsolete streaming decoding function (since v1.7.0). Use `LZ4_decompress_fast_usingDict()`
/// instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_decompress_fast_withPrefix64k(
    source: *const c_char,
    dest: *mut c_char,
    originalSize: c_int,
) -> c_int {
    if originalSize < 0 || source.is_null() || (dest.is_null() && originalSize > 0) {
        return -1;
    }
    // Mirrors upstream (lz4.c:2492): prefix of 64 KB before `dest`.
    decompress_unsafe_generic(
        source as *const u8,
        dest as *mut u8,
        originalSize as usize,
        64 * 1024,
        ptr::null(),
        0,
    )
}

/// Deprecated; consider migrating towards `LZ4_decompress_safe_continue()` instead.
/// (Note that the contract differs: that variant requires the block's compressed size,
/// instead of decompressed size.)
///
/// Streaming variant of `LZ4_decompress_fast()` that uses the previously decoded data as a
/// dictionary. Same security caveats apply as `LZ4_decompress_fast()`: use only with trusted
/// data.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_decompress_fast_continue(
    stream: *mut LZ4StreamDecode,
    source: *const c_char,
    dest: *mut c_char,
    originalSize: c_int,
) -> c_int {
    if stream.is_null() || originalSize < 0 || source.is_null() || dest.is_null() {
        return -1;
    }
    let ctx = &mut *(stream as *mut DecodeStreamCtx);
    let history = ctx.history_for(dest as usize);
    let result = decompress_unsafe_generic(
        source as *const u8,
        dest as *mut u8,
        originalSize as usize,
        0,
        history.as_ptr(),
        history.len(),
    );
    if result <= 0 {
        return result;
    }
    let dst = slice::from_raw_parts(dest as *const u8, originalSize as usize);
    ctx.record(dst);
    result
}

/// Tells when an `LZ4F_*` function result is an error code.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub extern "C" fn LZ4F_isError(code: size_t) -> c_uint {
    (code > lz4f_error(LZ4F_ERROR_MAX_CODE)) as c_uint
}

/// Returns the error code string corresponding to `code`; for debugging.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub extern "C" fn LZ4F_getErrorName(code: size_t) -> *const c_char {
    match code {
        ERROR_MAX_BLOCK_SIZE_INVALID => ERROR_MAX_BLOCK_SIZE_NAME.as_ptr() as *const c_char,
        ERROR_BLOCK_MODE_INVALID => ERROR_BLOCK_MODE_NAME.as_ptr() as *const c_char,
        ERROR_PARAMETER_INVALID => ERROR_PARAMETER_INVALID_NAME.as_ptr() as *const c_char,
        ERROR_COMPRESSION_LEVEL_INVALID => ERROR_COMPRESSION_LEVEL_NAME.as_ptr() as *const c_char,
        ERROR_HEADER_VERSION_WRONG => ERROR_HEADER_VERSION_NAME.as_ptr() as *const c_char,
        ERROR_BLOCK_CHECKSUM_INVALID => ERROR_BLOCK_CHECKSUM_NAME.as_ptr() as *const c_char,
        ERROR_RESERVED_FLAG_SET => ERROR_RESERVED_FLAG_NAME.as_ptr() as *const c_char,
        ERROR_ALLOCATION_FAILED => ERROR_ALLOCATION_FAILED_NAME.as_ptr() as *const c_char,
        ERROR_SRC_SIZE_TOO_LARGE => ERROR_SRC_SIZE_TOO_LARGE_NAME.as_ptr() as *const c_char,
        ERROR_FRAME_SIZE_WRONG => ERROR_FRAME_SIZE_NAME.as_ptr() as *const c_char,
        ERROR_FRAME_TYPE_UNKNOWN => ERROR_FRAME_TYPE_NAME.as_ptr() as *const c_char,
        ERROR_SRC_PTR_WRONG => ERROR_SRC_PTR_NAME.as_ptr() as *const c_char,
        ERROR_DECOMPRESSION_FAILED => ERROR_DECOMPRESSION_FAILED_NAME.as_ptr() as *const c_char,
        ERROR_HEADER_CHECKSUM_INVALID => ERROR_HEADER_CHECKSUM_NAME.as_ptr() as *const c_char,
        ERROR_DST_TOO_SMALL => ERROR_DST_NAME.as_ptr() as *const c_char,
        ERROR_BAD_HEADER => ERROR_BAD_HEADER_NAME.as_ptr() as *const c_char,
        ERROR_CHECKSUM_INVALID => ERROR_CHECKSUM_NAME.as_ptr() as *const c_char,
        ERROR_FRAME_DECODING_ALREADY_STARTED => {
            ERROR_FRAME_DECODING_ALREADY_STARTED_NAME.as_ptr() as *const c_char
        }
        ERROR_COMPRESSION_STATE_UNINITIALIZED => {
            ERROR_COMPRESSION_STATE_UNINITIALIZED_NAME.as_ptr() as *const c_char
        }
        ERROR_PARAMETER_NULL => ERROR_PARAMETER_NULL_NAME.as_ptr() as *const c_char,
        ERROR_IO_WRITE => ERROR_IO_WRITE_NAME.as_ptr() as *const c_char,
        ERROR_IO_READ => ERROR_IO_READ_NAME.as_ptr() as *const c_char,
        ERROR_GENERIC => ERROR_GENERIC_NAME.as_ptr() as *const c_char,
        _ => ERROR_UNSPECIFIED_NAME.as_ptr() as *const c_char,
    }
}

/// Returns the `LZ4F_errorCodes` enum value corresponding to a function result.
/// Returns 0 (`LZ4F_OK_NoError`) when the result is not an error.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub extern "C" fn LZ4F_getErrorCode(code: size_t) -> c_uint {
    if LZ4F_isError(code) == 0 {
        0
    } else {
        (usize::MAX - code + 1) as c_uint
    }
}

/// Returns the value of `LZ4F_VERSION` the library was compiled with.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub extern "C" fn LZ4F_getVersion() -> c_uint {
    LZ4F_VERSION
}

/// Returns the maximum allowed compression level (currently 12). Available since v1.8.0.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub extern "C" fn LZ4F_compressionLevel_max() -> c_int {
    LZ4HC_CLEVEL_MAX
}

/// `LZ4F_getBlockSize()` :
/// - return : in scalar format (`size_t`), the maximum block size associated with
///   `blockSizeID`, or an error code (can be tested using `LZ4F_isError()`) if
///   `blockSizeID` is invalid.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub extern "C" fn LZ4F_getBlockSize(blockSizeID: c_uint) -> size_t {
    let blockSizeID = if blockSizeID == 0 { 4 } else { blockSizeID };
    if !(4..=7).contains(&blockSizeID) {
        return ERROR_MAX_BLOCK_SIZE_INVALID;
    }
    block_max_size(blockSizeID as u8)
}

/// `LZ4F_createCompressionContext()` :
/// The first thing to do is to create a compressionContext object, which will keep track of
/// operation state during streaming compression. `version` provided MUST be `LZ4F_VERSION`.
/// It is intended to track potential version mismatch, notably when using DLL. The function
/// provides a pointer to a fully allocated `LZ4F_cctx` object. `cctxPtr` MUST be `!= NULL`.
/// If return `!= zero`, context creation failed. A created compression context can be employed
/// multiple times for consecutive streaming operations. Once all streaming compression jobs
/// are completed, the state object can be released using `LZ4F_freeCompressionContext()`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_createCompressionContext(
    ctx: &mut LZ4FCompressionContext,
    version: c_uint,
) -> LZ4FErrorCode {
    if version != LZ4F_VERSION {
        return ERROR_PARAMETER_INVALID;
    }
    let inner = Box::new(CompressionCtx {
        prefs: FramePrefs::default(),
        content_hasher: XxHash32::new(0),
        dictionary: Vec::new(),
        pending: Vec::new(),
        total_input: 0,
        external_dictionary: false,
        fast: None,
        mid: None,
        hc_cdict: None,
        buffered_history: false,
        prefix_len: 0,
        last_end: 0,
        raw: false,
        started: false,
    });
    ctx.0 = Box::into_raw(inner) as *mut c_void;
    0
}

/// Releases an `LZ4F_cctx` previously created by `LZ4F_createCompressionContext()`.
/// Always successful: the return value can be ignored. Works fine with `NULL` input pointers
/// (does nothing).
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_freeCompressionContext(ctx: LZ4FCompressionContext) -> LZ4FErrorCode {
    if !ctx.0.is_null() {
        drop(Box::from_raw(ctx.0 as *mut CompressionCtx));
    }
    0
}

/// Context size inspection (v1.10.1+). Returns the total memory footprint of the provided
/// compression context, or 0 if `ctx` is null.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_cctx_size(ctx: LZ4FCompressionContext) -> size_t {
    if ctx.0.is_null() {
        0
    } else {
        let inner = &*ctx.0.cast::<CompressionCtx>();
        std::mem::size_of::<CompressionCtx>()
            + inner.pending.capacity()
            + inner.dictionary.capacity()
            + inner.fast.as_deref().map_or(0, std::mem::size_of_val)
            + inner.mid.as_deref().map_or(0, std::mem::size_of_val)
            + inner.hc_cdict.as_ref().map_or(0, |hc| {
                std::mem::size_of_val(&*hc.hash) + std::mem::size_of_val(&*hc.chain)
            })
    }
}

/// `LZ4F_compressBegin()` :
/// Will write the frame header into `dstBuffer`. `dstCapacity` must be
/// `>= LZ4F_HEADER_SIZE_MAX` bytes. `prefsPtr` is optional: NULL can be provided to set all
/// preferences to default.
///
/// - return : number of bytes written into `dstBuffer` for the header, or an error code
///   (which can be tested using `LZ4F_isError()`).
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_compressBegin(
    ctx: LZ4FCompressionContext,
    dstBuffer: *mut u8,
    dstMaxSize: size_t,
    preferencesPtr: *const LZ4FPreferences,
) -> LZ4FErrorCode {
    if ctx.0.is_null() || dstBuffer.is_null() {
        return ERROR_PARAMETER_NULL;
    }
    let inner = &mut *(ctx.0 as *mut CompressionCtx);
    if dstMaxSize < LZ4F_MAX_FH_SIZE {
        return ERROR_DST_TOO_SMALL;
    }
    inner.fast = None;
    inner.mid = None;
    inner.hc_cdict = None;
    inner.buffered_history = false;
    inner.prefix_len = 0;
    inner.last_end = 0;
    inner.raw = false;
    inner.prefs = preferences_from_ptr(preferencesPtr);
    inner.content_hasher = XxHash32::new(0);
    inner.dictionary.clear();
    inner.pending.clear();
    inner.total_input = 0;
    inner.external_dictionary = false;
    inner.started = true;
    let header = frame_header(inner.prefs);
    ptr::copy_nonoverlapping(header.as_ptr(), dstBuffer, header.len());
    header.len()
}

/// `LZ4F_compressBegin_usingDict()` : stable since v1.10
/// Initialises dictionary compression streaming, and writes the frame header into `dstBuffer`.
/// `dstCapacity` must be `>= LZ4F_HEADER_SIZE_MAX` bytes. `prefsPtr` is optional: one may
/// provide NULL as argument, however it's the only way to provide `dictID` in the frame
/// header. `dictBuffer` must outlive the compression session.
///
/// - return : number of bytes written into `dstBuffer` for the header, or an error code
///   (which can be tested using `LZ4F_isError()`).
///
/// NOTE: The LZ4Frame spec allows each independent block to be compressed with the dictionary,
/// but this entry supports a more limited scenario, where only the first block uses the
/// dictionary. For larger inputs, consider `LZ4F_compressFrame_usingCDict()`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_compressBegin_usingDict(
    ctx: LZ4FCompressionContext,
    dstBuffer: *mut c_void,
    dstCapacity: size_t,
    dictBuffer: *const c_void,
    dictSize: size_t,
    preferencesPtr: *const LZ4FPreferences,
) -> LZ4FErrorCode {
    if dictSize > c_int::MAX as usize {
        return ERROR_PARAMETER_INVALID;
    }
    if dictSize > 0 && dictBuffer.is_null() {
        return ERROR_SRC_PTR_WRONG;
    }
    let written = LZ4F_compressBegin(ctx, dstBuffer as *mut u8, dstCapacity, preferencesPtr);
    if LZ4F_isError(written) != 0 {
        return written;
    }
    if dictSize > 0 {
        let inner = &mut *(ctx.0 as *mut CompressionCtx);
        let dict = slice::from_raw_parts(dictBuffer as *const u8, dictSize);
        let keep = cmp::min(dict.len(), LZ4_HISTORY_MAX);
        inner.dictionary.clear();
        inner
            .dictionary
            .extend_from_slice(&dict[dict.len() - keep..]);
        inner.external_dictionary = true;
    }
    written
}

/// `LZ4F_createCDict()` : stable since v1.10
/// When compressing multiple messages / blocks using the same dictionary, it's recommended
/// to initialise it just once. `LZ4F_createCDict()` will create a digested dictionary,
/// ready to start future compression operations without startup delay. An `LZ4F_CDict` can
/// be created once and shared by multiple threads concurrently, since its usage is read-only.
/// `dictBuffer` can be released after `LZ4F_CDict` creation, since its content is copied
/// within the CDict.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_createCDict(
    dictBuffer: *const c_void,
    dictSize: size_t,
) -> *mut LZ4FCDict {
    if dictBuffer.is_null() {
        return ptr::null_mut();
    }
    let mut ctx = CDictCtx::default();
    if dictSize > 0 {
        let dict = slice::from_raw_parts(dictBuffer as *const u8, dictSize);
        let keep = cmp::min(dict.len(), LZ4_HISTORY_MAX);
        ctx.dictionary.extend_from_slice(&dict[dict.len() - keep..]);
    }
    Box::into_raw(Box::new(ctx)) as *mut LZ4FCDict
}

/// Releases an `LZ4F_CDict` created by `LZ4F_createCDict()`. Does nothing if `cdict` is null.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_freeCDict(cdict: *mut LZ4FCDict) {
    if !cdict.is_null() {
        drop(Box::from_raw(cdict as *mut CDictCtx));
    }
}

/// `LZ4F_compressBegin_usingCDict()` : stable since v1.10
/// Initialises streaming dictionary compression, and writes the frame header into `dstBuffer`.
/// `dstCapacity` must be `>= LZ4F_HEADER_SIZE_MAX` bytes. `prefsPtr` is optional: one may
/// provide NULL as argument, but note that it's the only way to insert a `dictID` in the
/// frame header. `cdict` must outlive the compression session.
///
/// - return : number of bytes written into `dstBuffer` for the header, or an error code,
///   which can be tested using `LZ4F_isError()`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_compressBegin_usingCDict(
    ctx: LZ4FCompressionContext,
    dstBuffer: *mut c_void,
    dstCapacity: size_t,
    cdict: *const LZ4FCDict,
    preferencesPtr: *const LZ4FPreferences,
) -> size_t {
    if cdict.is_null() {
        return LZ4F_compressBegin(ctx, dstBuffer as *mut u8, dstCapacity, preferencesPtr);
    }
    let dict = &*(cdict as *const CDictCtx);
    let result = LZ4F_compressBegin_usingDict(
        ctx,
        dstBuffer,
        dstCapacity,
        dict.dictionary.as_ptr() as *const c_void,
        dict.dictionary.len(),
        preferencesPtr,
    );
    if LZ4F_isError(result) == 0 {
        // A digested dictionary is reusable across independent blocks.
        let inner = &mut *(ctx.0 as *mut CompressionCtx);
        inner.external_dictionary = false;
        // CDict's HC tables are always prepared at the default HC level.
        if inner.prefs.compression_level >= 2 && !inner.dictionary.is_empty() {
            inner.hc_cdict = Some(HcTables::dictionary(&inner.dictionary, false));
        }
    }
    result
}

/// `LZ4F_compressBound()` :
/// Provides minimum `dstCapacity` required to guarantee success of `LZ4F_compressUpdate()`,
/// given a `srcSize` and preferences, for a worst case scenario. When `srcSize == 0`,
/// `LZ4F_compressBound()` provides an upper bound for `LZ4F_flush()` and `LZ4F_compressEnd()`
/// instead. Note that the result is only valid for a single invocation of
/// `LZ4F_compressUpdate()`. When invoking `LZ4F_compressUpdate()` multiple times, if the
/// output buffer is gradually filled up instead of emptied and re-used from its start, one
/// must check if there is enough remaining capacity before each invocation, using
/// `LZ4F_compressBound()`.
///
/// `prefsPtr` is optional: when NULL is provided, preferences will be set to cover the
/// worst case scenario.
///
/// tech details: if automatic flushing is not enabled, the return value includes the
/// possibility that internal buffer might already be filled by up to `(blockSize-1)` bytes.
/// It also includes frame footer (ending + checksum), since it might be generated by
/// `LZ4F_compressEnd()`. It does not include the frame header, as it was already generated
/// by `LZ4F_compressBegin()`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_compressBound(
    srcSize: size_t,
    preferencesPtr: *const LZ4FPreferences,
) -> size_t {
    let mut prefs = preferences_from_ptr(preferencesPtr);
    if preferencesPtr.is_null() {
        prefs.block_checksum = true;
        prefs.content_checksum = true;
    }
    frame_bound(
        srcSize,
        prefs,
        if prefs.auto_flush { 0 } else { usize::MAX },
    )
}

// LZ4F_compressBound_internal counts only blocks emitted by this call.
fn frame_bound(size: usize, prefs: FramePrefs, buffered: usize) -> usize {
    let block = block_max_size(prefs.block_size_id);
    let total = size.saturating_add(buffered.min(block - 1));
    let full = total / block;
    let tail = if prefs.auto_flush || size == 0 {
        total % block
    } else {
        0
    };
    let blocks = full + usize::from(tail != 0);
    (full * block + tail)
        .saturating_add(blocks * (4 + 4 * usize::from(prefs.block_checksum)))
        .saturating_add(4 + 4 * usize::from(prefs.content_checksum))
}

/// `LZ4F_compressFrameBound()` :
/// Returns the maximum possible compressed size with `LZ4F_compressFrame()` given `srcSize`
/// and preferences. `preferencesPtr` is optional: it can be replaced by NULL, in which case
/// the function will assume default preferences.
///
/// Note : this result is only usable with `LZ4F_compressFrame()`. It may also be relevant to
/// `LZ4F_compressUpdate()` _only if_ no `flush()` operation is ever performed.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_compressFrameBound(
    srcSize: size_t,
    preferencesPtr: *const LZ4FPreferences,
) -> size_t {
    let mut prefs = preferences_from_ptr(preferencesPtr);
    prefs.auto_flush = true;
    frame_bound(srcSize, prefs, 0).saturating_add(LZ4F_MAX_FH_SIZE)
}

/// `LZ4F_compressFrame()` :
/// Compress `srcBuffer` content into an LZ4-compressed frame. It's a one shot operation,
/// all input content is consumed, and all output is generated.
///
/// Note : it's a stateless operation (no `LZ4F_cctx` state needed).
///
/// - `dstCapacity` MUST be `>= LZ4F_compressFrameBound(srcSize, preferencesPtr)`.
/// - `preferencesPtr` is optional: one can provide NULL, in which case all preferences are
///   set to default.
/// - return : number of bytes written into `dstBuffer`, or an error code if it fails (can
///   be tested using `LZ4F_isError()`).
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_compressFrame(
    dstBuffer: *mut c_void,
    dstCapacity: size_t,
    srcBuffer: *const c_void,
    srcSize: size_t,
    preferencesPtr: *const LZ4FPreferences,
) -> size_t {
    if dstBuffer.is_null() || (srcSize > 0 && srcBuffer.is_null()) {
        return ERROR_PARAMETER_NULL;
    }
    let mut ctx = LZ4FCompressionContext(ptr::null_mut());
    let code = LZ4F_createCompressionContext(&mut ctx, LZ4F_VERSION);
    if LZ4F_isError(code) != 0 {
        return code;
    }
    let result = LZ4F_compressFrame_usingCDict(
        ctx,
        dstBuffer,
        dstCapacity,
        srcBuffer,
        srcSize,
        ptr::null(),
        preferencesPtr,
    );
    LZ4F_freeCompressionContext(ctx);
    result
}

/// `LZ4F_compressFrame_usingCDict()` : stable since v1.10
/// Compress an entire `srcBuffer` into a valid LZ4 frame using a digested Dictionary.
/// `cctx` must point to a context created by `LZ4F_createCompressionContext()`. If
/// `cdict == NULL`, compress without a dictionary. `dstBuffer` MUST be
/// `>= LZ4F_compressFrameBound(srcSize, preferencesPtr)`. If this condition is not
/// respected, function will fail (return an errorCode). The `LZ4F_preferences_t` structure
/// is optional: one may provide NULL as argument, but it's not recommended, as it's the
/// only way to provide `dictID` in the frame header.
///
/// - return : number of bytes written into `dstBuffer`, or an error code if it fails (can
///   be tested using `LZ4F_isError()`).
///
/// Note: for larger inputs generating multiple independent blocks, this entry point uses
/// the dictionary for each block.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_compressFrame_usingCDict(
    ctx: LZ4FCompressionContext,
    dstBuffer: *mut c_void,
    dstCapacity: size_t,
    srcBuffer: *const c_void,
    srcSize: size_t,
    cdict: *const LZ4FCDict,
    preferencesPtr: *const LZ4FPreferences,
) -> size_t {
    if ctx.0.is_null() || dstBuffer.is_null() || (srcSize > 0 && srcBuffer.is_null()) {
        return ERROR_PARAMETER_NULL;
    }
    let dst = dstBuffer as *mut u8;
    if dstCapacity < LZ4F_compressFrameBound(srcSize, preferencesPtr) {
        return ERROR_DST_TOO_SMALL;
    }
    // Every preference field is an integer or a repr(u32) enum with a zero variant.
    let mut prefs = preferencesPtr
        .as_ref()
        .cloned()
        .unwrap_or_else(|| std::mem::zeroed());
    prefs.auto_flush = 1;
    let info = &mut prefs.frame_info;
    if info.content_size != 0 {
        info.content_size = srcSize as u64;
    }
    for id in [
        BlockSize::Max64KB,
        BlockSize::Max256KB,
        BlockSize::Max1MB,
        BlockSize::Max4MB,
    ] {
        if id.get_size() >= srcSize && id.get_size() <= info.block_size_id.get_size() {
            info.block_size_id = id;
            info.block_mode = BlockMode::Independent;
            break;
        }
    }
    let mut pos = LZ4F_compressBegin_usingCDict(ctx, dstBuffer, dstCapacity, cdict, &prefs);
    if LZ4F_isError(pos) != 0 {
        return pos;
    }
    let update = LZ4F_compressUpdate(
        ctx,
        dst.add(pos),
        dstCapacity.saturating_sub(pos),
        srcBuffer as *const u8,
        srcSize,
        ptr::null(),
    );
    if LZ4F_isError(update) != 0 {
        return update;
    }
    pos += update;
    let end = LZ4F_compressEnd(
        ctx,
        dst.add(pos),
        dstCapacity.saturating_sub(pos),
        ptr::null(),
    );
    if LZ4F_isError(end) != 0 {
        return end;
    }
    pos + end
}

/// `LZ4F_compressUpdate()` :
/// Can be called repetitively to compress as much data as necessary.
///
/// Important rule: `dstCapacity` MUST be large enough to ensure operation success even in
/// worst case situations. This value is provided by `LZ4F_compressBound()`. If this
/// condition is not respected, `LZ4F_compressUpdate()` will fail (result is an errorCode).
/// After an error, the state is left in a UB state, and must be re-initialised or freed.
///
/// If previously an uncompressed block was written, buffered data is flushed before
/// appending compressed data is continued.
///
/// `cOptPtr` is optional: NULL can be provided, in which case all options are set to default.
///
/// - return : number of bytes written into `dstBuffer` (it can be zero, meaning input data
///   was just buffered), or an error code if it fails (which can be tested using
///   `LZ4F_isError()`).
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_compressUpdate(
    ctx: LZ4FCompressionContext,
    dstBuffer: *mut u8,
    dstCapacity: size_t,
    srcBuffer: *const u8,
    srcSize: size_t,
    cOptPtr: *const LZ4FCompressOptions,
) -> size_t {
    if ctx.0.is_null() || dstBuffer.is_null() || (srcSize > 0 && srcBuffer.is_null()) {
        return ERROR_PARAMETER_NULL;
    }
    let inner = &mut *(ctx.0 as *mut CompressionCtx);
    if !inner.started {
        return ERROR_COMPRESSION_STATE_UNINITIALIZED;
    }
    let src = if srcSize > 0 {
        slice::from_raw_parts(srcBuffer, srcSize)
    } else {
        &[]
    };
    let stable = cOptPtr.as_ref().is_some_and(|opt| opt.stable_src != 0);
    let result = frame_update(
        inner,
        src,
        slice::from_raw_parts_mut(dstBuffer, dstCapacity),
        false,
    );
    if result != 0
        && LZ4F_isError(result) == 0
        && !stable
        && !inner.prefs.block_independent
        && !inner.buffered_history
        && inner.last_end != 0
    {
        // LZ4F_localSaveDict retains the current prefix, not older extDict bytes.
        inner.buffered_history = true;
        if inner.prefs.compression_level >= LZ4HC_CLEVEL_MIN {
            let keep = if inner.prefix_len < 4 {
                0
            } else {
                inner.prefix_len
            };
            inner
                .dictionary
                .drain(..inner.dictionary.len().saturating_sub(keep));
            inner.prefix_len = inner.dictionary.len();
        }
    }
    result
}

fn frame_update(inner: &mut CompressionCtx, src: &[u8], dst: &mut [u8], raw: bool) -> usize {
    if dst.len() < frame_bound(src.len(), inner.prefs, inner.pending.len())
        || (raw && dst.len() < src.len())
    {
        return ERROR_DST_TOO_SMALL;
    }
    let mut flushed = 0;
    if inner.raw != raw {
        flushed = flush_pending(inner, dst);
        if LZ4F_isError(flushed) != 0 {
            return flushed;
        }
        inner.raw = raw;
    }
    let n = buffer_frame_blocks(inner, src, &mut dst[flushed..]);
    if LZ4F_isError(n) != 0 {
        n
    } else {
        flushed + n
    }
}

fn buffer_frame_blocks(inner: &mut CompressionCtx, src: &[u8], dst: &mut [u8]) -> usize {
    let block_max = block_max_size(inner.prefs.block_size_id);
    if inner.prefs.auto_flush {
        return compress_frame_update_blocks(inner, src, dst, true);
    }

    let mut written = 0usize;
    if !inner.pending.is_empty() {
        let fill = cmp::min(block_max - inner.pending.len(), src.len());
        inner.pending.extend_from_slice(&src[..fill]);
        if inner.pending.len() < block_max {
            return 0;
        }

        let pending = std::mem::take(&mut inner.pending);
        let n = compress_frame_update_block(inner, &pending, dst);
        inner.pending = pending;
        inner.pending.clear();
        if LZ4F_isError(n) != 0 {
            return n;
        }
        written += n;
        let rest = &src[fill..];
        let full_len = rest.len() / block_max * block_max;
        if full_len > 0 {
            let Some(remaining_dst) = dst.get_mut(written..) else {
                return ERROR_DST_TOO_SMALL;
            };
            let n = compress_frame_update_blocks(inner, &rest[..full_len], remaining_dst, false);
            if LZ4F_isError(n) != 0 {
                return n;
            }
            written += n;
        }
        if full_len < rest.len() {
            inner.pending.extend_from_slice(&rest[full_len..]);
        }
        return written;
    }

    let full_len = src.len() / block_max * block_max;
    if full_len > 0 {
        let n = compress_frame_update_blocks(inner, &src[..full_len], dst, false);
        if LZ4F_isError(n) != 0 {
            return n;
        }
        written += n;
    }
    if full_len < src.len() {
        inner.pending.extend_from_slice(&src[full_len..]);
    }
    written
}

fn compress_frame_update_block(inner: &mut CompressionCtx, src: &[u8], dst: &mut [u8]) -> size_t {
    // All blocks entering here were assembled in tmpIn. A saved dictionary
    // immediately precedes the next buffered block in the C implementation.
    if inner.buffered_history {
        inner.last_end = src.as_ptr() as usize;
        if let Some(stream) = &mut inner.fast {
            stream.dict_ptr = inner.last_end.wrapping_sub(stream.dict_size as usize);
        }
    }
    let result = compress_buffered_block(inner, src, dst);
    inner.buffered_history = true;
    result
}

fn compress_buffered_block(inner: &mut CompressionCtx, src: &[u8], dst: &mut [u8]) -> size_t {
    match (
        inner.prefs.block_checksum,
        inner.prefs.content_checksum,
        inner.prefs.block_independent,
    ) {
        (false, false, false) => {
            compress_frame_update_block_flags::<false, false, false>(inner, src, dst)
        }
        (false, false, true) => {
            compress_frame_update_block_flags::<false, false, true>(inner, src, dst)
        }
        (false, true, false) => {
            compress_frame_update_block_flags::<false, true, false>(inner, src, dst)
        }
        (false, true, true) => {
            compress_frame_update_block_flags::<false, true, true>(inner, src, dst)
        }
        (true, false, false) => {
            compress_frame_update_block_flags::<true, false, false>(inner, src, dst)
        }
        (true, false, true) => {
            compress_frame_update_block_flags::<true, false, true>(inner, src, dst)
        }
        (true, true, false) => {
            compress_frame_update_block_flags::<true, true, false>(inner, src, dst)
        }
        (true, true, true) => {
            compress_frame_update_block_flags::<true, true, true>(inner, src, dst)
        }
    }
}

fn compress_frame_update_block_flags<
    const BLOCK_CHECKSUM: bool,
    const CONTENT_CHECKSUM: bool,
    const BLOCK_INDEPENDENT: bool,
>(
    inner: &mut CompressionCtx,
    src: &[u8],
    dst: &mut [u8],
) -> size_t {
    let checksum_len = if BLOCK_CHECKSUM { 4 } else { 0 };
    let raw_needed = 4 + src.len() + checksum_len;
    if dst.len() < raw_needed {
        return ERROR_DST_TOO_SMALL;
    }

    inner.buffered_history = false;
    if !BLOCK_INDEPENDENT {
        if inner.last_end != src.as_ptr() as usize {
            if inner.last_end != 0 {
                inner.hc_cdict = None;
                inner
                    .dictionary
                    .drain(..inner.dictionary.len().saturating_sub(inner.prefix_len));
            }
            inner.prefix_len = 0;
        }
        inner.last_end = (src.as_ptr() as usize).wrapping_add(src.len());
    }
    let compressed_len = if inner.raw {
        None
    } else {
        compress_frame_block(inner, src, &mut dst[4..])
    };
    let (block_len, raw) = match compressed_len {
        Some(len) if len < src.len() => (len, false),
        _ => {
            dst[4..4 + src.len()].copy_from_slice(src);
            (src.len(), true)
        }
    };

    let block_size = (block_len as u32) | if raw { 0x8000_0000 } else { 0 };
    dst[..4].copy_from_slice(&block_size.to_le_bytes());
    if CONTENT_CHECKSUM {
        inner.content_hasher.update(src);
    }
    inner.total_input = inner.total_input.saturating_add(src.len() as u64);
    if !BLOCK_INDEPENDENT && inner.prefs.compression_level >= LZ4HC_CLEVEL_MIN {
        append_hc_dictionary(&mut inner.dictionary, src);
        inner.prefix_len = (inner.prefix_len + src.len()).min(inner.dictionary.len());
        inner.external_dictionary = false;
    } else if inner.external_dictionary {
        inner.dictionary.clear();
        inner.external_dictionary = false;
    }
    let needed = 4 + block_len + checksum_len;
    if BLOCK_CHECKSUM {
        let checksum = xxhash32(&dst[4..4 + block_len], 0);
        dst[4 + block_len..needed].copy_from_slice(&checksum.to_le_bytes());
    }
    needed
}

fn compress_frame_update_blocks(
    inner: &mut CompressionCtx,
    src: &[u8],
    dst: &mut [u8],
    emit_partial: bool,
) -> size_t {
    match (
        inner.prefs.block_checksum,
        inner.prefs.content_checksum,
        inner.prefs.block_independent,
    ) {
        (false, false, false) => {
            compress_frame_update_blocks_flags::<false, false, false>(inner, src, dst, emit_partial)
        }
        (false, false, true) => {
            compress_frame_update_blocks_flags::<false, false, true>(inner, src, dst, emit_partial)
        }
        (false, true, false) => {
            compress_frame_update_blocks_flags::<false, true, false>(inner, src, dst, emit_partial)
        }
        (false, true, true) => {
            compress_frame_update_blocks_flags::<false, true, true>(inner, src, dst, emit_partial)
        }
        (true, false, false) => {
            compress_frame_update_blocks_flags::<true, false, false>(inner, src, dst, emit_partial)
        }
        (true, false, true) => {
            compress_frame_update_blocks_flags::<true, false, true>(inner, src, dst, emit_partial)
        }
        (true, true, false) => {
            compress_frame_update_blocks_flags::<true, true, false>(inner, src, dst, emit_partial)
        }
        (true, true, true) => {
            compress_frame_update_blocks_flags::<true, true, true>(inner, src, dst, emit_partial)
        }
    }
}

fn compress_frame_update_blocks_flags<
    const BLOCK_CHECKSUM: bool,
    const CONTENT_CHECKSUM: bool,
    const BLOCK_INDEPENDENT: bool,
>(
    inner: &mut CompressionCtx,
    src: &[u8],
    dst: &mut [u8],
    emit_partial: bool,
) -> size_t {
    let block_max = block_max_size(inner.prefs.block_size_id);
    if !BLOCK_INDEPENDENT && inner.buffered_history {
        // The dictionary was moved to tmpBuff, so a block read directly from
        // the caller never follows it, wherever the caller's buffer sits.
        inner.last_end = usize::MAX;
        if let Some(stream) = &mut inner.fast {
            stream.dict_ptr = usize::MAX - stream.dict_size as usize;
        }
    }
    let mut written = 0usize;
    let mut chunks = src.chunks_exact(block_max);
    for chunk in &mut chunks {
        let Some(remaining_dst) = dst.get_mut(written..) else {
            return ERROR_DST_TOO_SMALL;
        };
        let n = compress_frame_update_block_flags::<
            BLOCK_CHECKSUM,
            CONTENT_CHECKSUM,
            BLOCK_INDEPENDENT,
        >(inner, chunk, remaining_dst);
        if LZ4F_isError(n) != 0 {
            return n;
        }
        written += n;
    }
    let remainder = chunks.remainder();
    if emit_partial && !remainder.is_empty() {
        let Some(remaining_dst) = dst.get_mut(written..) else {
            return ERROR_DST_TOO_SMALL;
        };
        let n = compress_frame_update_block_flags::<
            BLOCK_CHECKSUM,
            CONTENT_CHECKSUM,
            BLOCK_INDEPENDENT,
        >(inner, remainder, remaining_dst);
        if LZ4F_isError(n) != 0 {
            return n;
        }
        written += n;
    }
    written
}

/// `LZ4F_uncompressedUpdate()` :
/// Can be called repetitively to add data stored as uncompressed blocks.
///
/// Important rule: `dstCapacity` MUST be large enough to store the entire source buffer as
/// no compression is done for this operation. If this condition is not respected,
/// `LZ4F_uncompressedUpdate()` will fail (result is an errorCode). After an error, the
/// state is left in a UB state, and must be re-initialised or freed.
///
/// If previously a compressed block was written, buffered data is flushed first, before
/// appending uncompressed data is continued. This operation is only supported when
/// `LZ4F_blockIndependent` is used.
///
/// `cOptPtr` is optional: NULL can be provided, in which case all options are set to default.
///
/// - return : number of bytes written into `dstBuffer` (it can be zero, meaning input data
///   was just buffered), or an error code if it fails (which can be tested using
///   `LZ4F_isError()`).
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_uncompressedUpdate(
    ctx: LZ4FCompressionContext,
    dstBuffer: *mut c_void,
    dstCapacity: size_t,
    srcBuffer: *const c_void,
    srcSize: size_t,
    _cOptPtr: *const LZ4FCompressOptions,
) -> size_t {
    if ctx.0.is_null() || dstBuffer.is_null() || (srcSize > 0 && srcBuffer.is_null()) {
        return ERROR_PARAMETER_NULL;
    }
    let inner = &mut *(ctx.0 as *mut CompressionCtx);
    if !inner.started {
        return ERROR_COMPRESSION_STATE_UNINITIALIZED;
    }
    let src = if srcSize > 0 {
        slice::from_raw_parts(srcBuffer as *const u8, srcSize)
    } else {
        &[]
    };
    let dst = slice::from_raw_parts_mut(dstBuffer as *mut u8, dstCapacity);
    frame_update(inner, src, dst, true)
}

/// `LZ4F_flush()` :
/// When data must be generated and sent immediately, without waiting for a block to be
/// completely filled, it's possible to call `LZ4F_flush()`. It will immediately compress
/// any data buffered within `cctx`.
///
/// `dstCapacity` must be large enough to ensure the operation will be successful. `cOptPtr`
/// is optional: it's possible to provide NULL, all options will be set to default.
///
/// - return : nb of bytes written into `dstBuffer` (can be zero, when there is no data
///   stored within `cctx`), or an error code if it fails (which can be tested using
///   `LZ4F_isError()`).
///
/// Note : `LZ4F_flush()` is guaranteed to be successful when
/// `dstCapacity >= LZ4F_compressBound(0, prefsPtr)`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_flush(
    ctx: LZ4FCompressionContext,
    dstBuffer: *mut u8,
    dstCapacity: size_t,
    _cOptPtr: *const LZ4FCompressOptions,
) -> size_t {
    if ctx.0.is_null() || dstBuffer.is_null() {
        return ERROR_PARAMETER_NULL;
    }
    let inner = &mut *(ctx.0 as *mut CompressionCtx);
    flush_pending(inner, slice::from_raw_parts_mut(dstBuffer, dstCapacity))
}

fn flush_pending(inner: &mut CompressionCtx, dst: &mut [u8]) -> usize {
    if inner.pending.is_empty() {
        return 0;
    }
    if !inner.started {
        return ERROR_COMPRESSION_STATE_UNINITIALIZED;
    }
    if dst.len() < inner.pending.len() + 8 {
        return ERROR_DST_TOO_SMALL;
    }
    let pending = std::mem::take(&mut inner.pending);
    let n = compress_frame_update_block(inner, &pending, dst);
    if LZ4F_isError(n) == 0 {
        inner.pending.clear();
    } else {
        inner.pending = pending;
    }
    n
}

/// `LZ4F_compressEnd()` :
/// To properly finish an LZ4 frame, invoke `LZ4F_compressEnd()`. It will flush whatever
/// data remained within `cctx` (like `LZ4F_flush()`) and properly finalise the frame, with
/// an endMark and a checksum. `cOptPtr` is optional: NULL can be provided, in which case
/// all options will be set to default.
///
/// - return : nb of bytes written into `dstBuffer`, necessarily `>= 4` (endMark), or an
///   error code if it fails (which can be tested using `LZ4F_isError()`).
///
/// Note : `LZ4F_compressEnd()` is guaranteed to be successful when
/// `dstCapacity >= LZ4F_compressBound(0, prefsPtr)`. A successful call makes `cctx` available
/// again for another compression task.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_compressEnd(
    ctx: LZ4FCompressionContext,
    dstBuffer: *mut u8,
    dstCapacity: size_t,
    _cOptPtr: *const LZ4FCompressOptions,
) -> size_t {
    if ctx.0.is_null() || dstBuffer.is_null() {
        return ERROR_PARAMETER_NULL;
    }
    let inner = &mut *(ctx.0 as *mut CompressionCtx);
    let footer_len = 4 + if inner.prefs.content_checksum { 4 } else { 0 };
    let dst = slice::from_raw_parts_mut(dstBuffer, dstCapacity);
    let pos = flush_pending(inner, dst);
    if LZ4F_isError(pos) != 0 {
        return pos;
    }
    if dstCapacity - pos < footer_len {
        return ERROR_DST_TOO_SMALL;
    }
    dst[pos..pos + 4].copy_from_slice(&0u32.to_le_bytes());
    if inner.prefs.content_checksum {
        dst[pos + 4..pos + 8].copy_from_slice(&inner.content_hasher.digest().to_le_bytes());
    }
    inner.started = false;
    if inner.prefs.content_size != 0 && inner.total_input != inner.prefs.content_size {
        return ERROR_FRAME_SIZE_WRONG;
    }
    pos + footer_len
}

/// `LZ4F_createDecompressionContext()` :
/// Create an `LZ4F_dctx` object, to track all decompression operations. `version` provided
/// MUST be `LZ4F_VERSION`. `dctxPtr` MUST be valid. The function fills `dctxPtr` with the
/// value of a pointer to an allocated and initialised `LZ4F_dctx` object. The return is an
/// errorCode, which can be tested using `LZ4F_isError()`. dctx memory can be released using
/// `LZ4F_freeDecompressionContext()`; its result indicates current state of decompression
/// context when being released. That is, it should be `== 0` if decompression has been
/// completed fully and correctly.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_createDecompressionContext(
    ctx: &mut LZ4FDecompressionContext,
    version: c_uint,
) -> LZ4FErrorCode {
    if version != LZ4F_VERSION {
        return ERROR_PARAMETER_INVALID;
    }
    ctx.0 = Box::into_raw(Box::<DecompressionCtx>::default()) as *mut c_void;
    0
}

/// Releases an `LZ4F_dctx` previously created by `LZ4F_createDecompressionContext()`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_freeDecompressionContext(
    ctx: LZ4FDecompressionContext,
) -> LZ4FErrorCode {
    if !ctx.0.is_null() {
        let boxed = Box::from_raw(ctx.0 as *mut DecompressionCtx);
        return boxed.stage as LZ4FErrorCode;
    }
    0
}

/// Context size inspection (v1.10.1+). Returns the total memory footprint of the provided
/// decompression context, or 0 if `ctx` is null.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_dctx_size(ctx: LZ4FDecompressionContext) -> size_t {
    if ctx.0.is_null() {
        return 0;
    }
    let inner = &*(ctx.0 as *const DecompressionCtx);
    std::mem::size_of::<DecompressionCtx>()
        + inner.tmp_in.capacity()
        + inner.tmp_out.capacity()
        + inner.dictionary.capacity()
}

/// `LZ4F_getFrameInfo()` :
/// This function extracts frame parameters (max blockSize, dictID, etc.). Its usage is
/// optional: user can also invoke `LZ4F_decompress()` directly.
///
/// Extracted information will fill an existing `LZ4F_frameInfo_t` structure. This can be
/// useful for allocation and dictionary identification purposes.
///
/// `LZ4F_getFrameInfo()` can work in the following situations:
///
/// 1) At the beginning of a new frame, before any invocation of `LZ4F_decompress()`. It will
///    decode the header from `srcBuffer`, consuming the header and starting the decoding
///    process. Input size must be large enough to contain the full frame header. Frame
///    header size can be known beforehand by `LZ4F_headerSize()`. Frame header size is
///    variable but is guaranteed to be `>= LZ4F_HEADER_SIZE_MIN` bytes and
///    `<= LZ4F_HEADER_SIZE_MAX` bytes. Hence blindly providing `LZ4F_HEADER_SIZE_MAX` bytes
///    or more will always work. If input size is not large enough, function will fail and
///    return an error code.
///
/// 2) After decoding has been started, it's possible to invoke `LZ4F_getFrameInfo()` anytime
///    to extract already-decoded frame parameters stored within `dctx`. If decoding has
///    barely started and not yet read enough information to decode the header, this fails.
///
/// The number of bytes consumed from `srcBuffer` will be updated in `*srcSizePtr`. The
/// function only consumes bytes when decoding has not yet started, and when decoding the
/// header has been successful. Decompression must then resume from `(srcBuffer + *srcSizePtr)`.
///
/// - return : a hint about how many `srcSize` bytes `LZ4F_decompress()` expects for next
///   call, or an error code which can be tested using `LZ4F_isError()`.
///
/// note 1 : in case of error, `dctx` is not modified. Decoding operation can resume from
///          beginning safely.
/// note 2 : frame parameters are *copied into* an already-allocated `LZ4F_frameInfo_t`
///          structure.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_getFrameInfo(
    ctx: LZ4FDecompressionContext,
    frameInfoPtr: *mut LZ4FFrameInfo,
    srcBuffer: *const u8,
    srcSizePtr: *mut size_t,
) -> size_t {
    if ctx.0.is_null() || frameInfoPtr.is_null() || srcSizePtr.is_null() {
        return ERROR_PARAMETER_NULL;
    }
    let inner = &mut *(ctx.0 as *mut DecompressionCtx);
    if inner.stage > DStage::StoreFrameHeader {
        *srcSizePtr = 0;
        *frameInfoPtr = frame_info_from_decompression_ctx(inner);
        return match frame_decompress(inner, &mut [], &[]) {
            Ok((_, _, hint)) => hint,
            Err(code) => code,
        };
    }
    if inner.stage == DStage::StoreFrameHeader {
        *srcSizePtr = 0;
        return ERROR_FRAME_DECODING_ALREADY_STARTED;
    }
    let h_size = LZ4F_headerSize(srcBuffer as *const c_void, *srcSizePtr);
    if LZ4F_isError(h_size) != 0 {
        *srcSizePtr = 0;
        return h_size;
    }
    if *srcSizePtr < h_size {
        *srcSizePtr = 0;
        return ERROR_BAD_HEADER;
    }
    let src = slice::from_raw_parts(srcBuffer, h_size);
    let result = decode_frame_header(inner, src, false);
    *frameInfoPtr = frame_info_from_decompression_ctx(inner);
    match result {
        Ok(consumed) => {
            *srcSizePtr = consumed;
            LZ4F_BH_SIZE
        }
        Err(code) => {
            *srcSizePtr = 0;
            code
        }
    }
}

/// `LZ4F_headerSize()` : v1.9.0+
/// Provide the header size of a frame starting at `src`. `srcSize` must be
/// `>= LZ4F_MIN_SIZE_TO_KNOW_HEADER_LENGTH`, which is enough to decode the header length.
///
/// - return : size of frame header, or an error code, which can be tested using
///   `LZ4F_isError()`.
///
/// note : Frame header size is variable, but is guaranteed to be `>= LZ4F_HEADER_SIZE_MIN`
/// bytes, and `<= LZ4F_HEADER_SIZE_MAX` bytes.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_headerSize(src: *const c_void, srcSize: size_t) -> size_t {
    if src.is_null() {
        return ERROR_SRC_PTR_WRONG;
    }
    if srcSize < 5 {
        return ERROR_BAD_HEADER;
    }
    let src = slice::from_raw_parts(src as *const u8, srcSize);
    if is_skippable_magic_prefix(src) {
        return 8;
    }
    if src[..4] != LZ4F_MAGIC {
        return ERROR_FRAME_TYPE_UNKNOWN;
    }
    expected_frame_header_len(src).unwrap_or(ERROR_BAD_HEADER)
}

/// Incrementally decompresses an LZ4 frame into user-provided buffers.
///
/// Call repeatedly until the return value is 0 (frame fully decoded) or an error is reported.
/// On each call, the function consumes up to `*srcSizePtr` bytes from `srcBuffer` and
/// produces up to `*dstSizePtr` bytes into `dstBuffer`. It updates both size pointers with
/// the actual number of bytes consumed/produced. There is no separate flush step.
///
/// Typical loop:
/// - Provide whatever input you have and an available output buffer.
/// - Read how much input was consumed and how much output was produced.
/// - Use the returned value as a hint for how many source bytes are ideal next time.
///
/// Returns:
/// - `> 0` : Hint (in bytes) for how many source bytes are ideal to provide on the next
///   call. The current frame is not yet complete.
/// - `0` : The current frame is fully decoded. If `*srcSizePtr` is less than the provided
///   value, the unconsumed tail is the start of another frame (if any).
/// - error : An error code; test with `LZ4F_isError(ret)`. After an error, `dctx` is not
///   resumable: call `LZ4F_resetDecompressionContext()` before reusing it.
///
/// Notes:
/// - The function may not consume all provided input on each call. Always check `*srcSizePtr`.
///   Present any unconsumed source bytes again on the next call.
/// - `dstBuffer` content is overwritten; it does not need to be stable across calls.
/// - After finishing a frame (return == 0), you may immediately start feeding the next frame
///   into the same `dctx`.
///
/// Warning: If you called `LZ4F_getFrameInfo()` beforehand, you must advance `srcBuffer`
/// and decrease `*srcSizePtr` by the number of bytes it consumed (the frame header).
/// Failing to do so can cause decompression failure or, worse, silent corruption.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_decompress(
    ctx: LZ4FDecompressionContext,
    dstBuffer: *mut u8,
    dstSizePtr: *mut size_t,
    srcBuffer: *const u8,
    srcSizePtr: *mut size_t,
    dOptPtr: *const LZ4FDecompressOptions,
) -> size_t {
    if ctx.0.is_null() || dstSizePtr.is_null() || srcSizePtr.is_null() {
        return ERROR_PARAMETER_NULL;
    }
    let src_size = *srcSizePtr;
    let dst_capacity = *dstSizePtr;
    if dst_capacity > 0 && dstBuffer.is_null() {
        return ERROR_PARAMETER_NULL;
    }
    if src_size > 0 && srcBuffer.is_null() {
        return ERROR_SRC_PTR_WRONG;
    }
    *srcSizePtr = 0;
    *dstSizePtr = 0;
    let inner = &mut *(ctx.0 as *mut DecompressionCtx);
    // Once set, checksums stay disabled for the remainder of the frame.
    if !dOptPtr.is_null() && (*dOptPtr).skipChecksums != 0 {
        inner.skip_checksums = true;
    }
    // `stable_dst` is an upstream storage optimization. This implementation
    // keeps linked-block history in `DecompressionCtx::dictionary`, so both
    // stable and unstable destination modes share the same behavior.
    let src: &[u8] = if src_size == 0 {
        &[]
    } else {
        slice::from_raw_parts(srcBuffer, src_size)
    };
    let dst: &mut [u8] = if dst_capacity == 0 {
        &mut []
    } else {
        slice::from_raw_parts_mut(dstBuffer, dst_capacity)
    };
    match frame_decompress(inner, dst, src) {
        Ok((consumed, written, hint)) => {
            *srcSizePtr = consumed;
            *dstSizePtr = written;
            hint
        }
        Err(code) => code,
    }
}

/// Convert the C API's recommended read size into a limit for a single-frame
/// Read adapter. An upstream hint can include bytes from the next frame.
/// The context must be live and the hint must be from its last successful call.
pub(crate) unsafe fn frame_read_limit(ctx: LZ4FDecompressionContext, hint: usize) -> (usize, bool) {
    let inner = &*ctx.0.cast::<DecompressionCtx>();
    match inner.stage {
        // Until magic is known this might be an eight-byte skippable frame.
        DStage::StoreFrameHeader => (inner.tmp_in_target - inner.tmp_in_size, false),
        // The upstream hint counts a block checksum twice when buffering.
        DStage::StoreCBlock => (
            inner.tmp_in_target - inner.tmp_in_size + LZ4F_BH_SIZE,
            false,
        ),
        DStage::FlushOut => (hint, true),
        _ => (hint, false),
    }
}

/// `LZ4F_decompress_usingDict()` : stable since v1.10
/// Same as `LZ4F_decompress()`, using a predefined dictionary. Dictionary is used "in place",
/// without any preprocessing. It must remain accessible throughout the entire frame decoding.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_decompress_usingDict(
    ctx: LZ4FDecompressionContext,
    dstBuffer: *mut c_void,
    dstSizePtr: *mut size_t,
    srcBuffer: *const c_void,
    srcSizePtr: *mut size_t,
    dict: *const c_void,
    dictSize: size_t,
    decompressOptionsPtr: *const LZ4FDecompressOptions,
) -> size_t {
    if ctx.0.is_null() {
        return ERROR_PARAMETER_NULL;
    }
    if dictSize > 0 && dict.is_null() {
        return ERROR_SRC_PTR_WRONG;
    }
    let inner = &mut *(ctx.0 as *mut DecompressionCtx);
    if inner.stage <= DStage::Init {
        inner.dictionary.clear();
        if dictSize > 0 {
            let dict = slice::from_raw_parts(dict as *const u8, dictSize);
            inner.dictionary.extend_from_slice(decode_history(dict));
        }
    }
    LZ4F_decompress(
        ctx,
        dstBuffer as *mut u8,
        dstSizePtr,
        srcBuffer as *const u8,
        srcSizePtr,
        decompressOptionsPtr,
    )
}

/// `LZ4F_resetDecompressionContext()` : added in v1.8.0
/// In case of an error, the context is left in "undefined" state. In which case, it's
/// necessary to reset it, before re-using it. This method can also be used to abruptly stop
/// any unfinished decompression, and start a new one using same context resources. Always
/// successful.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4F_resetDecompressionContext(ctx: LZ4FDecompressionContext) {
    if !ctx.0.is_null() {
        reset_decompression_ctx(&mut *(ctx.0 as *mut DecompressionCtx));
    }
}

/// Allocate and initialize an `LZ4_stream_t` streaming compression state.
///
/// A newly created state is automatically initialized. The same state can be
/// re-used multiple times consecutively, starting each new stream of blocks
/// with `LZ4_resetStream_fast()`. Release with `LZ4_freeStream()`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_createStream() -> *mut LZ4StreamEncode {
    Box::into_raw(Box::<FastStream>::default()) as *mut LZ4StreamEncode
}

/// Release a streaming compression state previously allocated with
/// `LZ4_createStream()`.
///
/// Returns 0; passing NULL is safe and treated as a no-op.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_freeStream(stream: *mut LZ4StreamEncode) -> c_int {
    if !stream.is_null() {
        drop(Box::from_raw(stream as *mut FastStream));
    }
    0
}

/// Deprecated wrapper for streaming compression; use
/// `LZ4_compress_fast_continue()` instead.
///
/// Compresses `src` into `dst` using data from previously compressed blocks
/// as dictionary, with default acceleration. Returns the size of the
/// compressed block, or 0 on error (typically, output does not fit into
/// `dst`).
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress_continue(
    stream: *mut LZ4StreamEncode,
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
    dstCapacity: c_int,
) -> c_int {
    LZ4_compress_fast_continue(stream, src, dst, srcSize, dstCapacity, 1)
}

/// Compress `src` content using data from previously compressed blocks, for
/// better compression ratio.
///
/// `dst` buffer must be already allocated. If `dstCapacity >=
/// LZ4_compressBound(srcSize)`, compression is guaranteed to succeed, and
/// runs faster.
///
/// Returns the size of the compressed block, or 0 if there is an error
/// (typically, cannot fit into `dst`).
///
/// Note 1: Each invocation generates a new block; each block has precise
/// boundaries and must be decompressed separately.
///
/// Note 2: The previous 64KB of source data is assumed to remain present,
/// unmodified, at the same address in memory.
///
/// Note 3: When input is structured as a double-buffer, each buffer can have
/// any size, including < 64 KB. Make sure buffers are separated by at least
/// one byte.
///
/// Note 4: If input buffer is a ring-buffer, it can have any size, including
/// < 64 KB.
///
/// Note 5: After an error, the stream status is undefined (invalid); it can
/// only be reset or freed.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress_fast_continue(
    stream: *mut LZ4StreamEncode,
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
    dstCapacity: c_int,
    acceleration: c_int,
) -> c_int {
    let Some(src_slice) = block_input(src, srcSize) else {
        return 0;
    };
    if stream.is_null() || dstCapacity <= 0 || dst.is_null() {
        return 0;
    }
    let state = &mut *stream.cast::<FastStream>();
    let ctx = &mut state.active;
    if srcSize == 0 {
        // `LZ4_compress_generic()` returns before touching the stream, so a
        // block in prefix mode keeps its history. Otherwise the (empty) source
        // becomes the dictionary. `src_slice` does not carry the address.
        if ctx.dict_ptr.wrapping_add(ctx.dict_size as usize) != src as usize {
            ctx.dict_ptr = src as usize;
            ctx.dict_size = 0;
        }
        *dst = 0;
        return 1;
    }
    // Upstream selects prefix mode before looking for an attachment.
    let prefix = ctx.dict_size != 0
        && ctx.dict_ptr.wrapping_add(ctx.dict_size as usize) == src as usize;
    if !prefix {
        if let Some(dict) = state.attached.take() {
            *ctx = dict;
            ctx.attached_dictionary = true;
        }
    }
    let dst_slice = slice::from_raw_parts_mut(dst as *mut u8, dstCapacity as usize);
    let acceleration = normalize_acceleration(acceleration);
    compress_fast_continue_block(ctx, src_slice, dst_slice, acceleration).map_or(0, |n| n as c_int)
}

/// Deprecated wrapper for streaming compression with output size limit; use
/// `LZ4_compress_fast_continue()` instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress_limitedOutput_continue(
    stream: *mut LZ4StreamEncode,
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
    maxOutputSize: c_int,
) -> c_int {
    LZ4_compress_continue(stream, src, dst, srcSize, maxOutputSize)
}

/// Prepare an `LZ4_stream_t` for a new chain of dependent blocks
/// (e.g., `LZ4_compress_fast_continue()`).
///
/// An `LZ4_stream_t` must be initialized once before use. This is
/// automatically done when created by `LZ4_createStream()`. However, when
/// the structure is simply declared on stack, `LZ4_initStream()` must be
/// used first.
///
/// After init, start any new stream with `LZ4_resetStream_fast()`. The same
/// `LZ4_stream_t` can be re-used multiple times to compress multiple
/// streams, provided each new stream starts with `LZ4_resetStream_fast()`.
///
/// `LZ4_resetStream_fast()` is much faster than `LZ4_initStream()`, but is
/// not compatible with memory regions containing garbage data.
///
/// Note: it's only useful to call `LZ4_resetStream_fast()` in the context
/// of streaming compression. The `*extState*` functions perform their own
/// resets.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_resetStream_fast(stream: *mut LZ4StreamEncode) {
    if !stream.is_null() {
        let state = &mut *stream.cast::<FastStream>();
        state.attached = None;
        state.active.prepare_table(0);
    }
}

/// Initialize an `LZ4_stream_t` structure.
///
/// An `LZ4_stream_t` structure must be initialized at least once; this is
/// done with `LZ4_initStream()` or `LZ4_resetStream()`. Consider switching
/// to `LZ4_initStream()`; `LZ4_resetStream()` will trigger deprecation
/// warnings in a future version.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_resetStream(stream: *mut LZ4StreamEncode) {
    if !stream.is_null() {
        ptr::write(stream.cast::<FastStream>(), FastStream::default());
    }
}

/// Properly initialize a newly declared `LZ4_stream_t`.
///
/// An `LZ4_stream_t` structure must be initialized at least once. This is
/// automatically done when invoking `LZ4_createStream()`, but it's not done
/// when the structure is simply declared on stack.
///
/// `LZ4_initStream()` can also initialize any arbitrary buffer of sufficient
/// size, and will return a pointer of proper type upon initialization.
///
/// Initialization fails (returns NULL) if size and alignment conditions are
/// not respected. An `LZ4_stream_t` structure guarantees correct alignment
/// and size.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_initStream(
    stateBuffer: *mut c_void,
    size: size_t,
) -> *mut LZ4StreamEncode {
    if stateBuffer.is_null() {
        return ptr::null_mut();
    }
    if size < LZ4_sizeofStreamState() as usize {
        return ptr::null_mut();
    }
    if !(stateBuffer as usize).is_multiple_of(std::mem::align_of::<FastStream>()) {
        return ptr::null_mut();
    }
    ptr::write(stateBuffer as *mut FastStream, FastStream::default());
    stateBuffer as *mut LZ4StreamEncode
}

/// Deprecated obsolete streaming constructor; use `LZ4_createStream()`
/// instead.
///
/// Preserved for ABI compatibility. The `inputBuffer` argument is ignored;
/// history is no longer tracked through this entry point.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_create(_inputBuffer: *mut c_char) -> *mut c_void {
    LZ4_createStream() as *mut c_void
}

/// Deprecated: use `LZ4_createStream()` instead.
///
/// Returns the size in bytes of an `LZ4_stream_t` state buffer.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub extern "C" fn LZ4_sizeofStreamState() -> c_int {
    LZ4_sizeofState()
}

/// Deprecated: use `LZ4_resetStream()` instead.
///
/// Resets a user-provided state buffer; the `inputBuffer` argument is
/// ignored. Returns 0 on success, non-zero if `state` is NULL.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_resetStreamState(
    state: *mut c_void,
    _inputBuffer: *mut c_char,
) -> c_int {
    c_int::from(LZ4_initStream(state, LZ4_sizeofStreamState() as usize).is_null())
}

/// Deprecated: use `LZ4_saveDict()` instead.
///
/// Obsolete streaming helper preserved for ABI compatibility; returns a
/// pointer to the dictionary tail when present, NULL otherwise.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_slideInputBuffer(state: *mut c_void) -> *mut c_char {
    if state.is_null() {
        return ptr::null_mut();
    }
    let ctx = &mut (*state.cast::<FastStream>()).active;
    if ctx.dict_size == 0 {
        ptr::null_mut()
    } else {
        ctx.history.as_mut_ptr() as *mut c_char
    }
}

/// Attach a snapshot of a dictionary prepared by `LZ4_loadDict()` or
/// `LZ4_loadDictSlow()` for the next compression call. Passing NULL cancels
/// the pending attachment without resetting the working stream.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_attach_dictionary(
    workingStream: *mut LZ4StreamEncode,
    dictionaryStream: *const LZ4StreamEncode,
) {
    if workingStream.is_null() {
        return;
    }
    if ptr::eq(workingStream, dictionaryStream) {
        return;
    }
    let working = &mut *workingStream.cast::<FastStream>();
    if !dictionaryStream.is_null() && working.active.current_offset == 0 {
        // Upstream needs a non-zero offset, to tell a table miss. It also
        // changes which candidates an empty table offers.
        working.active.current_offset = LZ4_HISTORY_MAX as u32;
        working.active.table_type = TableType::ByU32;
    }
    working.attached = dictionaryStream
        .cast::<FastStream>()
        .as_ref()
        .filter(|dict| dict.active.dict_size != 0)
        .map(|dict| dict.active.clone());
}

/// Reference a static dictionary into an `LZ4_stream_t`.
///
/// The dictionary must remain available during compression.
/// `LZ4_loadDict()` triggers a reset, so any previous data will be
/// forgotten. The same dictionary must be loaded on the decompression side
/// for successful decoding. Dictionaries are useful for better compression
/// of small data (KB range). Loading a size of 0 is allowed and is the
/// same as a reset.
///
/// Returns the loaded dictionary size, in bytes (only the last 64 KB are
/// loaded).
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_loadDict(
    stream: *mut LZ4StreamEncode,
    dictionary: *const c_char,
    dictSize: c_int,
) -> c_int {
    load_fast_dict(stream, dictionary, dictSize, false)
}

unsafe fn load_fast_dict(
    stream: *mut LZ4StreamEncode,
    dictionary: *const c_char,
    size: c_int,
    slow: bool,
) -> c_int {
    if stream.is_null() || (size > 0 && dictionary.is_null()) {
        return 0;
    }
    let state = &mut *stream.cast::<FastStream>();
    state.attached = None;
    let ctx = &mut state.active;
    // A negative size resets the stream, like an empty dictionary.
    let dict = if size <= 0 {
        &[][..]
    } else {
        slice::from_raw_parts(dictionary.cast(), size as usize)
    };
    ctx.load_dict(dict, slow);
    ctx.dict_size as c_int
}

/// Same as `LZ4_loadDict()`, but uses a bit more CPU to reference the
/// dictionary content more thoroughly.
///
/// This is expected to slightly improve compression ratio. The extra-CPU
/// cost is likely worth it if the dictionary is re-used across multiple
/// sessions.
///
/// Returns the loaded dictionary size, in bytes (only the last 64 KB are
/// loaded).
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_loadDictSlow(
    stream: *mut LZ4StreamEncode,
    dictionary: *const c_char,
    dictSize: c_int,
) -> c_int {
    load_fast_dict(stream, dictionary, dictSize, true)
}

/// Save the last 64 KB of stream history into a safe buffer.
///
/// If the last 64 KB of data cannot be guaranteed to remain available at
/// its current memory location, save it into a safer place (`safeBuffer`).
/// This is schematically equivalent to a `memcpy()` followed by
/// `LZ4_loadDict()`, but is much faster because `LZ4_saveDict()` doesn't
/// need to rebuild tables.
///
/// Returns the saved dictionary size in bytes (necessarily <=
/// `maxDictSize`), or 0 on error.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_saveDict(
    stream: *mut LZ4StreamEncode,
    safeBuffer: *mut c_char,
    maxDictSize: c_int,
) -> c_int {
    if stream.is_null() || (maxDictSize > 0 && safeBuffer.is_null()) {
        return 0;
    }
    let ctx = &mut (*stream.cast::<FastStream>()).active;
    let len = ctx.dict_size as usize;
    // A negative size saves nothing and drops the history.
    let keep = len.min(maxDictSize.max(0) as usize);
    ctx.history.copy_within(len - keep..len, 0);
    if keep != 0 {
        ptr::copy(ctx.history.as_ptr(), safeBuffer.cast(), keep);
    }
    ctx.dict_size = keep as u32;
    ctx.dict_ptr = safeBuffer as usize;
    ctx.attached_dictionary = false;
    keep as c_int
}

/// Allocate memory for an LZ4 HC streaming state and initialize it.
///
/// Newly created states are automatically initialized. The same state can
/// be used multiple times consecutively, starting with
/// `LZ4_resetStreamHC_fast()` to start a new stream of blocks. Release with
/// `LZ4_freeStreamHC()`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_createStreamHC() -> *mut LZ4StreamHC {
    Box::into_raw(Box::<HcStreamCtx>::default()) as *mut LZ4StreamHC
}

/// Release an LZ4 HC streaming state previously allocated with
/// `LZ4_createStreamHC()`.
///
/// Returns 0; passing NULL is safe and treated as a no-op.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_freeStreamHC(stream: *mut LZ4StreamHC) -> c_int {
    if !stream.is_null() {
        drop(Box::from_raw(stream as *mut HcStreamCtx));
    }
    0
}

impl HcStreamCtx {
    fn compress_next(
        &mut self,
        src: &[u8],
        dst: &mut [u8],
        level: c_int,
        fill: bool,
    ) -> Option<(usize, usize)> {
        let prefix_len = self.prefix_len();
        let mid = normalize_hc_level(level) <= 2;
        // LZ4HC_compress_generic_dictCtx copies the tables only for a large
        // first block with a compatible strategy. Otherwise probe separately.
        if self.attached_dictionary
            && prefix_len == 0
            && src.len() > 4096
            && mid == self.attached_mid
        {
            self.attached_dictionary = false;
            self.ext_len = self.history_len;
            // Keep the original address for overlap checks on later blocks.
            self.dict_start = self.attached_end.wrapping_sub(self.ext_len);
            self.dict_limit += self.ext_len;
        }
        let attached = self.attached_dictionary.then(|| {
            let len = self.history_len.saturating_sub(prefix_len);
            HcTables::dictionary(&self.history[..len], self.attached_mid)
        });
        self.end = self.end.wrapping_add(src.len());
        let result = if mid {
            let history = self.history();
            let full = [history, src].concat();
            let base = history.len();
            let prefix = base.saturating_sub(prefix_len);
            let table = self.mid.get_or_insert_with(|| {
                let mut table = MidTables::new();
                if attached.is_none() {
                    fill_lz4mid_dict_table(&mut table, &full, base);
                }
                table
            });
            table.rebase(base, full.len());
            compress_mid_table(&full, dst, base, prefix, fill, table, attached.as_ref())
        } else {
            self.mid = None;
            compress_block_hc_with_dict_generic(
                HcPrefix {
                    len: prefix_len,
                    attached: attached.as_ref(),
                },
                src,
                dst,
                self.history(),
                level,
                self.favor_dec_speed,
                fill,
            )
        };
        self.append_history(src);
        if result.is_none() {
            self.dirty = true;
        }
        result
    }

    /// `end - prefixStart`.
    fn prefix_len(&self) -> usize {
        self.end.wrapping_sub(self.prefix_start)
    }

    /// Bytes of the stream's own window (`extDict ++ prefix`), excluding any
    /// attached dictionary.
    fn own_len(&self) -> usize {
        self.ext_len.saturating_add(self.prefix_len())
    }

    fn history(&self) -> &[u8] {
        &self.history[..self.history_len]
    }

    /// Keep only the trailing `keep` bytes of `history`.
    fn keep_history_tail(&mut self, keep: usize) {
        if keep < self.history_len {
            self.history
                .copy_within(self.history_len - keep..self.history_len, 0);
            self.history_len = keep;
        }
    }

    /// Append `src` to the history window, keeping the trailing 64 KiB.
    fn append_history(&mut self, src: &[u8]) {
        let n = src.len();
        if n >= LZ4_HISTORY_MAX {
            self.history.copy_from_slice(&src[n - LZ4_HISTORY_MAX..]);
            self.history_len = LZ4_HISTORY_MAX;
            return;
        }
        let keep = cmp::min(self.history_len, LZ4_HISTORY_MAX - n);
        self.keep_history_tail(keep);
        self.history[keep..keep + n].copy_from_slice(src);
        self.history_len = keep + n;
    }

    /// Forget the attached dictionary (upstream `dictCtx = NULL`).
    fn drop_attached(&mut self) {
        if self.attached_dictionary {
            let keep = cmp::min(self.history_len, self.own_len());
            self.keep_history_tail(keep);
            self.attached_dictionary = false;
        }
    }

    /// `LZ4_initStreamHC()` + `LZ4_setCompressionLevel()`.
    fn init_stream(&mut self, compression_level: c_int) {
        *self = HcStreamCtx::default();
        self.compression_level = normalize_hc_level(compression_level);
    }

    /// `LZ4HC_init_internal()` (lz4hc.c:242): restart the window at `start`.
    /// The attached dictionary (if any) is unaffected, like upstream's
    /// `dictCtx`.
    fn init_internal(&mut self, start: usize) {
        let own = cmp::min(self.history_len, self.own_len());
        if self.attached_dictionary {
            // Keep only the leading (dictionary) part of the history.
            self.history_len -= own;
        } else {
            self.history_len = 0;
        }
        let mut new_starting_offset = self.prefix_len().wrapping_add(self.dict_limit);
        if new_starting_offset > (1 << 30) {
            new_starting_offset = 0;
        }
        new_starting_offset += 64 * 1024;
        self.prefix_start = start;
        self.end = start;
        self.dict_start = start;
        self.dict_limit = new_starting_offset;
        self.ext_len = 0;
    }

    /// `LZ4_resetStreamHC_fast()` (lz4hc.c:1644).
    fn reset_fast(&mut self, compression_level: c_int) {
        if self.dirty {
            self.init_stream(LZ4HC_CLEVEL_DEFAULT);
        } else {
            self.dict_limit = self.dict_limit.wrapping_add(self.prefix_len());
            self.prefix_start = 0;
            self.end = 0;
            self.ext_len = 0;
            self.history_len = 0;
            self.mid = None;
            self.attached_dictionary = false;
        }
        self.compression_level = normalize_hc_level(compression_level);
    }

    /// `LZ4HC_setExternalDict()` (lz4hc.c:1709): the current prefix becomes
    /// the only external dictionary segment; any previous extDict (and the
    /// attached dictionary) is lost.
    fn set_external_dict(&mut self, new_block: usize) {
        let prefix_len = self.prefix_len();
        let keep = cmp::min(self.history_len, prefix_len);
        self.keep_history_tail(keep);
        self.attached_dictionary = false;
        self.dict_start = self.prefix_start;
        self.ext_len = prefix_len;
        self.dict_limit = self.dict_limit.wrapping_add(prefix_len);
        self.prefix_start = new_block;
        self.end = new_block;
    }

    /// Load `len` trailing bytes of the current history as a fresh dictionary
    /// located at address `addr` (the `LZ4_loadDictHC()` call made by the
    /// overflow check of `LZ4_compressHC_continue_generic()`).
    fn load_dict_from_history_tail(&mut self, addr: usize, len: usize) {
        let keep = cmp::min(len, self.history_len);
        self.keep_history_tail(keep);
        self.mid = None;
        // LZ4_initStreamHC() (keeping the level) + LZ4HC_init_internal(addr).
        self.favor_dec_speed = false;
        self.dirty = false;
        self.attached_dictionary = false;
        self.prefix_start = addr;
        self.dict_start = addr;
        self.ext_len = 0;
        self.dict_limit = 64 * 1024;
        self.end = addr.wrapping_add(len);
    }

    /// The contiguity / overlap bookkeeping of
    /// `LZ4_compressHC_continue_generic()` (lz4hc.c:1730), up to the call into
    /// `LZ4HC_compress_generic()`.
    fn prepare_continue(&mut self, src: usize, src_size: usize) {
        // auto-init if forgotten
        if self.prefix_start == 0 {
            self.init_internal(src);
        }

        // Check overflow
        if self.prefix_len().wrapping_add(self.dict_limit) > (2 << 30) {
            let dict_size = cmp::min(self.prefix_len(), 64 * 1024);
            self.load_dict_from_history_tail(self.end.wrapping_sub(dict_size), dict_size);
        }

        // Check if blocks follow each other
        if src != self.end {
            self.set_external_dict(src);
        }

        // Check overlapping input/dictionary space
        let mut source_end = src.wrapping_add(src_size);
        let dict_begin = self.dict_start;
        let dict_end = self.dict_start.wrapping_add(self.ext_len);
        if source_end > dict_begin && src < dict_end {
            if source_end > dict_end {
                source_end = dict_end;
            }
            let cut = source_end - self.dict_start;
            self.ext_len -= cut;
            self.dict_start += cut;
            // invalidate dictionary if it's too small
            if self.ext_len < 4 {
                self.ext_len = 0;
                self.dict_start = self.prefix_start;
            }
            self.attached_dictionary = false;
            let keep = cmp::min(self.history_len, self.own_len());
            self.keep_history_tail(keep);
        }
    }
}

/// Quickly prepare an `LZ4_streamHC_t` for a new compression.
///
/// When an `LZ4_streamHC_t` is known to be in an internally coherent state,
/// it can often be prepared for a new compression with almost no work,
/// only sometimes falling back to the full reset performed by
/// `LZ4_resetStreamHC()`.
///
/// `LZ4_streamHC_t`s are guaranteed to be in a valid state when returned
/// from `LZ4_createStreamHC()`, reset by `LZ4_resetStreamHC()`, after a
/// `memset` to zero, or after a successful compression call.
///
/// A stream that was last used in a compression call that returned an
/// error may be passed to this function; however, it will be fully reset,
/// which will clear any existing history and settings.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_resetStreamHC_fast(stream: *mut LZ4StreamHC, compressionLevel: c_int) {
    if !stream.is_null() {
        (*(stream as *mut HcStreamCtx)).reset_fast(compressionLevel);
    }
}

/// Reset an `LZ4_streamHC_t` to a clean state with the given compression
/// level.
///
/// Replaced by `LZ4_initStreamHC()`. The intention is to emphasize the
/// difference with `LZ4_resetStreamHC_fast()`, which is now the
/// recommended function to start a new stream of blocks but cannot be used
/// to initialize a memory segment containing arbitrary garbage data. It is
/// recommended to switch to `LZ4_initStreamHC()`; `LZ4_resetStreamHC()`
/// will generate deprecation warnings in a future version.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_resetStreamHC(stream: *mut LZ4StreamHC, compressionLevel: c_int) {
    if LZ4_initStreamHC(stream as *mut c_void, LZ4_sizeofStreamStateHC() as size_t).is_null() {
        return;
    }
    LZ4_setCompressionLevel(stream, compressionLevel);
}

/// Initialize an `LZ4_streamHC_t` placed in a user-provided buffer.
///
/// Required before first use of a statically allocated `LZ4_streamHC_t`.
/// Returns NULL if size or alignment requirements are not met. Before
/// v1.9.0, use `LZ4_resetStreamHC()` instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_initStreamHC(buffer: *mut c_void, size: size_t) -> *mut LZ4StreamHC {
    if buffer.is_null() {
        return ptr::null_mut();
    }
    if size < LZ4_sizeofStreamStateHC() as usize {
        return ptr::null_mut();
    }
    if !(buffer as usize).is_multiple_of(std::mem::align_of::<HcStreamCtx>()) {
        return ptr::null_mut();
    }
    // `HcStreamCtx` owns no heap memory, so overwriting a previously
    // initialized state does not leak.
    ptr::write(buffer as *mut HcStreamCtx, HcStreamCtx::default());
    buffer as *mut LZ4StreamHC
}

/// Change compression level between successive invocations of
/// `LZ4_compress_HC_continue*()` for dynamic adaptation.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_setCompressionLevel(
    stream: *mut LZ4StreamHC,
    compressionLevel: c_int,
) {
    if !stream.is_null() {
        (*(stream as *mut HcStreamCtx)).compression_level = normalize_hc_level(compressionLevel);
    }
}

/// Make the optimal parser favor decompression speed over compression
/// ratio.
///
/// Only applicable to compression levels >= `LZ4HC_CLEVEL_OPT_MIN`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_favorDecompressionSpeed(stream: *mut LZ4StreamHC, favor: c_int) {
    if !stream.is_null() {
        (*(stream as *mut HcStreamCtx)).favor_dec_speed = favor != 0;
    }
}

/// Attach a static HC dictionary stream to a working stream for efficient
/// re-use across many compressions.
///
/// Rather than re-loading the dictionary buffer into a working context
/// before each compression, this function introduces a no-copy setup
/// mechanism in which the working stream references the dictionary stream
/// in-place. Only streams which have been prepared by `LZ4_loadDictHC()`
/// should be expected to work as the dictionary stream.
///
/// Alternatively, `dictionary_stream` may be NULL, in which case any
/// existing dictionary stream is unset.
///
/// A dictionary should only be attached to a stream without any history
/// (i.e., a stream that has just been reset). The dictionary will remain
/// attached to the working stream only for the current stream session;
/// calls to `LZ4_resetStreamHC(_fast)` will remove the dictionary context
/// association. The dictionary stream (and source buffer) must remain
/// in-place / accessible / unchanged through the lifetime of the stream
/// session.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_attach_HC_dictionary(
    working_stream: *mut LZ4StreamHC,
    dictionary_stream: *const LZ4StreamHC,
) {
    if working_stream.is_null() {
        return;
    }
    let working = &mut *(working_stream as *mut HcStreamCtx);
    working.drop_attached();
    if dictionary_stream.is_null() || ptr::eq(dictionary_stream, working_stream) {
        return;
    }
    let dictionary = &*(dictionary_stream as *const HcStreamCtx);
    if dictionary.history_len == 0 {
        return;
    }
    // history := dictionary ++ (working's own window), trailing 64 KiB.
    let own = cmp::min(working.history_len, working.own_len());
    let mut combined = Vec::with_capacity(dictionary.history_len + own);
    combined.extend_from_slice(dictionary.history());
    combined.extend_from_slice(&working.history[working.history_len - own..working.history_len]);
    working.history_len = 0;
    working.append_history(&combined);
    working.attached_dictionary = true;
    working.attached_end = dictionary.end;
    working.attached_mid = dictionary.compression_level <= 2;
}

/// Load an initial "fictional block" as a dictionary into an HC stream.
///
/// Note: In order for `LZ4_loadDictHC()` to create the correct data
/// structures, it is essential to set the compression level _before_
/// loading the dictionary. Only the last 64 KB of the dictionary are kept.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_loadDictHC(
    stream: *mut LZ4StreamHC,
    dictionary: *const c_char,
    dictSize: c_int,
) -> c_int {
    if stream.is_null() || dictSize < 0 || (dictSize > 0 && dictionary.is_null()) {
        return 0;
    }
    let ctx = &mut *(stream as *mut HcStreamCtx);
    let mut dict_addr = dictionary as usize;
    let mut dict_size = dictSize as usize;
    if dict_size > LZ4_HISTORY_MAX {
        dict_addr += dict_size - LZ4_HISTORY_MAX;
        dict_size = LZ4_HISTORY_MAX;
    }
    // need a full initialization (lz4hc.c:1687)
    let level = ctx.compression_level;
    ctx.init_stream(level);
    ctx.init_internal(dict_addr);
    ctx.end = dict_addr.wrapping_add(dict_size);
    if dict_size > 0 {
        let dict = slice::from_raw_parts(dict_addr as *const u8, dict_size);
        ctx.append_history(dict);
    }
    dict_size as c_int
}

/// Save HC stream history content (up to 64 KB) into a user-provided
/// buffer.
///
/// Returns the size of the dictionary effectively saved (<= MIN(maxDictSize,
/// 64 KB)). This function is always successful and expects its arguments to
/// be valid. Note that `(NULL, 0)` is valid but `(NULL, !0)` is not, and
/// will result in a segfault (or assertion failure).
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_saveDictHC(
    stream: *mut LZ4StreamHC,
    safeBuffer: *mut c_char,
    maxDictSize: c_int,
) -> c_int {
    if stream.is_null() {
        return 0;
    }
    let ctx = &mut *(stream as *mut HcStreamCtx);
    // Mirror lz4hc.c:1791: only the current prefix can be saved.
    let prefix_size = ctx.prefix_len();
    let mut dict_size = maxDictSize;
    if dict_size > LZ4_HISTORY_MAX as c_int {
        dict_size = LZ4_HISTORY_MAX as c_int;
    }
    if dict_size < 4 {
        dict_size = 0;
    }
    let mut dict_size = dict_size as usize;
    if dict_size > prefix_size {
        dict_size = prefix_size;
    }
    if dict_size > 0 && safeBuffer.is_null() {
        return 0;
    }
    if dict_size > ctx.history_len {
        // Cannot happen for a coherent state (the history always holds the
        // trailing bytes of the prefix); never read beyond what we have.
        dict_size = ctx.history_len;
    }
    if dict_size > 0 {
        ptr::copy(
            ctx.history[ctx.history_len - dict_size..ctx.history_len].as_ptr(),
            safeBuffer as *mut u8,
            dict_size,
        );
    }
    let end_index = prefix_size.wrapping_add(ctx.dict_limit);
    ctx.keep_history_tail(dict_size);
    ctx.attached_dictionary = false;
    let safe = safeBuffer as usize;
    ctx.end = if safe == 0 { 0 } else { safe + dict_size };
    ctx.prefix_start = safe;
    ctx.dict_limit = end_index.wrapping_sub(dict_size);
    ctx.ext_len = 0;
    ctx.dict_start = ctx.prefix_start;
    dict_size as c_int
}

/// Compress a block of data using LZ4-HC streaming, using previous blocks
/// as the dictionary.
///
/// Compresses successive blocks of any size; previous blocks (up to 64 KB)
/// are used as a dictionary to improve compression ratio. Previous input
/// blocks (and the initial dictionary, if any) must remain accessible and
/// unmodified during compression.
///
/// `dst` should be sized to handle worst-case scenarios (see
/// `LZ4_compressBound()`, which ensures compression success). On failure
/// the state must be reset; the API does not guarantee recovery.
/// To ensure success when `dst` cannot be sized to `LZ4_compressBound()`,
/// consider using `LZ4_compress_HC_continue_destSize()`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress_HC_continue(
    stream: *mut LZ4StreamHC,
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
    maxDstSize: c_int,
) -> c_int {
    let Some(src_slice) = block_input(src, srcSize) else {
        return 0;
    };
    if stream.is_null() {
        return 0;
    }
    let ctx = &mut *(stream as *mut HcStreamCtx);
    if maxDstSize <= 0 || dst.is_null() {
        return 0;
    }
    ctx.prepare_continue(src as usize, srcSize as usize);
    let dst_slice = slice::from_raw_parts_mut(dst as *mut u8, maxDstSize as usize);
    let level = ctx.compression_level;
    compress_hc_stream_block(ctx, src_slice, dst_slice, level)
}

/// Internal helper mirroring `LZ4HC_compress_generic()` on a streaming
/// context (lz4hc.c:1490-1465): handles the attached dictionary window,
/// advances `end` by the whole input, compresses against the current
/// history and appends the input to it. Shared by
/// `LZ4_compress_HC_continue()`, the one-shot `extStateHC` functions and the
/// deprecated `LZ4_compressHC2_*` entry points (which, like upstream, skip
/// the contiguity bookkeeping of `prepare_continue()`).
fn compress_hc_stream_block(
    ctx: &mut HcStreamCtx,
    src: &[u8],
    dst: &mut [u8],
    compression_level: c_int,
) -> c_int {
    if src.len() > LZ4_MAX_INPUT_SIZE as usize || dst.is_empty() {
        return 0;
    }
    if src.is_empty() {
        dst[0] = 0;
        return 1;
    }
    if ctx.attached_dictionary && ctx.own_len() >= 64 * 1024 {
        ctx.drop_attached();
    }
    ctx.compress_next(src, dst, compression_level, false)
        .map_or(0, |(n, _)| n as c_int)
}

/// Similar to `LZ4_compress_HC_continue()`, but reads as much data as
/// possible from `src` to fit into the `targetDstSize` budget.
///
/// Returns the number of bytes written into `dst` (necessarily <=
/// `targetDstSize`), or 0 if compression fails. On success `*srcSizePtr` is
/// updated to indicate how many bytes were read from `src`. Note that this
/// function may not consume the entire input.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compress_HC_continue_destSize(
    stream: *mut LZ4StreamHC,
    src: *const c_char,
    dst: *mut c_char,
    srcSizePtr: *mut c_int,
    targetDstSize: c_int,
) -> c_int {
    if stream.is_null() {
        return 0;
    }
    let ctx = &mut *(stream as *mut HcStreamCtx);
    if dst.is_null()
        || srcSizePtr.is_null()
        || (*srcSizePtr != 0 && src.is_null())
        || *srcSizePtr < 0
        || targetDstSize <= 0
    {
        return 0;
    }
    let src_len = *srcSizePtr as usize;
    ctx.prepare_continue(src as usize, src_len);
    if src_len > LZ4_MAX_INPUT_SIZE as usize {
        return 0;
    }
    let dst_slice = slice::from_raw_parts_mut(dst as *mut u8, targetDstSize as usize);
    if src_len == 0 {
        dst_slice[0] = 0;
        return 1;
    }
    let src_slice = slice::from_raw_parts(src as *const u8, src_len);
    if ctx.attached_dictionary && ctx.own_len() >= 64 * 1024 {
        ctx.drop_attached();
    }
    // Upstream advances `end` by the whole input before compressing
    // (lz4hc.c:1440), even if only part of it is consumed.
    let Some((written, consumed)) =
        ctx.compress_next(src_slice, dst_slice, ctx.compression_level, true)
    else {
        return 0;
    };
    *srcSizePtr = consumed as c_int;
    written as c_int
}

/// Deprecated: use `LZ4_compress_HC_continue()` instead.
///
/// Compresses one block using HC streaming with `dst` capacity implicitly
/// set to `LZ4_compressBound(srcSize)`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compressHC_continue(
    stream: *mut LZ4StreamHC,
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
) -> c_int {
    LZ4_compress_HC_continue(stream, src, dst, srcSize, LZ4_compressBound(srcSize))
}

/// Deprecated: use `LZ4_compress_HC_continue()` instead.
///
/// Compresses one block using HC streaming, with an explicit output size
/// limit.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compressHC_limitedOutput_continue(
    stream: *mut LZ4StreamHC,
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
    maxDstSize: c_int,
) -> c_int {
    LZ4_compress_HC_continue(stream, src, dst, srcSize, maxDstSize)
}

/// Deprecated: use `LZ4_compress_HC_continue()` instead.
///
/// Compresses one block using HC streaming with an explicit compression
/// level; `dst` capacity is implicitly set to `LZ4_compressBound(srcSize)`.
///
/// Like upstream, this calls straight into the HC compressor without the
/// contiguity check of `LZ4_compress_HC_continue()`: `src` is presumed to
/// directly follow the previous block.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compressHC2_continue(
    stream: *mut c_void,
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
    cLevel: c_int,
) -> c_int {
    let Some(src_slice) = block_input(src, srcSize) else {
        return 0;
    };
    if stream.is_null() {
        return 0;
    }
    if dst.is_null() {
        return 0;
    }
    let bound = LZ4_compressBound(srcSize);
    if bound <= 0 {
        return 0;
    }
    let ctx = &mut *(stream as *mut HcStreamCtx);
    let dst_slice = slice::from_raw_parts_mut(dst as *mut u8, bound as usize);
    compress_hc_stream_block(ctx, src_slice, dst_slice, normalize_hc_level(cLevel))
}

/// Deprecated: use `LZ4_compress_HC_continue()` instead.
///
/// Compresses one block using HC streaming with an explicit compression
/// level and an output size limit. See `LZ4_compressHC2_continue()`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_compressHC2_limitedOutput_continue(
    stream: *mut c_void,
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
    maxDstSize: c_int,
    cLevel: c_int,
) -> c_int {
    let Some(src_slice) = block_input(src, srcSize) else {
        return 0;
    };
    if stream.is_null() {
        return 0;
    }
    if maxDstSize <= 0 || dst.is_null() {
        return 0;
    }
    let ctx = &mut *(stream as *mut HcStreamCtx);
    let dst_slice = slice::from_raw_parts_mut(dst as *mut u8, maxDstSize as usize);
    compress_hc_stream_block(ctx, src_slice, dst_slice, normalize_hc_level(cLevel))
}

/// Deprecated: use `LZ4_createStreamHC()` instead.
///
/// Returns the size in bytes of an `LZ4_streamHC_t` state buffer.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub extern "C" fn LZ4_sizeofStreamStateHC() -> c_int {
    LZ4_sizeofStateHC()
}

/// Deprecated: use `LZ4_createStreamHC()` instead.
///
/// Obsolete HC streaming constructor; the window starts at `inputBuffer`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_createHC(inputBuffer: *const c_char) -> *mut c_void {
    let stream = LZ4_createStreamHC();
    (*(stream as *mut HcStreamCtx)).init_internal(inputBuffer as usize);
    stream as *mut c_void
}

/// Deprecated: use `LZ4_freeStreamHC()` instead.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_freeHC(stream: *mut c_void) -> c_int {
    LZ4_freeStreamHC(stream as *mut LZ4StreamHC)
}

/// Deprecated: use `LZ4_saveDictHC()` instead.
///
/// Obsolete HC streaming helper preserved for ABI compatibility. Mirrors
/// lz4hc.c:2248: returns the address of the start of the current window in
/// the caller's buffer (`prefixStart - dictLimit + lowLimit`, i.e. the
/// caller's own memory, never stream-internal storage), then performs
/// `LZ4_resetStreamHC_fast()`. As noted in upstream, this truncates the
/// history of the stream rather than preserving a window-sized chunk.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_slideInputBufferHC(stream: *mut c_void) -> *mut c_char {
    if stream.is_null() {
        return ptr::null_mut();
    }
    let ctx = &mut *(stream as *mut HcStreamCtx);
    let buffer_start = ctx.prefix_start.wrapping_sub(ctx.ext_len);
    let level = ctx.compression_level;
    ctx.reset_fast(level);
    buffer_start as *mut c_char
}

/// Deprecated: use `LZ4_initStreamHC()` instead.
///
/// Initializes a user-provided HC state buffer with its window starting at
/// `inputBuffer`. Returns 0 on success, non-zero on failure.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_resetStreamStateHC(
    state: *mut c_void,
    inputBuffer: *mut c_char,
) -> c_int {
    let hc4 = LZ4_initStreamHC(state, LZ4_sizeofStreamStateHC() as size_t);
    if hc4.is_null() {
        return 1;
    }
    (*(hc4 as *mut HcStreamCtx)).init_internal(inputBuffer as usize);
    0
}

/// Allocate a streaming decompression tracking context.
///
/// A tracking context can be re-used multiple times. Release with
/// `LZ4_freeStreamDecode()`.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_createStreamDecode() -> *mut LZ4StreamDecode {
    Box::into_raw(Box::<DecodeStreamCtx>::default()) as *mut LZ4StreamDecode
}

/// Release a streaming decompression context previously allocated with
/// `LZ4_createStreamDecode()`.
///
/// Returns 0; passing NULL is safe and treated as a no-op.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_freeStreamDecode(stream: *mut LZ4StreamDecode) -> c_int {
    if !stream.is_null() {
        drop(Box::from_raw(stream as *mut DecodeStreamCtx));
    }
    0
}

/// Start decompression of a new stream of blocks on an
/// `LZ4_streamDecode_t` context.
///
/// An `LZ4_streamDecode_t` context can be allocated once and re-used
/// multiple times. A dictionary can optionally be set; use NULL or size 0
/// for a reset. The dictionary is presumed stable: it must remain
/// accessible and unmodified during the next decompression.
///
/// Returns 1 if OK, 0 if error.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_setStreamDecode(
    stream: *mut LZ4StreamDecode,
    dictionary: *const c_char,
    dictSize: c_int,
) -> c_int {
    if stream.is_null() || dictSize < 0 || (dictSize > 0 && dictionary.is_null()) {
        return 0;
    }
    let ctx = &mut *(stream as *mut DecodeStreamCtx);
    ctx.dictionary.clear();
    if dictSize > 0 {
        let dict = slice::from_raw_parts(dictionary as *const u8, dictSize as usize);
        let keep = cmp::min(dict.len(), LZ4_HISTORY_MAX);
        ctx.dictionary.extend_from_slice(&dict[dict.len() - keep..]);
    }
    ctx.prefix_len = ctx.dictionary.len();
    ctx.prefix_end = (dictionary as usize).wrapping_add(dictSize as usize);
    1
}

/// Decompress consecutive blocks in "streaming" mode.
///
/// The difference with the usual independent blocks is that new blocks are
/// allowed to find references into former blocks. A block is an
/// unsplittable entity and must be presented entirely to the
/// decompression function. `LZ4_decompress_safe_continue()` only accepts
/// one block at a time. It is modeled after `LZ4_decompress_safe()` and
/// behaves similarly.
///
/// Returns the number of bytes decompressed into the destination buffer
/// (necessarily <= `dstCapacity`). If the destination buffer is not large
/// enough, decoding stops and a negative value is returned. If the source
/// stream is detected malformed, the function stops decoding and returns
/// a negative result.
///
/// The last 64 KB of previously decoded data _must_ remain available and
/// unmodified at the memory position where they were previously decoded.
/// If less than 64 KB has been decoded so far, all of it must be present.
///
/// If a ring buffer is used on the decompression side, see upstream
/// `LZ4_decoderRingBufferSize()` documentation for the supported ring
/// buffer arrangements. Whenever these conditions cannot be met, save the
/// last 64 KB of decoded data into a safe buffer and pass it to
/// `LZ4_setStreamDecode()` before decompressing the next block.
#[cfg_attr(feature = "c-abi", no_mangle)]
pub unsafe extern "C" fn LZ4_decompress_safe_continue(
    stream: *mut LZ4StreamDecode,
    src: *const c_char,
    dst: *mut c_char,
    srcSize: c_int,
    dstCapacity: c_int,
) -> c_int {
    if stream.is_null()
        || srcSize < 0
        || dstCapacity < 0
        || src.is_null()
        || (dst.is_null() && dstCapacity > 0)
    {
        return -1;
    }
    if dstCapacity == 0 {
        return LZ4_decompress_safe(src, dst, srcSize, 0);
    }
    let ctx = &mut *(stream as *mut DecodeStreamCtx);
    let src = slice::from_raw_parts(src as *const u8, srcSize as usize);
    let dst = slice::from_raw_parts_mut(dst as *mut u8, dstCapacity as usize);
    let history = ctx.history_for(dst.as_ptr() as usize);
    let n = decompress_generic::<false, true>(
        src.as_ptr(),
        dst.as_mut_ptr(),
        src.len(),
        dst.len(),
        0,
        history.as_ptr(),
        history.len(),
    );
    if n > 0 {
        ctx.record(&dst[..n as usize]);
    }
    n
}

/// Clamp the acceleration parameter to upstream's accepted range.
fn normalize_acceleration(acceleration: c_int) -> usize {
    acceleration.clamp(1, 65_537) as usize
}

trait FastHashTable {
    fn get(&self, h: usize) -> usize;
    fn set(&mut self, h: usize, pos: usize);
}

impl FastHashTable for [u32] {
    #[inline]
    fn get(&self, h: usize) -> usize {
        self[h] as usize
    }

    #[inline]
    fn set(&mut self, h: usize, pos: usize) {
        self[h] = pos as u32;
    }
}

impl FastHashTable for [u16] {
    #[inline]
    fn get(&self, h: usize) -> usize {
        self[h] as usize
    }

    #[inline]
    fn set(&mut self, h: usize, pos: usize) {
        self[h] = pos as u16;
    }
}

/// Single-pass fast LZ4 block compressor without a dictionary. Mirrors upstream
/// `LZ4_compress_generic_validated()` (lz4.c:926+) for the
/// `outputDirective == notLimited`, `dictDirective == noDict` configuration:
/// branches are decided at compile time and the function presumes valid input.
/// Returns the number of compressed bytes written, or `None` if encoding could
/// not fit in `dst`.
fn compress_block(src: &[u8], dst: &mut [u8], acceleration: usize) -> Option<usize> {
    if src.len() < LZ4_64K_LIMIT {
        let mut table = vec![0u16; 1 << LZ4_HASH_BITS_U16];
        compress_block_with_table::<true, _>(src, dst, acceleration, &mut table[..])
    } else {
        let mut table = vec![0u32; 1 << LZ4_HASH_BITS];
        compress_block_with_table::<false, _>(src, dst, acceleration, &mut table[..])
    }
}

fn compress_block_ext_state(
    state: *mut c_void,
    src: &[u8],
    dst: &mut [u8],
    acceleration: usize,
) -> Option<usize> {
    if !(state as usize).is_multiple_of(std::mem::align_of::<FastStream>()) {
        return None;
    }
    // A stream created by LZ4_createStream is also a valid external state.
    // The first field is the hash table. Reset it before changing index widths.
    unsafe {
        ptr::write(state.cast::<FastStream>(), FastStream::default());
        // Tell a later LZ4_resetStream_fast() what the table then holds.
        let ctx = &mut (*state.cast::<FastStream>()).active;
        ctx.current_offset = src.len() as u32;
        ctx.table_type = if src.len() < LZ4_64K_LIMIT {
            TableType::ByU16
        } else {
            TableType::ByU32
        };
    }
    if src.len() < LZ4_64K_LIMIT {
        let table = unsafe { slice::from_raw_parts_mut(state as *mut u16, 1 << LZ4_HASH_BITS_U16) };
        compress_block_with_table::<true, _>(src, dst, acceleration, table)
    } else {
        let table = unsafe { slice::from_raw_parts_mut(state as *mut u32, 1 << LZ4_HASH_BITS) };
        compress_block_with_table::<false, _>(src, dst, acceleration, table)
    }
}

/// Fill the table after a match which ends at `ip`, and return the candidate
/// for `ip`: the position after the previous occurrence of `ip - 1` if it
/// matches 8 bytes, else the table entry. The former breaks the chains of
/// short matches which the table alone can produce on periodic data.
#[inline(always)]
fn next_position<const BY_U16: bool, T: FastHashTable + ?Sized>(
    src: &[u8],
    ip: usize,
    table: &mut T,
) -> usize {
    let h_prev = hash_fast_const::<BY_U16>(src, ip - 1);
    let h = hash_fast_const::<BY_U16>(src, ip);
    // An empty slot reads as position 0, so it offers position 1.
    let after_prev = table.get(h_prev) + 1;
    table.set(h_prev, ip - 1);
    let matches = after_prev < ip
        && ip - after_prev <= LZ4_DISTANCE_MAX
        && read_u64(&src[after_prev..]) == read_u64(&src[ip..]);
    let candidate = if matches { after_prev } else { table.get(h) };
    table.set(h, ip);
    candidate
}

fn compress_block_with_table<const BY_U16: bool, T: FastHashTable + ?Sized>(
    src: &[u8],
    dst: &mut [u8],
    acceleration: usize,
    table: &mut T,
) -> Option<usize> {
    if src.is_empty() {
        return emit_last_literals(src, dst, 0, 0);
    }
    if src.len() < MFLIMIT + 1 {
        return emit_last_literals(src, dst, 0, 0);
    }
    let mut ip = 0usize;
    let mut anchor = 0usize;
    let mut op = 0usize;
    let mflimit_plus_one = src.len() - MFLIMIT + 1;
    let match_limit = src.len() - LAST_LITERALS;

    table.set(hash_fast_const::<BY_U16>(src, ip), ip);
    ip += 1;
    let mut forward_h = hash_fast_const::<BY_U16>(src, ip);

    let src_ptr = src.as_ptr();

    loop {
        let mut forward_ip = ip;
        let mut step = 1usize;
        let mut search_match_nb = acceleration << 6;
        let mut ref_pos;

        loop {
            let h = forward_h;
            ip = forward_ip;
            forward_ip += step;
            step = search_match_nb >> 6;
            search_match_nb += 1;

            if forward_ip > mflimit_plus_one {
                return emit_last_literals(src, dst, anchor, op);
            }

            ref_pos = table.get(h);
            forward_h = hash_fast_const::<BY_U16>(src, forward_ip);
            table.set(h, ip);

            // Mirrors upstream's `LZ4_read32(match) == LZ4_read32(ip)` —
            // a single 4-byte unaligned compare instead of a slice memcmp.
            if ip > ref_pos
                && ip - ref_pos <= LZ4_DISTANCE_MAX
                && unsafe { read_u32_ptr(src_ptr.add(ref_pos)) == read_u32_ptr(src_ptr.add(ip)) }
            {
                break;
            }
        }

        while ip > anchor && ref_pos > 0 && src[ip - 1] == src[ref_pos - 1] {
            ip -= 1;
            ref_pos -= 1;
        }

        loop {
            let match_len =
                MINMATCH + count_match(src, ip + MINMATCH, ref_pos + MINMATCH, match_limit);
            op = encode_sequence(src, dst, anchor, ip, match_len, ip - ref_pos, op)?;
            ip += match_len;
            anchor = ip;

            if ip >= mflimit_plus_one {
                return emit_last_literals(src, dst, anchor, op);
            }

            ref_pos = next_position::<BY_U16, _>(src, ip, table);
            if ip > ref_pos
                && ip - ref_pos <= LZ4_DISTANCE_MAX
                && unsafe { read_u32_ptr(src_ptr.add(ref_pos)) == read_u32_ptr(src_ptr.add(ip)) }
            {
                continue;
            }

            ip += 1;
            forward_h = hash_fast_const::<BY_U16>(src, ip);
            break;
        }
    }
}

/// Fast LZ4 block compressor under the `fillOutput` directive: writes as much
/// of `src` as can fit into `dst` and returns `(consumed, written)`. Mirrors
/// upstream `LZ4_compress_generic_validated(..., fillOutput, ...)` in lz4.c.
/// In contrast to `compress_block`, encoding never simply bails on overflow:
/// when the destination cannot hold the next sequence, the parser stops or
/// truncates the trailing literals run.
fn compress_dest_size(src: &[u8], dst: &mut [u8], acceleration: usize) -> Option<(usize, usize)> {
    // Single-pass fillOutput compressor, mirroring upstream
    // `LZ4_compress_generic(..., fillOutput, ...)` (lz4.c:931+). The
    // previous implementation binary-searched over input prefixes; this
    // version makes one pass and truncates when the destination fills.
    if dst.is_empty() {
        return None;
    }
    let olimit = dst.len();

    if src.len() < MFLIMIT + 1 {
        return Some(emit_truncated_last_literals(src, dst, 0, 0, olimit));
    }

    if src.len() < LZ4_64K_LIMIT {
        compress_dest_size_inner::<true>(src, dst, acceleration, olimit)
    } else {
        compress_dest_size_inner::<false>(src, dst, acceleration, olimit)
    }
}

fn compress_dest_size_inner<const BY_U16: bool>(
    src: &[u8],
    dst: &mut [u8],
    acceleration: usize,
    olimit: usize,
) -> Option<(usize, usize)> {
    // Tail spaces required by upstream's pre-checks. The "+ MFLIMIT - MINMATCH"
    // term reserves room so the parser can always fall through to a final
    // literal run that satisfies LZ4's end-of-block constraint.
    let tail = MFLIMIT - MINMATCH; // = 8
    let last_lit = LAST_LITERALS; // = 5
    let hash_bits = if BY_U16 {
        LZ4_HASH_BITS_U16
    } else {
        LZ4_HASH_BITS
    };
    // u32 hash table entries — see compress_block above for rationale.
    let mut table = vec![0u32; 1 << hash_bits];
    let table = &mut table[..];
    let mut ip = 0usize;
    let mut anchor = 0usize;
    let mut op = 0usize;
    let mflimit_plus_one = src.len() - MFLIMIT + 1;
    let match_limit = src.len() - LAST_LITERALS;

    table[hash_fast_const::<BY_U16>(src, ip)] = ip as u32;
    ip += 1;
    let mut forward_h = hash_fast_const::<BY_U16>(src, ip);

    'outer: loop {
        let mut forward_ip = ip;
        let mut step = 1usize;
        let mut search_match_nb = acceleration << 6;
        let mut ref_pos;

        loop {
            let h = forward_h;
            ip = forward_ip;
            forward_ip += step;
            step = search_match_nb >> 6;
            search_match_nb += 1;

            if forward_ip > mflimit_plus_one {
                break 'outer;
            }

            ref_pos = table[h] as usize;
            forward_h = hash_fast_const::<BY_U16>(src, forward_ip);
            table[h] = ip as u32;

            if ip > ref_pos
                && ip - ref_pos <= LZ4_DISTANCE_MAX
                && unsafe {
                    read_u32_ptr(src.as_ptr().add(ref_pos)) == read_u32_ptr(src.as_ptr().add(ip))
                }
            {
                break;
            }
        }

        while ip > anchor && ref_pos > 0 && src[ip - 1] == src[ref_pos - 1] {
            ip -= 1;
            ref_pos -= 1;
        }

        loop {
            let lit_len = ip - anchor;

            // Upstream's pre-token fillOutput check (lz4.c:1114-1118):
            //   op + (litLength+240)/255 + litLength + 2 + 1 + MFLIMIT - MINMATCH > olimit
            if op + (lit_len + 240) / 255 + lit_len + 2 + 1 + tail > olimit {
                break 'outer;
            }

            let token_pos = op;
            op += 1;
            if lit_len >= 15 {
                let mut extra = lit_len - 15;
                while extra >= 255 {
                    dst[op] = 255;
                    op += 1;
                    extra -= 255;
                }
                dst[op] = extra as u8;
                op += 1;
            }
            dst[op..op + lit_len].copy_from_slice(&src[anchor..ip]);
            op += lit_len;

            // Upstream's pre-offset fillOutput check (lz4.c:1143-1148): if the
            // match is too close to the end, rewind the token and bail.
            if op + 2 + 1 + tail > olimit {
                op = token_pos;
                break 'outer;
            }

            let offset = ip - ref_pos;
            dst[op..op + 2].copy_from_slice(&(offset as u16).to_le_bytes());
            op += 2;

            let mut match_code = count_match(src, ip + MINMATCH, ref_pos + MINMATCH, match_limit);
            ip += match_code + MINMATCH;

            // Upstream's match-code overflow path (lz4.c:1183-1208): in
            // fillOutput mode, shrink the match instead of bailing. The
            // formula computes the largest match_code whose length-extension
            // bytes still fit alongside the reserved last-literals room.
            if op + (1 + last_lit) + (match_code + 240) / 255 > olimit {
                let avail = olimit.saturating_sub(op + 1 + last_lit);
                let new_match_code = 14 + avail.saturating_mul(255);
                if new_match_code < match_code {
                    ip -= match_code - new_match_code;
                    match_code = new_match_code;
                } else {
                    // Shouldn't happen given the trigger condition, but stay
                    // defensive — leave match_code untouched.
                }
            }

            let token_lit_bits = (cmp::min(lit_len, 15) as u8) << 4;
            if match_code >= 15 {
                dst[token_pos] = token_lit_bits | 0x0F;
                let mut ml = match_code - 15;
                while ml >= 255 {
                    dst[op] = 255;
                    op += 1;
                    ml -= 255;
                }
                dst[op] = ml as u8;
                op += 1;
            } else {
                dst[token_pos] = token_lit_bits | (match_code as u8);
            }

            anchor = ip;

            if ip >= mflimit_plus_one {
                break 'outer;
            }

            let next_ref = next_position::<BY_U16, _>(src, ip, table);
            if ip > next_ref
                && ip - next_ref <= LZ4_DISTANCE_MAX
                && unsafe {
                    read_u32_ptr(src.as_ptr().add(next_ref)) == read_u32_ptr(src.as_ptr().add(ip))
                }
            {
                ref_pos = next_ref;
                continue;
            }

            ip += 1;
            forward_h = hash_fast_const::<BY_U16>(src, ip);
            break;
        }
    }

    Some(emit_truncated_last_literals(src, dst, anchor, op, olimit))
}

/// Emit a final-literals run for the `fillOutput` path, truncating the run if
/// it would overflow the output buffer. Mirrors upstream's `_last_literals`
/// fallback block (lz4.c:1298-1325) under the `fillOutput` directive. Returns
/// `(consumed, written)`.
fn emit_truncated_last_literals(
    src: &[u8],
    dst: &mut [u8],
    anchor: usize,
    mut op: usize,
    olimit: usize,
) -> (usize, usize) {
    // Mirrors upstream's `_last_literals` block (lz4.c:1298-1325) under the
    // fillOutput directive. Returns (consumed, written).
    let mut last_run = src.len() - anchor;
    let needed = op + last_run + 1 + (last_run + 255 - 15) / 255;
    if needed > olimit {
        // Upstream:
        //   lastRun  = (size_t)(olimit-op) - 1;
        //   lastRun -= (lastRun + 256 - RUN_MASK) / 256;
        let avail = olimit.saturating_sub(op + 1);
        let extension_bytes = (avail + 256 - 15) / 256;
        last_run = avail.saturating_sub(extension_bytes);
    }
    if op >= olimit {
        // No room even for a token — return what we have.
        return (anchor, op);
    }
    if last_run >= 15 {
        dst[op] = 0xF0; // RUN_MASK << ML_BITS
        op += 1;
        let mut accum = last_run - 15;
        while accum >= 255 {
            dst[op] = 255;
            op += 1;
            accum -= 255;
        }
        dst[op] = accum as u8;
        op += 1;
    } else {
        dst[op] = (last_run as u8) << 4;
        op += 1;
    }
    dst[op..op + last_run].copy_from_slice(&src[anchor..anchor + last_run]);
    op += last_run;
    (anchor + last_run, op)
}

/// Mirror `LZ4_renormDictT()` (lz4.c:1683): when `currentOffset` would overflow
/// the 31-bit index space, rescale the hash table and offsets back down by a
/// `currentOffset - 64 KiB` delta so every stored index stays comparable.
fn renorm_fast_stream(ctx: &mut EncodeStreamCtx, next_size: usize) {
    if ctx.current_offset as u64 + next_size as u64 <= 0x8000_0000 {
        return;
    }
    let delta = ctx.current_offset - 64 * 1024;
    for h in ctx.hash_table.iter_mut() {
        *h = (*h).saturating_sub(delta);
    }
    ctx.current_offset = 64 * 1024;
    if ctx.dict_size > 64 * 1024 {
        ctx.dict_size = 64 * 1024;
    }
}

/// Streaming fast compression of one block, mirroring the body of
/// `LZ4_compress_fast_continue()` (lz4.c:1703) for the copy-based port: the
/// accumulated history plays the role of the external dictionary, the hash
/// table and `currentOffset`/`dictSize` persist across calls in `ctx`, and the
/// block is appended to the history afterwards. Always uses `byU32` indices,
/// like upstream's streaming path.
fn compress_fast_continue_block(
    ctx: &mut EncodeStreamCtx,
    src: &[u8],
    dst: &mut [u8],
    acceleration: usize,
) -> Option<usize> {
    if src.len() > LZ4_MAX_INPUT_SIZE as usize {
        return None;
    }
    if ctx.dict_size == 0 && !ctx.attached_dictionary && src.len() >= LZ4_CLEAR_TABLE_THRESHOLD {
        // New stream: clearing beats rejecting stale entries.
        ctx.prepare_table(src.len());
    }
    renorm_fast_stream(ctx, src.len());
    let current_offset = ctx.current_offset as usize;
    let start = src.as_ptr() as usize;
    let end = start.wrapping_add(src.len());
    let dict_end = ctx.dict_ptr.wrapping_add(ctx.dict_size as usize);
    let prefix = !ctx.attached_dictionary && start == dict_end;
    let old_len = ctx.dict_size as usize;
    let mut dict_size = old_len;
    if !ctx.attached_dictionary {
        if end > ctx.dict_ptr && start < dict_end {
            // Only the part of the dictionary beyond the input remains.
            dict_size = dict_end.saturating_sub(end);
        }
        if !prefix && dict_size < 4 {
            dict_size = 0;
        }
    }
    let history_len = dict_size;
    let base = history_len;

    // Contiguous `history ++ src` view backs all byte reads, so a match found
    // in the history that runs past its end keeps counting into the current
    // block for free (mirroring upstream's two-step extDict counter, lz4.c:1164).
    let mut full = Vec::with_capacity(history_len + src.len());
    full.extend_from_slice(&ctx.history[old_len - history_len..old_len]);
    full.extend_from_slice(src);

    // Index space, mirroring `LZ4_compress_generic_validated()`. The current
    // block starts at `startIndex == currentOffset`; a physical offset `f` into
    // `full` maps to the upstream index `f + delta`. `prefixIdxLimit` (built
    // from the logical `dictSize`) bounds which historical bytes are reachable.
    let delta = current_offset - history_len; // physical -> index
    let prefix_idx_limit = current_offset.saturating_sub(dict_size);
    // dictIssue (lz4.c:1769): a sub-window dictionary can leave table slots
    // pointing below `prefixIdxLimit`, which must be skipped.
    let dict_small = dict_size < 64 * 1024 && dict_size < current_offset;

    let written = compress_fast_extdict_loop(
        &full,
        dst,
        &mut ctx.hash_table,
        base,
        delta,
        current_offset,
        prefix_idx_limit,
        dict_small,
        prefix,
        acceleration,
    );
    // The parser has already inserted indices into this block, including
    // when the output was too small. Advance the index space with it.
    ctx.current_offset = (current_offset + src.len()) as u32;
    ctx.table_type = TableType::ByU32;
    let keep = if prefix { full.len() } else { src.len() }.min(LZ4_HISTORY_MAX);
    ctx.history[..keep].copy_from_slice(&full[full.len() - keep..]);
    ctx.dict_ptr = end.wrapping_sub(keep);
    ctx.dict_size = keep as u32;
    ctx.attached_dictionary = false;
    written
}

/// The `dictDirective == usingExtDict` parser from
/// `LZ4_compress_generic_validated()` (lz4.c:1036). Operates on the contiguous
/// `full = history ++ block` buffer using a persistent `table` of absolute
/// indices; `base` is the physical start of the current block, `delta` converts
/// physical offsets to indices, and `prefix_idx_limit` / `dict_small` gate
/// historical matches.
#[allow(clippy::too_many_arguments)]
fn compress_fast_extdict_loop(
    full: &[u8],
    dst: &mut [u8],
    table: &mut [u32],
    base: usize,
    delta: usize,
    current_offset: usize,
    prefix_idx_limit: usize,
    dict_small: bool,
    prefix: bool,
    acceleration: usize,
) -> Option<usize> {
    let src_len = full.len() - base;
    let mut anchor = base;
    let op = 0usize;

    // Input too small : emit all literals, without touching the hash table
    // (upstream jumps to _last_literals before the first byte, lz4.c:998).
    if src_len < MFLIMIT + 1 {
        return emit_last_literals_with_base(full, dst, base, anchor, op);
    }

    let mflimit_plus_one = base + src_len - MFLIMIT + 1;
    let match_limit = base + src_len - LAST_LITERALS;

    let read32 = |f: usize| read_u32(&full[f..]);

    let mut op = op;

    // First byte
    let mut ip = base;
    table[hash_fast(full, ip, false)] = (ip + delta) as u32;
    ip += 1;
    let mut forward_h = hash_fast(full, ip, false);

    loop {
        // ---- Find a match (lz4.c:1036) ----
        let mut forward_ip = ip;
        let mut step = 1usize;
        let mut search_match_nb = acceleration << 6;
        let mut ref_pos; // physical offset of the match in `full`
        let mut low_limit; // physical lower bound for the catch-up below
        loop {
            let h = forward_h;
            let current = forward_ip + delta;
            let match_index = table[h] as usize;
            ip = forward_ip;
            forward_ip += step;
            step = search_match_nb >> 6;
            search_match_nb += 1;

            if forward_ip > mflimit_plus_one {
                return emit_last_literals_with_base(full, dst, base, anchor, op);
            }

            // usingExtDict dispatch (lz4.c:1066): a candidate below startIndex
            // is in the external dictionary, otherwise it is in the prefix.
            if match_index < current_offset {
                ref_pos = match_index.wrapping_sub(delta);
                low_limit = 0; // history starts at the dictionary
            } else {
                ref_pos = match_index - delta;
                low_limit = if prefix { 0 } else { base };
            }
            forward_h = hash_fast(full, forward_ip, false);
            table[h] = current as u32;

            if dict_small && match_index < prefix_idx_limit {
                continue; // match outside of valid area
            }
            if match_index >= current || match_index + LZ4_DISTANCE_MAX < current {
                continue; // too far
            }
            if read32(ref_pos) == read32(ip) {
                break; // match found
            }
        }

        // ---- Catch up (lz4.c:1100): extend the match backwards, but never
        // past `low_limit` (the dictionary start for an extDict match, the
        // current block start for a prefix match). ----
        if ref_pos > low_limit && full[ip - 1] == full[ref_pos - 1] {
            loop {
                ip -= 1;
                ref_pos -= 1;
                if !(ip > anchor && ref_pos > low_limit && full[ip - 1] == full[ref_pos - 1]) {
                    break;
                }
            }
        }

        loop {
            // Encode literals + offset + match length. The contiguous count
            // crosses the dict/prefix boundary on its own, matching the upstream
            // extDict counter that resumes in the prefix (lz4.c:1164-1175).
            let match_len =
                MINMATCH + count_match(full, ip + MINMATCH, ref_pos + MINMATCH, match_limit);
            op = encode_sequence(full, dst, anchor, ip, match_len, ip - ref_pos, op)?;
            ip += match_len;
            anchor = ip;

            // Test end of chunk (lz4.c:1229)
            if ip >= mflimit_plus_one {
                return emit_last_literals_with_base(full, dst, base, anchor, op);
            }

            // Fill table and test next position, without catch-up. First, the
            // position after the previous occurrence of `ip - 1`, if it matches
            // 8 bytes (see `next_position`).
            let current = ip + delta;
            let h_prev = hash_fast(full, ip - 1, false);
            let h = hash_fast(full, ip, false);
            let after_prev = table[h_prev] as usize + 1;
            table[h_prev] = (current - 1) as u32;
            let matches = after_prev < current
                && after_prev + LZ4_DISTANCE_MAX >= current
                && (!dict_small || after_prev >= prefix_idx_limit)
                // Upstream compares within one segment.
                && (prefix || after_prev >= current_offset || after_prev + 8 <= current_offset)
                && read_u64(&full[after_prev - delta..]) == read_u64(&full[ip..]);
            let match_index = if matches { after_prev } else { table[h] as usize };
            if match_index < current_offset {
                ref_pos = match_index.wrapping_sub(delta);
            } else {
                ref_pos = match_index - delta;
            }
            table[h] = current as u32;
            if (!dict_small || match_index >= prefix_idx_limit)
                && match_index < current
                && match_index + LZ4_DISTANCE_MAX >= current
                && read32(ref_pos) == read32(ip)
            {
                continue;
            }

            ip += 1;
            forward_h = hash_fast(full, ip, false);
            break;
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct HcMatch {
    start: usize,
    len: usize,
    off: usize,
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
struct HcOptimal {
    // u32 instead of usize: `price`, `off`, `mlen`, `litlen` all stay well
    // under 2^32 (the maximum block size is `LZ4_OPT_NUM = 4096`, distances
    // are bounded by `LZ4_DISTANCE_MAX = 65535`, and prices are bounded by
    // a small multiple of `LZ4_OPT_NUM`). Halving the struct from 32 bytes
    // to 16 bytes cuts the `opt` table from 128 KiB to 64 KiB and is a
    // meaningful cache-traffic reduction in the inner optimal-parser loop.
    //
    // NOTE: Tried shrinking off/mlen/litlen to u16 (12-byte struct) — that
    // actually slowed HC10/11/12 by 30-40% because the awkward 12-byte
    // entry layout (5 per 64-byte cache line with 4 bytes of slack)
    // produces worse codegen and unaligned accesses. 16 bytes (4 entries
    // per cache line, all u32-aligned) is the sweet spot.
    price: u32,
    off: u32,
    mlen: u32,
    litlen: u32,
}

/// Starting offset added to every physical position before it is stored in
/// `HcTables::hash` or used for chain arithmetic. Mirrors upstream's
/// `LZ4HC_init_internal` which pushes `dictLimit` and `lowLimit` to at least
/// `64 KiB` so the `u16`-delta chain walk can never wrap a valid candidate
/// below zero: any logical position stored in the hash table is `>= 64 KiB`
/// and every chain delta is `<= 65535`, so `candidate_log -= delta` stays
/// positive and the `candidate_log >= lowest_log` exit is exact.
const HC_OFFSET: u32 = (LZ4_DISTANCE_MAX + 1) as u32;

/// Size of the chain table — fixed by the LZ4 format. Hoisted to a const
/// so the array types in `HcTables` can use it directly.
const HC_CHAIN_SIZE: usize = LZ4_DISTANCE_MAX + 1;

#[derive(Clone, Copy, Default)]
struct HcPrefix<'a> {
    len: usize,
    attached: Option<&'a HcTables<'a>>,
}

#[derive(Debug)]
struct HcTables<'a> {
    attached: Option<&'a HcTables<'a>>,
    mid: bool,
    /// Head-of-chain per hash: logical positions (`physical + HC_OFFSET`).
    /// Initialized to `0` so an empty bucket yields a `candidate_log < HC_OFFSET`
    /// that fails the `candidate_log >= lowest_log` loop condition without any
    /// explicit sentinel check.
    ///
    /// Stored as `Box<[u32; LZ4HC_HASH_SIZE]>` rather than `Vec<u32>` so the
    /// length is compile-time known and LLVM can DCE per-access bounds
    /// checks in `insert_until`'s hot loop.
    hash: Box<[u32; LZ4HC_HASH_SIZE]>,
    /// Delta to the previous chain entry, clamped to `LZ4_DISTANCE_MAX`.
    /// Initial `0xFFFF` entries mirror upstream's `MEM_INIT(chainTable, 0xFF)`
    /// so first-ever walks step off the end of the search window immediately.
    /// Same `Box<[_; N]>` trick as `hash` above.
    chain: Box<[u16; HC_CHAIN_SIZE]>,
    next_to_update: usize,
    /// Offset where the contiguous prefix begins, after any external
    /// dictionary. Equivalent to upstream's
    /// `prefixPtr` in that `prefixPtr == &full[base]`. Used by the HC
    /// pattern-analysis branch to replicate upstream's `protectDictEnd`
    /// guard so the repeated-pattern fast path is not entered when a
    /// dict-area candidate sits in the last 3 bytes before the prefix.
    base: usize,
}

impl<'a> HcTables<'a> {
    fn dictionary(dict: &[u8], mid: bool) -> Self {
        let mut table = Self::with_base(dict.len());
        table.mid = mid;
        if mid {
            // The upstream union stores the two MID tables in the two
            // halves of the HC hash array, with an empty chain table.
            let mut hashes = Box::new(MidTables::new());
            fill_lz4mid_dict_table(&mut hashes, dict, dict.len());
            for (slot, &pos) in table
                .hash
                .iter_mut()
                .zip(hashes.hash4.iter().chain(&hashes.hash8))
            {
                if pos != u32::MAX {
                    *slot = Self::to_log(pos as usize);
                }
            }
        } else {
            table.insert_until(dict, dict.len());
        }
        table
    }

    fn for_block(full: &[u8], base: usize, prefix: HcPrefix<'a>) -> Self {
        let start = base.saturating_sub(prefix.len);
        let mut table = Self::with_base(start);
        table.attached = prefix.attached;
        if start > 0 && prefix.attached.is_none() {
            table.insert_until(full, start.saturating_sub(3));
        }
        table.next_to_update = start;
        table
    }

    fn with_base(base: usize) -> Self {
        Self {
            attached: None,
            mid: false,
            hash: vec![0u32; LZ4HC_HASH_SIZE]
                .into_boxed_slice()
                .try_into()
                .unwrap(),
            chain: vec![LZ4_DISTANCE_MAX as u16; HC_CHAIN_SIZE]
                .into_boxed_slice()
                .try_into()
                .unwrap(),
            next_to_update: 0,
            base,
        }
    }

    /// Convert a physical buffer position to the logical position used for
    /// storage in `hash` and for chain arithmetic.
    #[inline(always)]
    fn to_log(pos: usize) -> u32 {
        (pos as u32).wrapping_add(HC_OFFSET)
    }

    /// Convert a logical position back to the physical buffer position. Only
    /// valid after a `>= lowest_log` check has ensured the logical position
    /// is at least `HC_OFFSET`.
    #[inline(always)]
    fn to_phys(log: u32) -> usize {
        log.wrapping_sub(HC_OFFSET) as usize
    }

    #[inline]
    fn insert_until(&mut self, src: &[u8], target: usize) {
        let end = cmp::min(target, src.len().saturating_sub(MINMATCH - 1));
        while self.next_to_update < end {
            let pos = self.next_to_update;
            let h = hash4_hc(src, pos);
            let log_pos = Self::to_log(pos);
            let prev_log = self.hash[h];
            // delta = log_pos - prev_log, clamped to LZ4_DISTANCE_MAX. When
            // `prev_log` is 0 (empty bucket) the computed delta always exceeds
            // 65535, so it clamps to the sentinel and a later chain walk
            // lands below `lowest_log` on the next step.
            let delta = cmp::min(log_pos - prev_log, HC_OFFSET - 1) as u16;
            self.chain[pos & LZ4_DISTANCE_MAX] = delta;
            self.hash[h] = log_pos;
            self.next_to_update += 1;
        }
    }

    /// Returns the physical position stored in the chain before `pos`, or
    /// `usize::MAX` if the chain step goes below the HC search window (the
    /// logical delta lands at or below `HC_OFFSET`).
    #[inline]
    fn previous(&self, pos: usize) -> usize {
        let log_pos = Self::to_log(pos);
        let delta = self.chain[pos & LZ4_DISTANCE_MAX] as u32;
        let prev_log = log_pos.wrapping_sub(delta);
        if prev_log < HC_OFFSET {
            usize::MAX
        } else {
            Self::to_phys(prev_log)
        }
    }
}

#[derive(Debug)]
struct MidTables {
    indexed_len: usize,
    hash4: [u32; LZ4MID_HASH_SIZE],
    hash8: [u32; LZ4MID_HASH_SIZE],
}

impl MidTables {
    fn new() -> Self {
        Self {
            indexed_len: 0,
            hash4: [u32::MAX; LZ4MID_HASH_SIZE],
            hash8: [u32::MAX; LZ4MID_HASH_SIZE],
        }
    }

    // Positions are relative to the concatenated history and current block.
    // Rebase after discarding old history, including after a dictionary save.
    fn rebase(&mut self, history: usize, total: usize) {
        let dropped = self.indexed_len.saturating_sub(history) as u32;
        if dropped != 0 {
            for pos in self.hash4.iter_mut().chain(&mut self.hash8) {
                if *pos != u32::MAX {
                    *pos = pos.checked_sub(dropped).unwrap_or(u32::MAX);
                }
            }
        }
        self.indexed_len = total;
    }

    fn add4(&mut self, src: &[u8], pos: usize) {
        self.add4_index(src, pos, pos);
    }

    fn add4_index(&mut self, src: &[u8], pos: usize, index: usize) {
        if pos + MINMATCH <= src.len() {
            self.hash4[hash4_mid(src, pos)] = index as u32;
        }
    }

    fn add8(&mut self, src: &[u8], pos: usize) {
        self.add8_index(src, pos, pos);
    }

    fn add8_index(&mut self, src: &[u8], pos: usize, index: usize) {
        if pos + LZ4MID_HASHSIZE <= src.len() {
            self.hash8[hash8_mid(src, pos)] = index as u32;
        }
    }
}

/// Fill the LZ4mid hash tables with references into the dictionary prefix.
/// Mirrors upstream `LZ4MID_fillHTable()` (lz4hc.c:514): "the resulting table
/// is only exploitable by LZ4MID (level 2)". The first pass strides by 3 and
/// updates both `hash4` and `hash8`; the second pass dense-updates `hash8`
/// over the most recent 32 KiB so short-distance matches near the prefix
/// boundary still hit.
fn fill_lz4mid_dict_table(table: &mut MidTables, full: &[u8], base: usize) {
    if base <= LZ4MID_HASHSIZE {
        return;
    }
    let target = base - LZ4MID_HASHSIZE;
    let mut idx = 0usize;
    while idx < target {
        table.add4_index(full, idx, idx);
        table.add8_index(full, idx + 1, idx + 1);
        idx += 3;
    }

    idx = if base > 32 * 1024 + LZ4MID_HASHSIZE {
        target - 32 * 1024
    } else {
        0
    };
    while idx < target {
        table.add8_index(full, idx, idx);
        idx += 1;
    }
}

/// LZ4mid (level 2) compressor without a dictionary. Trampolines into
/// `compress_block_lz4mid_with_base` with `base == 0`.
fn compress_block_lz4mid(src: &[u8], dst: &mut [u8], fill: bool) -> Option<(usize, usize)> {
    compress_block_lz4mid_with_base(src, dst, 0, fill)
}

/// LZ4mid (level 2) block compressor. Mirrors upstream `LZ4MID_compress()`
/// (lz4hc.c:554+): a two-table (hash4 + hash8) parser that probes the longer
/// hash first, optionally peeks one position ahead, and adopts the better
/// match. `base` is the offset inside `full` where the input to be emitted
/// starts; `full[..base]` is the external dictionary (upstream `extDict`,
/// `dictStart..dictStart + (prefixIdx - dictIdx)`), or empty. Matches into the
/// dictionary are capped at the dictionary end and catch-back never crosses
/// into it, exactly as upstream treats a separate extDict segment.
///
/// `fill` selects upstream's `fillOutput` directive (otherwise
/// `limitedOutput`). Returns `(written, consumed)` where `consumed` is the
/// number of input bytes (from `base`) represented in the output.
fn compress_block_lz4mid_with_base(
    full: &[u8],
    dst: &mut [u8],
    base: usize,
    fill: bool,
) -> Option<(usize, usize)> {
    let src_len = full.len().checked_sub(base)?;
    if src_len < MFLIMIT + 1 {
        return hc_last_literals(full, dst, base, base, 0, fill);
    }

    let mut table = MidTables::new();
    if base > 0 {
        fill_lz4mid_dict_table(&mut table, full, base);
    }
    compress_mid_table(full, dst, base, base, fill, &mut table, None)
}

fn compress_mid_table(
    full: &[u8],
    dst: &mut [u8],
    base: usize,
    prefix: usize,
    fill: bool,
    table: &mut MidTables,
    cdict: Option<&HcTables>,
) -> Option<(usize, usize)> {
    if full.len() - base < MFLIMIT + 1 {
        return hc_last_literals(full, dst, base, base, 0, fill);
    }
    let mut anchor = base;
    let mut ip = base;
    let mut op = 0usize;
    let mflimit = full.len() - MFLIMIT;
    let match_limit = full.len() - LAST_LITERALS;
    let mut overflow: Option<(usize, usize)> = None;

    'main: while ip <= mflimit {
        let search_ip = ip;
        let mut match_len = 0usize;
        let mut match_distance = 0usize;

        let h8 = hash8_mid(full, ip);
        let pos8 = table.hash8[h8] as usize;
        table.hash8[h8] = ip as u32;
        if pos8 < ip && ip - pos8 <= LZ4_DISTANCE_MAX {
            let limit = if pos8 >= prefix {
                match_limit
            } else {
                ip + cmp::min(prefix - pos8, match_limit - ip)
            };
            match_len = count_match(full, ip, pos8, limit);
            if match_len >= MINMATCH {
                match_distance = ip - pos8;
            }
        }

        if match_len < MINMATCH {
            let h4 = hash4_mid(full, ip);
            let pos4 = table.hash4[h4] as usize;
            table.hash4[h4] = ip as u32;
            match_len = 0;
            if pos4 < ip && ip - pos4 <= LZ4_DISTANCE_MAX {
                if pos4 >= prefix {
                    match_len = count_match(full, ip, pos4, match_limit);
                    if match_len >= MINMATCH {
                        match_distance = ip - pos4;

                        let ip1 = ip + 1;
                        let h8_next = hash8_mid(full, ip1);
                        let pos8_next = table.hash8[h8_next] as usize;
                        if pos8_next < ip1
                            && ip1 - pos8_next <= LZ4_DISTANCE_MAX
                            && pos8_next >= prefix
                            && ip < mflimit
                        {
                            let len2 = count_match(full, ip1, pos8_next, match_limit);
                            if len2 > match_len {
                                table.hash8[h8_next] = ip1 as u32;
                                ip = ip1;
                                match_len = len2;
                                match_distance = ip1 - pos8_next;
                            }
                        }
                    }
                } else {
                    let limit = ip + cmp::min(prefix - pos4, match_limit - ip);
                    match_len = count_match(full, ip, pos4, limit);
                    if match_len >= MINMATCH {
                        match_distance = ip - pos4;
                    }
                }
            }
        }

        // LZ4MID_searchHCDict runs only when both local probes missed.
        // Search at most two HC chain entries, stopping at the dictionary end.
        if match_len < MINMATCH && ip - prefix < LZ4_DISTANCE_MAX - 8 {
            if let Some(hc) = cdict {
                let dropped = hc.base.saturating_sub(prefix);
                let mut pos = HcTables::to_phys(hc.hash[hash4_hc(full, ip)]);
                for attempt in 0..2 {
                    if hc.mid {
                        let slot = if attempt == 0 {
                            LZ4MID_HASH_SIZE + hash8_mid(full, ip)
                        } else {
                            hash4_mid(full, ip)
                        };
                        pos = HcTables::to_phys(hc.hash[slot]);
                        if pos < dropped
                            || pos >= hc.base
                            || ip - (pos - dropped) > LZ4_DISTANCE_MAX
                        {
                            continue;
                        }
                    }
                    if pos < dropped || pos >= hc.base {
                        break;
                    }
                    let candidate = pos - dropped;
                    if ip - candidate > LZ4_DISTANCE_MAX {
                        break;
                    }
                    let limit = match_limit.min(ip + prefix - candidate);
                    let len = count_match(full, ip, candidate, limit);
                    if len >= MINMATCH && len > match_len {
                        match_len = len;
                        match_distance = ip - candidate;
                    }
                    if hc.mid && match_len >= MINMATCH {
                        break;
                    }
                    pos = hc.previous(pos);
                }
            }
        }
        if match_len < MINMATCH {
            ip += 1 + ((ip - anchor) >> 9);
            continue;
        }

        while ip > anchor
            && ip - prefix > match_distance
            && full[ip - 1] == full[ip - match_distance - 1]
        {
            ip -= 1;
            match_len += 1;
        }

        table.add8_index(full, ip + 1, search_ip + 1);
        table.add8_index(full, ip + 2, search_ip + 2);
        table.add4_index(full, ip + 1, search_ip + 1);

        if fill && hc_fill_overflows(op, ip - anchor, match_len, dst.len()) {
            overflow = Some((match_len, match_distance));
            break 'main;
        }
        op = encode_sequence(full, dst, anchor, ip, match_len, match_distance, op)?;
        ip += match_len;
        anchor = ip;

        if ip - 2 < full.len() - LZ4MID_HASHSIZE {
            if ip - prefix > 5 {
                table.add8(full, ip - 5);
            }
            table.add8(full, ip - 3);
            table.add8(full, ip - 2);
            table.add4(full, ip - 2);
            table.add4(full, ip - 1);
        }
    }

    if let Some((ml, off)) = overflow {
        hc_fill_last_sequence(full, dst, &mut anchor, &mut ip, &mut op, ml, off)?;
    }
    hc_last_literals(full, dst, base, anchor, op, fill)
}

/// HC block compressor entry point without a dictionary. Mirrors upstream
/// `LZ4HC_compress_generic_internal()` (lz4hc.c:1419+): dispatches to the
/// LZ4mid strategy at levels 1-2, the optimal parser at levels 10-12, and the
/// hash-chain parser otherwise. `compression_level` is normalized via
/// `normalize_hc_level` so out-of-range values map to upstream defaults.
fn compress_block_hc(
    src: &[u8],
    dst: &mut [u8],
    compression_level: c_int,
    favor_dec_speed: bool,
) -> Option<usize> {
    compress_block_hc_generic(src, dst, compression_level, favor_dec_speed, false).map(|(w, _)| w)
}

/// Shared body of `compress_block_hc` / `compress_hc_dest_size`. `fill`
/// selects upstream's `fillOutput` directive (`limitedOutput` otherwise).
/// Returns `(written, consumed)`.
fn compress_block_hc_generic(
    src: &[u8],
    dst: &mut [u8],
    compression_level: c_int,
    favor_dec_speed: bool,
    fill: bool,
) -> Option<(usize, usize)> {
    if dst.is_empty() {
        return None;
    }
    if src.is_empty() {
        dst[0] = 0;
        return Some((1, 0));
    }
    let level = normalize_hc_level(compression_level);
    if level <= 2 {
        return compress_block_lz4mid(src, dst, fill);
    }
    if level >= 10 {
        return compress_block_hc_optimal(
            src,
            dst,
            0,
            HcPrefix::default(),
            level,
            favor_dec_speed,
            fill,
        );
    }
    compress_block_hc_hashchain(src, dst, 0, HcPrefix::default(), level, fill)
}

/// Upstream `LZ4HC_compress_hashChain()` port, shared between no-dict and
/// dict compression. `base` is the offset inside `full` where the input to be
/// emitted starts; `full[..base]` is retained history (either empty or the
/// concatenated dictionary).
fn compress_block_hc_hashchain(
    full: &[u8],
    dst: &mut [u8],
    base: usize,
    prefix: HcPrefix<'_>,
    level: c_int,
    fill: bool,
) -> Option<(usize, usize)> {
    match level {
        3 => compress_block_hc_hashchain_impl::<4, false>(full, dst, base, prefix, fill),
        4 => compress_block_hc_hashchain_impl::<8, false>(full, dst, base, prefix, fill),
        5 => compress_block_hc_hashchain_impl::<16, false>(full, dst, base, prefix, fill),
        6 => compress_block_hc_hashchain_impl::<32, false>(full, dst, base, prefix, fill),
        7 => compress_block_hc_hashchain_impl::<64, false>(full, dst, base, prefix, fill),
        8 => compress_block_hc_hashchain_impl::<128, false>(full, dst, base, prefix, fill),
        _ => compress_block_hc_hashchain_impl::<256, true>(full, dst, base, prefix, fill),
    }
}

fn compress_block_hc_hashchain_impl<const ATTEMPTS: usize, const PATTERN_ANALYSIS: bool>(
    full: &[u8],
    dst: &mut [u8],
    base: usize,
    prefix: HcPrefix<'_>,
    fill: bool,
) -> Option<(usize, usize)> {
    if full.len() - base < MFLIMIT + 1 {
        return hc_last_literals(full, dst, base, base, 0, fill);
    }
    let mut table = HcTables::for_block(full, base, prefix);

    let mut anchor = base;
    let mut op = 0usize;
    let mflimit = full.len() - MFLIMIT;
    let match_limit = full.len() - LAST_LITERALS;
    let nomatch = HcMatch {
        start: 0,
        len: 0,
        off: 0,
    };
    let mut ip = base;
    let mut overflow: Option<(usize, usize)> = None;

    'main: while ip <= mflimit {
        let mut m1 = find_hc_match::<PATTERN_ANALYSIS>(full, &mut table, ip, match_limit, ATTEMPTS);
        if m1.len < MINMATCH {
            ip += 1;
            continue;
        }
        let mut start0 = ip;
        let mut m0 = m1;

        'search2: loop {
            let mut start2;
            let mut m2;
            if ip + m1.len <= mflimit {
                start2 = ip + m1.len - 2;
                m2 = find_hc_wider_match::<PATTERN_ANALYSIS, false, false>(
                    full,
                    &mut table,
                    start2,
                    ip,
                    match_limit,
                    m1.len,
                    ATTEMPTS,
                );
                start2 = m2.start;
            } else {
                m2 = nomatch;
                start2 = 0;
            }

            if m2.len <= m1.len {
                hc_encode!(full, dst, fill, anchor, ip, m1.len, m1.off, op, overflow, 'main);
                break 'search2;
            }

            if start0 < ip && start2 < ip + m0.len {
                ip = start0;
                m1 = m0;
            }

            if start2 - ip < 3 {
                ip = start2;
                m1 = m2;
                continue 'search2;
            }

            'search3: loop {
                if start2 - ip < OPTIMAL_ML {
                    let mut new_len = cmp::min(m1.len, OPTIMAL_ML);
                    if ip + new_len > start2 + m2.len - MINMATCH {
                        new_len = start2 - ip + m2.len - MINMATCH;
                    }
                    let correction = new_len.saturating_sub(start2 - ip);
                    if correction > 0 {
                        start2 += correction;
                        m2.start = start2;
                        m2.len -= correction;
                    }
                }

                let mut start3;
                let m3;
                if start2 + m2.len <= mflimit {
                    start3 = start2 + m2.len - 3;
                    m3 = find_hc_wider_match::<PATTERN_ANALYSIS, false, false>(
                        full,
                        &mut table,
                        start3,
                        start2,
                        match_limit,
                        m2.len,
                        ATTEMPTS,
                    );
                    start3 = m3.start;
                } else {
                    m3 = nomatch;
                    start3 = 0;
                }

                if m3.len <= m2.len {
                    if start2 < ip + m1.len {
                        m1.len = start2 - ip;
                    }
                    hc_encode!(full, dst, fill, anchor, ip, m1.len, m1.off, op, overflow, 'main);

                    ip = start2;
                    hc_encode!(full, dst, fill, anchor, ip, m2.len, m2.off, op, overflow, 'main);
                    break 'search2;
                }

                if start3 < ip + m1.len + 3 {
                    if start3 >= ip + m1.len {
                        if start2 < ip + m1.len {
                            let correction = ip + m1.len - start2;
                            start2 += correction;
                            m2.start = start2;
                            m2.len = m2.len.saturating_sub(correction);
                            if m2.len < MINMATCH {
                                start2 = start3;
                                m2 = m3;
                            }
                        }
                        hc_encode!(full, dst, fill, anchor, ip, m1.len, m1.off, op, overflow, 'main);

                        ip = start3;
                        m1 = m3;
                        start0 = start2;
                        m0 = m2;
                        continue 'search2;
                    }

                    start2 = start3;
                    m2 = m3;
                    continue 'search3;
                }

                if start2 < ip + m1.len {
                    if start2 - ip < OPTIMAL_ML {
                        if m1.len > OPTIMAL_ML {
                            m1.len = OPTIMAL_ML;
                        }
                        if ip + m1.len > start2 + m2.len - MINMATCH {
                            m1.len = start2 - ip + m2.len - MINMATCH;
                        }
                        let correction = m1.len.saturating_sub(start2 - ip);
                        if correction > 0 {
                            start2 += correction;
                            m2.start = start2;
                            m2.len -= correction;
                        }
                    } else {
                        m1.len = start2 - ip;
                    }
                }

                hc_encode!(full, dst, fill, anchor, ip, m1.len, m1.off, op, overflow, 'main);

                ip = start2;
                m1 = m2;
                start2 = start3;
                m2 = m3;
                continue 'search3;
            }
        }
    }

    if let Some((ml, off)) = overflow {
        hc_fill_last_sequence(full, dst, &mut anchor, &mut ip, &mut op, ml, off)?;
    }
    hc_last_literals(full, dst, base, anchor, op, fill)
}

/// HC block compressor with a preceding dictionary. Concatenates the
/// (truncated to `LZ4_DISTANCE_MAX`) dictionary in front of `src` and
/// dispatches to the matching HC strategy (LZ4mid / hash-chain / optimal),
/// mirroring upstream `LZ4HC_compress_generic_internal()` with
/// `dictDirective == usingDictCtx`/`usingExtDict`.
/// `prefix.len` counts contiguous bytes at the end of the dictionary.
/// `fill` selects upstream's fillOutput directive. Returns (written, consumed).
fn compress_block_hc_with_dict_generic(
    prefix: HcPrefix<'_>,
    src: &[u8],
    dst: &mut [u8],
    dict: &[u8],
    compression_level: c_int,
    favor_dec_speed: bool,
    fill: bool,
) -> Option<(usize, usize)> {
    let dict_keep = cmp::min(dict.len(), LZ4_DISTANCE_MAX);
    let dict = &dict[dict.len() - dict_keep..];
    let level = normalize_hc_level(compression_level);
    if dict.is_empty() || src.len() < MFLIMIT + usize::from(level < 10) {
        return compress_block_hc_generic(src, dst, compression_level, favor_dec_speed, fill);
    }
    if dst.is_empty() {
        return None;
    }

    let mut full = Vec::with_capacity(dict.len() + src.len());
    full.extend_from_slice(dict);
    full.extend_from_slice(src);
    let base = dict.len();
    if level <= 2 {
        return compress_block_lz4mid_with_base(&full, dst, base, fill);
    }
    if level >= 10 {
        return compress_block_hc_optimal(&full, dst, base, prefix, level, favor_dec_speed, fill);
    }
    compress_block_hc_hashchain(&full, dst, base, prefix, level, fill)
}

/// HC optimal parser (levels 10-12). Mirrors upstream `LZ4HC_compress_optimal`
/// (lz4hc.c:1879+): builds a forward-DP `opt[]` table of best-price
/// (literal, match) decisions over a sliding window of up to `LZ4_OPT_NUM`
/// positions, then traces back to emit the chosen sequences. `base` is the
/// offset inside `full` where the input to be emitted starts; `full[..base]`
/// is retained dictionary prefix (or empty). `favor_dec_speed` enables the
/// upstream `favorDecompressionSpeed` shortcut that biases matching towards
/// faster decode at a small ratio cost.
fn compress_block_hc_optimal(
    full: &[u8],
    dst: &mut [u8],
    base: usize,
    prefix: HcPrefix<'_>,
    compression_level: c_int,
    favor_dec_speed: bool,
    fill: bool,
) -> Option<(usize, usize)> {
    match (normalize_hc_level(compression_level), favor_dec_speed) {
        (10, false) => {
            compress_block_hc_optimal_impl::<96, 64, false, false>(full, dst, base, prefix, fill)
        }
        (10, true) => {
            compress_block_hc_optimal_impl::<96, 64, false, true>(full, dst, base, prefix, fill)
        }
        (11, false) => {
            compress_block_hc_optimal_impl::<512, 128, false, false>(full, dst, base, prefix, fill)
        }
        (11, true) => {
            compress_block_hc_optimal_impl::<512, 128, false, true>(full, dst, base, prefix, fill)
        }
        (_, false) => compress_block_hc_optimal_impl::<16_384, { LZ4_OPT_NUM - 1 }, true, false>(
            full, dst, base, prefix, fill,
        ),
        (_, true) => compress_block_hc_optimal_impl::<16_384, { LZ4_OPT_NUM - 1 }, true, true>(
            full, dst, base, prefix, fill,
        ),
    }
}

fn compress_block_hc_optimal_impl<
    const ATTEMPTS: usize,
    const SUFFICIENT_LEN: usize,
    const FULL_UPDATE: bool,
    const FAVOR_DEC_SPEED: bool,
>(
    full: &[u8],
    dst: &mut [u8],
    base: usize,
    prefix: HcPrefix<'_>,
    fill: bool,
) -> Option<(usize, usize)> {
    // Unlike the other parsers, `LZ4HC_compress_optimal()` has no
    // `LZ4_minLength` check: a 12-byte block still searches one position.
    let src_len = full.len().checked_sub(base)?;
    if src_len < MFLIMIT {
        return hc_last_literals(full, dst, base, base, 0, fill);
    }

    let mut table = HcTables::for_block(full, base, prefix);

    // Allocate on the heap (Box<[_; N]>) instead of `Vec` so the
    // compiler knows the length is fixed at `LZ4_OPT_NUM + 3` and can
    // eliminate per-access bounds checks more aggressively. We keep it on
    // the heap rather than the stack because the array is 64 KiB
    // (4099 × 16 B), which is well above what's safe on the default 8 MiB
    // stack when we're already deep in the encoder call stack.
    let mut opt: Box<[HcOptimal; LZ4_OPT_NUM + 3]> = vec![
        HcOptimal {
            price: u32::MAX / 4,
            off: 0,
            mlen: 1,
            litlen: 0,
        };
        LZ4_OPT_NUM + 3
    ]
    .into_boxed_slice()
    .try_into()
    .unwrap();

    let mut ip = base;
    let mut anchor = base;
    let mut op = 0usize;
    let iend = full.len();
    let mflimit = iend - MFLIMIT;
    let match_limit = iend - LAST_LITERALS;
    // High-water mark of the largest opt[] index written by the previous
    // main-loop iteration. The next iteration only needs to reset the
    // entries it might read. On the first iteration we conservatively clear
    // the full table so pre-loop sentinel values are correct everywhere.
    let mut prev_max_touched: usize = LZ4_OPT_NUM + 2;
    let mut overflow: Option<(usize, usize)> = None;

    'main: while ip <= mflimit {
        let llen = ip - anchor;
        let first_match = find_hc_longer_match::<FAVOR_DEC_SPEED>(
            full,
            &mut table,
            ip,
            match_limit,
            MINMATCH - 1,
            ATTEMPTS,
        );
        if first_match.len == 0 {
            ip += 1;
            continue;
        }

        if first_match.len > SUFFICIENT_LEN {
            hc_encode!(
                full,
                dst,
                fill,
                anchor,
                ip,
                first_match.len,
                first_match.off,
                op,
                overflow,
                'main
            );
            continue;
        }

        // Reset only the prefix of opt[] that the previous iteration
        // touched. Profile showed the unconditional 65-KiB
        // `opt.fill(...)` was burning a huge chunk of HC10 time
        // (visible as many `movdqu %xmm0` writes in `perf annotate`).
        // The largest index any iteration writes is `last_match_pos + 3`
        // (the trailing add_lit loop), so resetting that range plus a
        // little slack is sufficient for the next iteration's reads to
        // see the sentinel everywhere they care about.
        let fill_end = (prev_max_touched + 1).min(LZ4_OPT_NUM + 3);
        opt[..fill_end].fill(HcOptimal {
            price: u32::MAX / 4,
            off: 0,
            mlen: 1,
            litlen: 0,
        });

        for rpos in 0..MINMATCH {
            opt[rpos] = HcOptimal {
                price: hc_literals_price(llen + rpos),
                off: 0,
                mlen: 1,
                litlen: (llen + rpos) as u32,
            };
        }

        // Upstream only asserts `matchML < LZ4_OPT_NUM` here (guaranteed by
        // `first_match.len <= SUFFICIENT_LEN <= LZ4_OPT_NUM - 1`); `opt` has
        // `LZ4_OPT_NUM + 3` entries so `first_len + 3` stays in bounds.
        let first_len = first_match.len;
        for mlen in MINMATCH..=first_len {
            opt[mlen] = HcOptimal {
                price: hc_sequence_price(llen, mlen),
                off: first_match.off as u32,
                mlen: mlen as u32,
                litlen: llen as u32,
            };
        }
        let mut last_match_pos = first_len;
        for add_lit in 1..=3 {
            let pos = last_match_pos + add_lit;
            opt[pos] = HcOptimal {
                price: opt[last_match_pos].price + hc_literals_price(add_lit),
                off: 0,
                mlen: 1,
                litlen: add_lit as u32,
            };
        }

        let mut best_mlen = opt[last_match_pos].mlen as usize;
        let mut best_off = opt[last_match_pos].off as usize;
        let mut cur = 1usize;
        let mut immediate = false;

        while cur < last_match_pos {
            let cur_ptr = ip + cur;
            if cur_ptr > mflimit {
                break;
            }

            if FULL_UPDATE {
                if opt[cur + 1].price <= opt[cur].price
                    && opt[cur + MINMATCH].price < opt[cur].price + 3
                {
                    cur += 1;
                    continue;
                }
            } else if opt[cur + 1].price <= opt[cur].price {
                cur += 1;
                continue;
            }

            let min_len = if FULL_UPDATE {
                MINMATCH - 1
            } else {
                last_match_pos - cur
            };
            let new_match = find_hc_longer_match::<FAVOR_DEC_SPEED>(
                full,
                &mut table,
                cur_ptr,
                match_limit,
                min_len,
                ATTEMPTS,
            );
            if new_match.len == 0 {
                cur += 1;
                continue;
            }

            if new_match.len > SUFFICIENT_LEN || new_match.len + cur >= LZ4_OPT_NUM {
                best_mlen = new_match.len;
                best_off = new_match.off;
                last_match_pos = cur + 1;
                immediate = true;
                break;
            }

            let base_litlen = opt[cur].litlen as usize;
            // Hoist `opt[cur].price` and `hc_literals_price(base_litlen)` out
            // of the 3-iter literals loop — both are loop-invariant.
            let lit_anchor_price = opt[cur]
                .price
                .saturating_sub(hc_literals_price(base_litlen));
            for litlen in 1..MINMATCH {
                let pos = cur + litlen;
                let price = lit_anchor_price + hc_literals_price(base_litlen + litlen);
                if price < opt[pos].price {
                    opt[pos] = HcOptimal {
                        price,
                        off: 0,
                        mlen: 1,
                        litlen: (base_litlen + litlen) as u32,
                    };
                }
            }

            let match_len = new_match.len.min(LZ4_OPT_NUM - cur - 1);
            // Hoist the loop-invariant `opt[cur].mlen == 1` decision out of
            // the ml loop. `base_ll` and `base_price` don't depend on ml, so
            // computing them once instead of on every inner iteration cuts
            // both the cache pressure on `opt[cur]` and the cmov/branch
            // overhead. Mirrors upstream's structure where `ll` and the
            // prefix lookup are read once before the price loop.
            let (base_ll, base_price) = if opt[cur].mlen == 1 {
                let ll = opt[cur].litlen as usize;
                let prefix = if cur > ll { opt[cur - ll].price } else { 0 };
                (ll, prefix)
            } else {
                (0usize, opt[cur].price)
            };
            let new_off_u32 = new_match.off as u32;
            let base_ll_u32 = base_ll as u32;
            let dec_speed_adj = u32::from(FAVOR_DEC_SPEED);
            // Hoist `hc_sequence_price`'s literals-dependent portion out of
            // the loop. Only the match-length extension term needs to be
            // recomputed per iteration, and only for `ml >= 19` (the common
            // short-match case skips this entirely).
            let base_seq_price = base_price + 3 + hc_literals_price(base_ll);
            // Split the inner ml loop. `last_match_pos` only changes when
            // `ml == match_len` in the LAST iteration, so for ml in
            // MINMATCH..match_len it is invariant — let the compiler see
            // that by lifting the `last_match_pos + 3` threshold out of the
            // body and removing the `ml == match_len` branch from the hot
            // loop entirely.
            let lmp_thresh = last_match_pos + 3;
            for ml in MINMATCH..match_len {
                let pos = cur + ml;
                let mut price = base_seq_price;
                if ml >= 15 + MINMATCH {
                    price += 1 + ((ml - (15 + MINMATCH)) / 255) as u32;
                }
                // Lift the `opt[pos].price` read out of the unconditional
                // path. When `pos > lmp_thresh` we always write, so the
                // existing price doesn't matter — and skipping the read
                // saves one cache hit per iteration in the typical case
                // (most ml iters land past the threshold for HC10/11).
                let do_write = if pos > lmp_thresh {
                    true
                } else {
                    let acceptable_price = opt[pos].price.saturating_sub(dec_speed_adj);
                    price <= acceptable_price
                };
                if do_write {
                    opt[pos] = HcOptimal {
                        price,
                        off: new_off_u32,
                        mlen: ml as u32,
                        litlen: base_ll_u32,
                    };
                }
            }
            // Handle the final iteration (ml == match_len) which also
            // potentially updates `last_match_pos`.
            if match_len >= MINMATCH {
                let ml = match_len;
                let pos = cur + ml;
                let mut price = base_seq_price;
                if ml >= 15 + MINMATCH {
                    price += 1 + ((ml - (15 + MINMATCH)) / 255) as u32;
                }
                let do_write = if pos > last_match_pos + 3 {
                    true
                } else {
                    let acceptable_price = opt[pos].price.saturating_sub(dec_speed_adj);
                    price <= acceptable_price
                };
                if do_write {
                    if last_match_pos < pos {
                        last_match_pos = pos;
                    }
                    opt[pos] = HcOptimal {
                        price,
                        off: new_off_u32,
                        mlen: ml as u32,
                        litlen: base_ll_u32,
                    };
                }
            }

            for add_lit in 1..=3 {
                let pos = last_match_pos + add_lit;
                opt[pos] = HcOptimal {
                    price: opt[last_match_pos].price + hc_literals_price(add_lit),
                    off: 0,
                    mlen: 1,
                    litlen: add_lit as u32,
                };
            }
            cur += 1;
        }

        if !immediate {
            best_mlen = opt[last_match_pos].mlen as usize;
            best_off = opt[last_match_pos].off as usize;
            cur = last_match_pos.saturating_sub(best_mlen);
        }

        let mut candidate_pos = cur;
        let mut selected_match_length = best_mlen as u32;
        let mut selected_offset = best_off as u32;
        loop {
            let next_match_length = opt[candidate_pos].mlen;
            let next_offset = opt[candidate_pos].off;
            opt[candidate_pos].mlen = selected_match_length;
            opt[candidate_pos].off = selected_offset;
            selected_match_length = next_match_length;
            selected_offset = next_offset;
            if next_match_length as usize > candidate_pos {
                break;
            }
            candidate_pos -= next_match_length as usize;
        }

        let mut rpos = 0usize;
        while rpos < last_match_pos {
            let ml = opt[rpos].mlen as usize;
            let offset = opt[rpos].off as usize;
            if ml == 1 {
                ip += 1;
                rpos += 1;
                continue;
            }
            rpos += ml;
            hc_encode!(full, dst, fill, anchor, ip, ml, offset, op, overflow, 'main);
        }
        // Track how much of opt[] we wrote to so the next iteration's
        // partial fill knows what to reset. The largest-index write is
        // the trailing `add_lit` loop at `last_match_pos + 3`.
        prev_max_touched = last_match_pos + 3;
    }

    if let Some((ml, off)) = overflow {
        hc_fill_last_sequence(full, dst, &mut anchor, &mut ip, &mut op, ml, off)?;
    }
    hc_last_literals(full, dst, base, anchor, op, fill)
}

/// Compress a single frame-format block under the given preferences. Selects
/// HC (with or without dictionary) when `prefs.compression_level` is at least
/// the frame HC minimum, and the fast LZ4 block compressor otherwise. Used by
/// the frame-format encoder.
fn compress_frame_block(inner: &mut CompressionCtx, src: &[u8], dst: &mut [u8]) -> Option<usize> {
    let prefs = inner.prefs;
    // Independent blocks reset before compression. Only a CDict is reattached.
    let dict = if prefs.block_independent && inner.external_dictionary {
        &[][..]
    } else {
        &inner.dictionary
    };
    if prefs.compression_level == 2 && (!prefs.block_independent || inner.hc_cdict.is_some()) {
        if prefs.block_independent {
            inner.mid = None;
        }
        let table = inner.mid.get_or_insert_with(|| {
            let mut table = MidTables::new();
            if inner.hc_cdict.is_none() {
                fill_lz4mid_dict_table(&mut table, dict, dict.len());
            }
            Box::new(table)
        });
        let full = [dict, src].concat();
        let prefix = dict.len().saturating_sub(inner.prefix_len);
        table.rebase(dict.len(), full.len());
        let result = compress_mid_table(
            &full,
            dst,
            dict.len(),
            prefix,
            false,
            table,
            inner.hc_cdict.as_ref(),
        );
        return result.map(|(n, _)| n);
    }
    if prefs.compression_level >= LZ4HC_CLEVEL_MIN {
        let import = inner.prefix_len == 0 && src.len() > 4096;
        if import && !prefs.block_independent {
            inner.hc_cdict = None;
        }
        return compress_block_hc_with_dict_generic(
            HcPrefix {
                len: inner.prefix_len,
                attached: if import {
                    None
                } else {
                    inner.hc_cdict.as_ref()
                },
            },
            src,
            dst,
            dict,
            prefs.compression_level,
            prefs.favor_dec_speed,
            false,
        )
        .map(|(n, _)| n);
    }
    let acceleration = normalize_acceleration(1i32.saturating_sub(prefs.compression_level));
    if prefs.block_independent && dict.is_empty() {
        return compress_block(src, dst, acceleration);
    }
    let stream = inner.fast.get_or_insert_with(Box::default);
    if !dict.is_empty() && (prefs.block_independent || stream.current_offset == 0) {
        stream.load_dict(dict, !inner.external_dictionary);
    }
    compress_fast_continue_block(stream, src, dst, acceleration)
}

/// Clamp an HC compression level to `[1, LZ4HC_CLEVEL_MAX]`; non-positive
/// values map to `LZ4HC_CLEVEL_DEFAULT`. Mirrors upstream's `LZ4HC_CLEVEL_*`
/// validation in `LZ4HC_compress_generic_internal`.
fn normalize_hc_level(compression_level: c_int) -> c_int {
    if compression_level < 1 {
        LZ4HC_CLEVEL_DEFAULT
    } else {
        cmp::min(compression_level, LZ4HC_CLEVEL_MAX)
    }
}

/// Byte cost of a literals run of length `lit_len` in the LZ4 wire format.
/// Mirrors upstream `LZ4HC_literalsPrice` (lz4hc.c:1827): each literal byte
/// costs 1, plus one extra byte for entering the variable-length encoding at
/// `lit_len >= RUN_MASK` and one further byte per 255-byte chunk.
#[inline(always)]
fn hc_literals_price(lit_len: usize) -> u32 {
    let mut price = lit_len as u32;
    if lit_len >= 15 {
        price += 1 + ((lit_len - 15) / 255) as u32;
    }
    price
}

/// Byte cost of an encoded (literals, match) sequence. Mirrors upstream
/// `LZ4HC_sequencePrice` (lz4hc.c:1837): one token byte, two offset bytes,
/// the literals price, and any extension bytes for matches beyond
/// `ML_MASK + MINMATCH`.
#[inline(always)]
fn hc_sequence_price(lit_len: usize, match_len: usize) -> u32 {
    let mut price = 1 + 2 + hc_literals_price(lit_len);
    if match_len >= 15 + MINMATCH {
        price += 1 + ((match_len - (15 + MINMATCH)) / 255) as u32;
    }
    price
}

/// Append freshly-compressed input to the HC streaming dictionary, dropping
/// from the front so the retained tail never exceeds `LZ4_DISTANCE_MAX` —
/// matching upstream's sliding-window behavior in `LZ4_loadDictHC` /
/// `LZ4HC_setExternalDict`.
fn append_hc_dictionary(dictionary: &mut Vec<u8>, src: &[u8]) {
    dictionary.extend_from_slice(src);
    if dictionary.len() > LZ4_DISTANCE_MAX {
        let drop_len = dictionary.len() - LZ4_DISTANCE_MAX;
        dictionary.drain(..drop_len);
    }
}

/// Insert positions up to `ip` into the HC chain and return the best forward
/// match starting at `ip`. Mirrors upstream `LZ4HC_InsertAndFindBestMatch`
/// (lz4hc.c:1139): pins `iLowLimit == ip`, disables chain swapping, and
/// enables pattern analysis only when the search budget exceeds 128 (levels
/// 9+). Used by the plain HC hash-chain parser.
fn find_hc_match<const PATTERN_ANALYSIS: bool>(
    src: &[u8],
    table: &mut HcTables,
    ip: usize,
    match_limit: usize,
    max_attempts: usize,
) -> HcMatch {
    find_hc_wider_match::<PATTERN_ANALYSIS, false, false>(
        src,
        table,
        ip,
        ip,
        match_limit,
        MINMATCH - 1,
        max_attempts,
    )
}

/// Match-finder used by the HC optimal parser: returns the best forward match
/// at `ip` that strictly exceeds `min_len`, or `len == 0` if none was found.
/// Mirrors upstream `LZ4HC_FindLongerMatch` (lz4hc.c:1851): always enables
/// pattern analysis and chain-swap, and applies the `favorDecSpeed` shortcut
/// that clamps match lengths in the `(18, 36]` band down to 18.
#[inline(always)]
fn find_hc_longer_match<const FAVOR_DEC_SPEED: bool>(
    src: &[u8],
    table: &mut HcTables,
    ip: usize,
    match_limit: usize,
    min_len: usize,
    max_attempts: usize,
) -> HcMatch {
    let m = find_hc_wider_match::<true, true, FAVOR_DEC_SPEED>(
        src,
        table,
        ip,
        ip,
        match_limit,
        min_len,
        max_attempts,
    );
    if m.len <= min_len {
        HcMatch {
            start: ip,
            len: 0,
            off: 0,
        }
    } else {
        let len = if FAVOR_DEC_SPEED && m.len > 18 && m.len <= 36 {
            18
        } else {
            m.len
        };
        HcMatch { len, ..m }
    }
}

/// Core HC match finder. Mirrors upstream `LZ4HC_InsertAndGetWiderMatch`
/// (lz4hc.c:914+): walks the hash chain backwards from `ip` for up to
/// `max_attempts` steps, optionally allowing matches that start before `ip`
/// (i.e. `iLowLimit < ip`) so the parser can lengthen an earlier match. The
/// `flags` bitmask selects pattern analysis, chain swap, and the
/// `favorDecompressionSpeed` shortcut that skips matches with offset < 8.
#[inline(always)]
fn find_hc_wider_match<
    const PATTERN_ANALYSIS: bool,
    const CHAIN_SWAP: bool,
    const FAVOR_DEC_SPEED: bool,
>(
    src: &[u8],
    table: &mut HcTables,
    ip: usize,
    low_limit: usize,
    match_limit: usize,
    longest: usize,
    max_attempts: usize,
) -> HcMatch {
    table.insert_until(src, ip);
    if ip + MINMATCH > match_limit {
        return HcMatch {
            start: ip,
            len: 0,
            off: 0,
        };
    }

    let ip_log = HcTables::to_log(ip);
    // `ipIndex - LZ4_DISTANCE_MAX`, clamped at `HC_OFFSET`: below `HC_OFFSET`
    // means "before the start of valid data". Matches upstream's
    // `max(lowLimit, ipIndex - LZ4_DISTANCE_MAX)`.
    let lowest_log = cmp::max(HC_OFFSET, ip_log.wrapping_sub(LZ4_DISTANCE_MAX as u32));
    let mut candidate_log = table.hash[hash4_hc(src, ip)];
    let mut attempts = max_attempts;
    let mut best = HcMatch {
        start: ip,
        len: longest,
        off: 0,
    };
    let pattern = read_u32(&src[ip..]);
    let repeated_pattern = is_repeated_pattern(pattern);
    let mut src_pattern_len = 0usize;
    let mut match_chain_pos = 0usize;
    let src_ptr = src.as_ptr();
    let look_back = ip - low_limit;
    let prefix_base = table.base;
    // `HcTables::with_base` always allocates `LZ4_DISTANCE_MAX + 1` entries,
    // mirroring upstream's fixed-size `chainTable[LZ4HC_MAXD]`.
    let chain_ptr = table.chain.as_ptr();
    // Upstream loop condition is exactly this after the `+64 KiB` offset
    // trick: `while ((matchIndex >= lowestMatchIndex) && (nbAttempts > 0))`.
    // The `u16` delta chain + logical positions keep any wrap-around
    // impossible, so no extra `candidate < ip` or sentinel guards are needed.
    while candidate_log >= lowest_log && attempts > 0 {
        attempts -= 1;
        let candidate = HcTables::to_phys(candidate_log);
        let mut match_len = 0usize;
        // Combine the two `if !early_skip` blocks into a single guarded
        // region. With `#[inline(always)]` and `favor_dec_speed=false` (the
        // common HC10-12 case), the compiler will DCE the entire block
        // wrapper. Mirrors upstream's structure where the early-exit filter
        // and the 4-byte pattern compare share one guarded block.
        //
        // Bound checks `ref_end < src_len && cand_end < src_len` were
        // removed earlier — both are guaranteed by the loop preconditions
        // (`low_limit + best.len ≤ match_limit ≤ src_len - LAST_LITERALS`
        // and `candidate >= look_back`).
        let early_skip = FAVOR_DEC_SPEED && ip - candidate < 8;
        if !early_skip {
            let mut passes_filter = true;
            if best.len >= 1 && candidate >= look_back {
                let ref_end = low_limit + best.len;
                let cand_end = candidate - look_back + best.len;
                let a = read_u16_ptr(unsafe { src_ptr.add(ref_end - 1) });
                let b = read_u16_ptr(unsafe { src_ptr.add(cand_end - 1) });
                passes_filter = a == b;
            }
            if passes_filter && read_u32_ptr(unsafe { src_ptr.add(candidate) }) == pattern {
                let forward =
                    MINMATCH + count_match(src, ip + MINMATCH, candidate + MINMATCH, match_limit);
                // Without a dictionary this is what `count_back` does anyway.
                let back_limit = if prefix_base != 0 && candidate >= prefix_base {
                    low_limit.max(ip.saturating_sub(candidate - prefix_base))
                } else {
                    low_limit
                };
                let back = count_back(src, ip, candidate, back_limit);
                let len = forward + back;
                match_len = len;
                if len > best.len {
                    best = HcMatch {
                        start: ip - back,
                        len,
                        off: ip - candidate,
                    };
                }
            }
        }

        if CHAIN_SWAP && match_len == best.len && candidate + best.len <= ip {
            let mut distance_to_next: u32 = 1;
            let end = best.len.saturating_sub(MINMATCH - 1);
            let mut accel = 1usize << 4;
            let mut pos = 0usize;
            while pos < end {
                let probe = candidate + pos;
                // Chain stores deltas directly, mirroring upstream's
                // `DELTANEXTU16` return value. `0xFFFF` (init sentinel) is
                // strictly greater than anything useful, but it naturally
                // caps `distance_to_next`'s growth.
                let candidate_dist = unsafe { *chain_ptr.add(probe & LZ4_DISTANCE_MAX) } as u32;
                let step = accel >> 4;
                accel += 1;
                if candidate_dist > distance_to_next {
                    distance_to_next = candidate_dist;
                    match_chain_pos = pos;
                    accel = 1usize << 4;
                }
                pos += step;
            }
            if distance_to_next > 1 {
                candidate_log = candidate_log.wrapping_sub(distance_to_next);
                continue;
            }
        }

        let chain_probe = candidate + match_chain_pos;
        let dist_next_match = unsafe { *chain_ptr.add(chain_probe & LZ4_DISTANCE_MAX) } as u32;
        if PATTERN_ANALYSIS
            && dist_next_match == 1
            && repeated_pattern
            && candidate_log > lowest_log
            && match_chain_pos == 0
        {
            if src_pattern_len == 0 {
                src_pattern_len =
                    MINMATCH + count_pattern(src, ip + MINMATCH, match_limit, pattern);
            }
            let match_candidate = candidate - 1;
            // Upstream's `LZ4HC_protectDictEnd` guards the repeated-pattern
            // branch so a dict-area candidate that sits in the final 3 bytes
            // before the current prefix (i.e. would straddle the dict/prefix
            // boundary in ext-dict mode) is excluded. In our contiguous
            // buffer model this collapses to requiring
            // `match_candidate + 4 <= base` when the candidate is inside the
            // dict; candidates at or past `base` are always fine (upstream's
            // U32 wrap produces a value >= 3 in that case).
            let protect_dict_end = |pos: usize| pos >= prefix_base || pos + MINMATCH <= prefix_base;
            let lowest = HcTables::to_phys(lowest_log);
            if protect_dict_end(match_candidate)
                && match_candidate >= lowest
                && match_candidate + MINMATCH <= src.len()
                && read_u32_ptr(unsafe { src.as_ptr().add(match_candidate) }) == pattern
            {
                let forward =
                    MINMATCH + count_pattern(src, match_candidate + MINMATCH, match_limit, pattern);
                // Upstream reverse-counts the pattern back to either
                // `prefixPtr` or `dictStart` depending on whether the
                // candidate is in the current prefix or external dictionary,
                // and then clamps the returned length so
                // `matchCandidateIdx - backLength >= lowestMatchIndex`. Our
                // contiguous-buffer model combines both bounds into the
                // single `0` floor for `reverseCountPattern`, so we just
                // apply the distance-based clamp afterwards.
                let back_raw = reverse_count_pattern(src, match_candidate, 0, pattern);
                let back = cmp::min(back_raw, match_candidate.saturating_sub(lowest));
                let current_segment_len = back + forward;
                let adjusted_to_segment_end =
                    current_segment_len >= src_pattern_len && forward <= src_pattern_len;
                // Either way `next_candidate <= match_candidate < candidate`,
                // and not below `lowest`, because `back` is clamped to it.
                let next_candidate = if adjusted_to_segment_end {
                    match_candidate + forward - src_pattern_len
                } else {
                    match_candidate - back
                };
                if !protect_dict_end(next_candidate) {
                    // Only possible when the segment started in the prefix.
                    candidate_log = HcTables::to_log(prefix_base);
                    continue;
                }
                candidate_log = HcTables::to_log(next_candidate);
                if !adjusted_to_segment_end && low_limit == ip {
                    let max_len = cmp::min(current_segment_len, src_pattern_len);
                    if max_len > best.len {
                        best = HcMatch {
                            start: ip,
                            len: max_len,
                            off: ip - next_candidate,
                        };
                    }
                    let dist = unsafe { *chain_ptr.add(next_candidate & LZ4_DISTANCE_MAX) };
                    candidate_log = candidate_log.wrapping_sub(dist as u32);
                }
                continue;
            }
        }

        // `candidate_log -= dist_next_match` can't wrap below `HC_OFFSET`
        // because `candidate_log >= lowest_log >= HC_OFFSET` (≥ 65536) and
        // `dist_next_match <= 65535`. If it drops below `lowest_log` the
        // outer loop condition exits on the next turn.
        candidate_log = candidate_log.wrapping_sub(dist_next_match);
    }

    // A separate dictionary uses only the attempts left after searching
    // the local chain. Its matches stop at the dictionary boundary.
    if let Some(dict) = table.attached {
        let dropped = dict.base.saturating_sub(prefix_base);
        let mut pos = HcTables::to_phys(dict.hash[hash4_hc(src, ip)]);
        while attempts > 0 && pos >= dropped && pos < dict.base {
            let candidate = pos - dropped;
            if ip - candidate > LZ4_DISTANCE_MAX {
                break;
            }
            let limit = match_limit.min(ip + prefix_base - candidate);
            let forward = count_match(src, ip, candidate, limit);
            if forward >= MINMATCH {
                let back = count_back(src, ip, candidate, low_limit);
                if forward + back > best.len {
                    best = HcMatch {
                        start: ip - back,
                        len: forward + back,
                        off: ip - candidate,
                    };
                }
            }
            pos = dict.previous(pos);
            attempts -= 1;
        }
    }
    best
}

/// Returns `true` if `pattern` (a 4-byte sample) is a repetition of a 1- or
/// 2-byte unit. Used by the HC parser to gate the pattern-analysis fast path,
/// matching upstream's `LZ4HC_countPattern` precondition that the pattern is
/// a length-1, length-2, or length-4 repeat (but not length-3).
#[inline(always)]
fn is_repeated_pattern(pattern: u32) -> bool {
    (pattern & 0xffff) == (pattern >> 16) && (pattern & 0xff) == (pattern >> 24)
}

/// Forward-count bytes in `src` starting at `pos` that continue a repeated
/// pattern. Mirrors upstream `LZ4HC_countPattern` (lz4hc.c:851): `pattern`
/// must be a length-1, length-2, or length-4 repeat. Returns the number of
/// matching bytes (capped at `limit - pos`).
#[inline]
fn count_pattern(src: &[u8], mut pos: usize, limit: usize, pattern: u32) -> usize {
    let byte = pattern as u8;
    let start = pos;
    while pos < limit && src[pos] == byte {
        pos += 1;
    }
    pos - start
}

/// Backward-count bytes preceding `pos` that continue a repeated pattern.
/// Mirrors upstream `LZ4HC_reverseCountPattern` (lz4hc.c:884): `pattern` must
/// be a length-1, length-2, or length-4 repeat, read using natural platform
/// endianness. The bulk loop reads 4 bytes at a time, which is correct for
/// length-4 repeats (e.g. `0xAABBCCDD`) where a per-byte walk would miss
/// matches that align on 4-byte boundaries.
fn reverse_count_pattern(src: &[u8], mut pos: usize, low_limit: usize, pattern: u32) -> usize {
    let start = pos;
    // Upstream takes `(BYTE*)(&pattern) + 3` then walks down — i.e. the byte
    // at the highest memory address of the u32, regardless of host endianness.
    // `to_ne_bytes()` preserves that memory order.
    let pattern_bytes = pattern.to_ne_bytes();
    while pos >= low_limit + 4 {
        let prev = read_u32_ptr(unsafe { src.as_ptr().add(pos - 4) });
        if prev != pattern {
            break;
        }
        pos -= 4;
    }
    let mut tail_idx = 3usize;
    while pos > low_limit {
        if src[pos - 1] != pattern_bytes[tail_idx] {
            break;
        }
        pos -= 1;
        if tail_idx == 0 {
            break;
        }
        tail_idx -= 1;
    }
    start - pos
}

/// Count the number of bytes matching immediately *before* `ip` and
/// `candidate`. Mirrors upstream `LZ4HC_countBack` (lz4hc.c:202) but returns a
/// positive count rather than the negative offset upstream produces. The
/// 8-byte SWAR step uses `leading_zeros / 8` to locate the first differing
/// byte from the high end of the loaded word.
#[inline(always)]
fn count_back(src: &[u8], ip: usize, candidate: usize, low_limit: usize) -> usize {
    let mut back = 0usize;
    let max_back = cmp::min(ip - low_limit, candidate);
    let src_ptr = src.as_ptr();
    unsafe {
        while back + 8 <= max_back {
            let a = read_u64_ptr(src_ptr.add(ip - back - 8));
            let b = read_u64_ptr(src_ptr.add(candidate - back - 8));
            let diff = a ^ b;
            if diff == 0 {
                back += 8;
            } else {
                back += diff.leading_zeros() as usize / 8;
                return back;
            }
        }
        while back < max_back && *src_ptr.add(ip - back - 1) == *src_ptr.add(candidate - back - 1) {
            back += 1;
        }
    }
    back
}

/// Count the number of bytes matching forward from `ip` and `match_pos`,
/// stopping at `limit`. Mirrors upstream `LZ4_count` (lz4.c:676): the bulk
/// loop reads 8 bytes at a time and locates the first differing byte via
/// `trailing_zeros / 8`, then a tail walk handles the final 0-7 bytes.
#[inline(always)]
fn count_match(src: &[u8], mut ip: usize, mut match_pos: usize, limit: usize) -> usize {
    let start = ip;
    let src_ptr = src.as_ptr();
    unsafe {
        while ip + 8 <= limit {
            let diff = read_u64_ptr(src_ptr.add(ip)) ^ read_u64_ptr(src_ptr.add(match_pos));
            if diff != 0 {
                return ip - start + (diff.trailing_zeros() as usize / 8);
            }
            ip += 8;
            match_pos += 8;
        }
        while ip < limit && *src_ptr.add(ip) == *src_ptr.add(match_pos) {
            ip += 1;
            match_pos += 1;
        }
    }
    ip - start
}

/// Emit one (literals, offset, match-length) sequence into `dst`. Mirrors
/// upstream `LZ4HC_encodeSequence` (lz4hc.c:292): writes the token byte, any
/// literal-length extension bytes, the literal payload, the 16-bit little-
/// endian offset, and any match-length extension bytes. Returns the new write
/// cursor, or `None` if the sequence would overflow `dst`.
#[inline(always)]
fn encode_sequence(
    src: &[u8],
    dst: &mut [u8],
    anchor: usize,
    ip: usize,
    match_len: usize,
    offset: usize,
    mut op: usize,
) -> Option<usize> {
    if offset == 0 || offset > LZ4_DISTANCE_MAX {
        return None;
    }
    let lit_len = ip - anchor;
    let token_pos = op;
    if op >= dst.len() {
        return None;
    }
    op += 1;
    op = emit_len(dst, op, lit_len, 15)?;
    if op + lit_len + 2 > dst.len() {
        return None;
    }
    dst[op..op + lit_len].copy_from_slice(&src[anchor..ip]);
    op += lit_len;
    dst[op..op + 2].copy_from_slice(&(offset as u16).to_le_bytes());
    op += 2;

    let ml_code = match_len - MINMATCH;
    dst[token_pos] = ((cmp::min(lit_len, 15) as u8) << 4) | cmp::min(ml_code, 15) as u8;
    emit_len(dst, op, ml_code, 15)
}

/// Emit one HC sequence, mirroring the call sites of upstream
/// `LZ4HC_encodeSequence()`. In `fillOutput` mode (`$fill`) upstream's output
/// checks (with `oend` lowered by `LASTLITERALS`) are applied first; on
/// failure the pending `(matchLength, offset)` is stored in `$overflow` and
/// control breaks out of `$label` to the `_dest_overflow` handling. In
/// `limitedOutput` mode an overflow aborts the compression (`None`).
macro_rules! hc_encode {
    ($full:expr, $dst:expr, $fill:expr, $anchor:ident, $ip:ident, $ml:expr, $off:expr, $op:ident, $overflow:ident, $label:lifetime) => {{
        let ml = $ml;
        let off = $off;
        if $fill && hc_fill_overflows($op, $ip - $anchor, ml, $dst.len()) {
            $overflow = Some((ml, off));
            break $label;
        }
        $op = encode_sequence($full, $dst, $anchor, $ip, ml, off, $op)?;
        $ip += ml;
        $anchor = $ip;
    }};
}
use hc_encode;

/// Upstream `LZ4HC_encodeSequence()` output-limit checks under `fillOutput`
/// (where `oend = dst + capacity - LASTLITERALS`). Returns `true` when the
/// sequence must be handled by `_dest_overflow`.
#[inline(always)]
fn hc_fill_overflows(op: usize, lit_len: usize, match_len: usize, capacity: usize) -> bool {
    // `op` below is upstream's `op` after the token byte has been reserved.
    let op = op + 1;
    if op + lit_len / 255 + lit_len + (2 + 1 + LAST_LITERALS) + LAST_LITERALS > capacity {
        return true;
    }
    let ll_ext = if lit_len >= 15 {
        1 + (lit_len - 15) / 255
    } else {
        0
    };
    let op = op + ll_ext + lit_len + 2;
    op + (match_len - MINMATCH) / 255 + (1 + LAST_LITERALS) + LAST_LITERALS > capacity
}

/// `_dest_overflow` handling shared by upstream `LZ4MID_compress`,
/// `LZ4HC_compress_hashChain` and `LZ4HC_compress_optimal` under
/// `fillOutput`: if the pending literals still fit, encode a last sequence
/// with a match length truncated to the remaining room (when that leaves a
/// valid block end), then fall through to the last literals.
fn hc_fill_last_sequence(
    full: &[u8],
    dst: &mut [u8],
    anchor: &mut usize,
    ip: &mut usize,
    op: &mut usize,
    mut match_len: usize,
    offset: usize,
) -> Option<()> {
    let capacity = dst.len() as isize;
    let oend = capacity - LAST_LITERALS as isize;
    let ll = *ip - *anchor;
    let ll_addbytes = (ll + 240) / 255;
    let ll_total_cost = (1 + ll_addbytes + ll) as isize;
    let max_lit_pos = oend - 3;
    let o = *op as isize;
    if o + ll_total_cost <= max_lit_pos {
        let bytes_left_for_ml = (max_lit_pos - (o + ll_total_cost)) as usize;
        let max_ml_size = MINMATCH + (15 - 1) + bytes_left_for_ml * 255;
        if match_len > max_ml_size {
            match_len = max_ml_size;
        }
        if capacity - (o + ll_total_cost + 2) - 1 + match_len as isize >= MFLIMIT as isize {
            *op = encode_sequence(full, dst, *anchor, *ip, match_len, offset, *op)?;
            *ip += match_len;
            *anchor = *ip;
        }
    }
    Some(())
}

/// Upstream HC `_last_literals` block (`LZ4MID_compress`,
/// `LZ4HC_compress_hashChain`, `LZ4HC_compress_optimal`). Under
/// `limitedOutput` (`fill == false`) a run that does not fit fails; under
/// `fillOutput` the run is shortened to fill `dst`. Returns
/// `(written, consumed)` with `consumed` relative to `base`.
fn hc_last_literals(
    full: &[u8],
    dst: &mut [u8],
    base: usize,
    anchor: usize,
    mut op: usize,
    fill: bool,
) -> Option<(usize, usize)> {
    let mut last_run = full.len() - anchor;
    let ll_add = (last_run + 255 - 15) / 255;
    let total = 1 + ll_add + last_run;
    if op + total > dst.len() {
        if !fill {
            return None;
        }
        last_run = dst.len().checked_sub(op + 1)?;
        let ll_add = (last_run + 256 - 15) / 256;
        last_run -= ll_add;
    }
    if last_run >= 15 {
        let mut acc = last_run - 15;
        dst[op] = 15 << 4;
        op += 1;
        while acc >= 255 {
            dst[op] = 255;
            op += 1;
            acc -= 255;
        }
        dst[op] = acc as u8;
        op += 1;
    } else {
        dst[op] = (last_run as u8) << 4;
        op += 1;
    }
    dst[op..op + last_run].copy_from_slice(&full[anchor..anchor + last_run]);
    op += last_run;
    Some((op, anchor + last_run - base))
}

/// Emit the trailing literals run (token + variable-length literal-length
/// extension + payload) that terminates an LZ4 block. Mirrors upstream's
/// `_last_literals` exit block (lz4.c:1298+) under the `notLimited` directive.
/// Returns the final output cursor, or `None` if `dst` cannot fit the run.
fn emit_last_literals(src: &[u8], dst: &mut [u8], anchor: usize, mut op: usize) -> Option<usize> {
    let lit_len = src.len() - anchor;
    if op >= dst.len() {
        return None;
    }
    let token_pos = op;
    op += 1;
    dst[token_pos] = (cmp::min(lit_len, 15) as u8) << 4;
    op = emit_len(dst, op, lit_len, 15)?;
    if op + lit_len > dst.len() {
        return None;
    }
    dst[op..op + lit_len].copy_from_slice(&src[anchor..]);
    Some(op + lit_len)
}

/// Variant of `emit_last_literals` that accounts for a `base` offset inside
/// `full` (i.e. `full[..base]` is dictionary history that should not appear in
/// the literal payload). Used by the dict-aware compressors so the trailing
/// literals are read from the prefix-relative range, mirroring upstream's
/// pointer arithmetic when `dictDirective != noDict`.
fn emit_last_literals_with_base(
    full: &[u8],
    dst: &mut [u8],
    base: usize,
    anchor: usize,
    mut op: usize,
) -> Option<usize> {
    if anchor < base || anchor > full.len() {
        return None;
    }
    let lit_len = full.len() - anchor;
    if op >= dst.len() {
        return None;
    }
    let token_pos = op;
    op += 1;
    dst[token_pos] = (cmp::min(lit_len, 15) as u8) << 4;
    op = emit_len(dst, op, lit_len, 15)?;
    if op + lit_len > dst.len() {
        return None;
    }
    let literal_start = anchor - base;
    dst[op..op + lit_len]
        .copy_from_slice(&full[base + literal_start..base + literal_start + lit_len]);
    Some(op + lit_len)
}

/// Emit the variable-length extension bytes for a literals or match-length
/// run, mirroring the inline encoding upstream uses inside
/// `LZ4HC_encodeSequence` and `LZ4_compress_generic_validated`: while
/// `len >= base`, write `0xFF` bytes for each 255 chunk and then the residue
/// `(len - base) % 255`. `base` is the inline-token cap (`RUN_MASK = 15`).
fn emit_len(dst: &mut [u8], mut op: usize, len: usize, base: usize) -> Option<usize> {
    if len >= base {
        let mut extra = len - base;
        while extra >= 255 {
            if op >= dst.len() {
                return None;
            }
            dst[op] = 255;
            op += 1;
            extra -= 255;
        }
        if op >= dst.len() {
            return None;
        }
        dst[op] = extra as u8;
        op += 1;
    }
    Some(op)
}

// Mirrors upstream `FASTLOOP_SAFE_DISTANCE` (lz4.c:249). The fast decode loop
// requires this much headroom in both directions so it can wild-copy 32 bytes
// past the current cursor without checking on every token.
const FASTLOOP_SAFE_DISTANCE: usize = 64;
const DEC_ML_BITS: usize = 4;
const DEC_ML_MASK: usize = (1 << DEC_ML_BITS) - 1;
const DEC_RUN_MASK: usize = (1 << (8 - DEC_ML_BITS)) - 1;
const WILDCOPYLENGTH: usize = 8;
const MATCH_SAFEGUARD_DISTANCE: usize = 2 * WILDCOPYLENGTH - MINMATCH;
// Mirrors upstream `inc32table` / `dec64table` (lz4.c:475-476).
const INC32TABLE: [usize; 8] = [0, 1, 2, 1, 0, 4, 4, 4];
const DEC64TABLE: [isize; 8] = [0, 0, 0, -1, -4, 1, 2, 3];

/// Wild copy 32 bytes at a time, advancing past `dst_end`. Caller must ensure
/// the destination buffer has at least 32 bytes of room past `dst_end`, that
/// `src_ptr..` has at least `dst_end - dst_ptr` bytes, and that source and
/// destination either don't overlap or have an offset of at least 16.
///
/// Mirrors upstream `LZ4_wildCopy32` (lz4.c:518).
#[inline(always)]
unsafe fn wild_copy_32(mut dst_ptr: *mut u8, mut src_ptr: *const u8, dst_end: *mut u8) {
    loop {
        ptr::copy_nonoverlapping(src_ptr, dst_ptr, 16);
        ptr::copy_nonoverlapping(src_ptr.add(16), dst_ptr.add(16), 16);
        dst_ptr = dst_ptr.add(32);
        src_ptr = src_ptr.add(32);
        if dst_ptr >= dst_end {
            break;
        }
    }
}

/// Wild copy 8 bytes at a time; may write up to 7 bytes past `dst_end`.
/// Source and destination must be at least 8 bytes apart.
///
/// Mirrors upstream `LZ4_wildCopy8` (lz4.c:456).
#[inline(always)]
unsafe fn wild_copy_8(mut dst_ptr: *mut u8, mut src_ptr: *const u8, dst_end: *mut u8) {
    loop {
        ptr::copy_nonoverlapping(src_ptr, dst_ptr, 8);
        dst_ptr = dst_ptr.add(8);
        src_ptr = src_ptr.add(8);
        if dst_ptr >= dst_end {
            break;
        }
    }
}

/// Overlapping match copy for `offset < 8` (and `8..16`), writing whole
/// 8-byte stripes up to (and possibly past) `dst_end`.
///
/// Mirrors upstream `LZ4_memcpy_using_offset_base` (lz4.c:492).
#[inline(always)]
unsafe fn memcpy_using_offset_base(
    mut dst_ptr: *mut u8,
    mut src_ptr: *const u8,
    dst_end: *mut u8,
    offset: usize,
) {
    if offset < 8 {
        ptr::write_unaligned(dst_ptr as *mut u32, 0);
        *dst_ptr = *src_ptr;
        *dst_ptr.add(1) = *src_ptr.add(1);
        *dst_ptr.add(2) = *src_ptr.add(2);
        *dst_ptr.add(3) = *src_ptr.add(3);
        src_ptr = src_ptr.add(INC32TABLE[offset]);
        ptr::copy_nonoverlapping(src_ptr, dst_ptr.add(4), 4);
        src_ptr = src_ptr.offset(-DEC64TABLE[offset]);
        dst_ptr = dst_ptr.add(8);
    } else {
        ptr::copy_nonoverlapping(src_ptr, dst_ptr, 8);
        dst_ptr = dst_ptr.add(8);
        src_ptr = src_ptr.add(8);
    }
    wild_copy_8(dst_ptr, src_ptr, dst_end);
}

/// Matches longer than this are copied by `copy_long_match`.
const LONG_MATCH: usize = 64;

/// Copy exactly `length` match bytes, doubling the repeated part each step.
///
/// Upstream copies long overlapping matches in 8-byte stripes. The bytes are
/// the same, but this is several times faster on long runs.
///
/// # Safety
/// `offset` must not be 0, `dst - offset .. dst` must be readable and
/// `dst[..length]` writable, in one allocation.
#[inline(never)]
unsafe fn copy_long_match(dst: *mut u8, offset: usize, length: usize) {
    let src = dst.sub(offset);
    let mut done = 0;
    while done < length {
        let n = cmp::min(offset + done, length - done);
        ptr::copy_nonoverlapping(src, dst.add(done), n);
        done += n;
    }
}

/// Match copy for `offset < 16` in the fast decode loop.
///
/// Mirrors upstream `LZ4_memcpy_using_offset` (lz4.c:531), apart from the
/// long-match shortcut.
#[inline(always)]
unsafe fn memcpy_using_offset(
    mut dst_ptr: *mut u8,
    src_ptr: *const u8,
    dst_end: *mut u8,
    offset: usize,
) {
    let length = dst_end.offset_from(dst_ptr) as usize;
    if length > LONG_MATCH && offset != 0 {
        return copy_long_match(dst_ptr, offset, length);
    }
    let v: [u8; 8] = match offset {
        1 => [*src_ptr; 8],
        2 => {
            let a = *src_ptr;
            let b = *src_ptr.add(1);
            [a, b, a, b, a, b, a, b]
        }
        4 => {
            let mut v = [0u8; 8];
            ptr::copy_nonoverlapping(src_ptr, v.as_mut_ptr(), 4);
            ptr::copy_nonoverlapping(src_ptr, v.as_mut_ptr().add(4), 4);
            v
        }
        _ => {
            memcpy_using_offset_base(dst_ptr, src_ptr, dst_end, offset);
            return;
        }
    };
    ptr::copy_nonoverlapping(v.as_ptr(), dst_ptr, 8);
    dst_ptr = dst_ptr.add(8);
    while dst_ptr < dst_end {
        ptr::copy_nonoverlapping(v.as_ptr(), dst_ptr, 8);
        dst_ptr = dst_ptr.add(8);
    }
}

#[inline(always)]
unsafe fn read_le16_dec(p: *const u8) -> usize {
    u16::from_le_bytes([*p, *p.add(1)]) as usize
}

/// Read the variable-length literal or match length extension. `ilimit` is
/// the input position after which, if the length is not decoded, the input is
/// necessarily corrupted (may be negative for tiny inputs).
///
/// Mirrors upstream `read_variable_length` (lz4.c:1975).
#[inline(always)]
unsafe fn read_variable_length(
    src: *const u8,
    ip: &mut usize,
    ilimit: isize,
    initial_check: bool,
) -> Option<usize> {
    if initial_check && (*ip as isize) >= ilimit {
        return None;
    }
    let mut s = *src.add(*ip) as usize;
    *ip += 1;
    let mut length = s;
    if (*ip as isize) > ilimit {
        return None;
    }
    if usize::BITS < 64 && length > usize::MAX / 2 {
        return None;
    }
    if s != 255 {
        return Some(length);
    }
    loop {
        s = *src.add(*ip) as usize;
        *ip += 1;
        length += s;
        if (*ip as isize) > ilimit {
            return None;
        }
        if usize::BITS < 64 && length > usize::MAX / 2 {
            return None;
        }
        if s != 255 {
            break;
        }
    }
    Some(length)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SafeEntry {
    /// Start of a new sequence (`while(1)` head of the safe loop).
    Top,
    /// `safe_literal_copy:` label.
    LiteralCopy,
    /// `_copy_match:` label (match length not yet extended).
    DecodeMatch,
    /// `safe_match_copy:` label (final match length known).
    MatchCopy,
}

/// Match copy whose source starts inside the external dictionary.
/// `back` is `lowPrefix - match` (> 0). Returns the new `op`.
///
/// Mirrors the `usingExtDict` branch of upstream `LZ4_decompress_generic`.
#[inline(always)]
unsafe fn copy_ext_dict_match(
    dst: *mut u8,
    mut op: usize,
    prefix_size: usize,
    dict_start: *const u8,
    dict_size: usize,
    back: usize,
    length: usize,
) -> usize {
    let dict_end = dict_start.add(dict_size);
    if length <= back {
        ptr::copy(dict_end.sub(back), dst.add(op), length);
        op + length
    } else {
        let copy_size = back;
        let rest_size = length - copy_size;
        ptr::copy(dict_end.sub(copy_size), dst.add(op), copy_size);
        op += copy_size;
        let low_prefix = dst.sub(prefix_size) as *const u8;
        if rest_size > op + prefix_size {
            let mut o = dst.add(op);
            let end = o.add(rest_size);
            let mut from = low_prefix;
            while o < end {
                *o = *from;
                o = o.add(1);
                from = from.add(1);
            }
        } else {
            ptr::copy_nonoverlapping(low_prefix, dst.add(op), rest_size);
        }
        op + rest_size
    }
}

/// Core block decoder, a translation of upstream `LZ4_decompress_generic`
/// (lz4.c:2019) with `LZ4_FAST_DEC_LOOP` enabled (the x86-64 default).
///
/// - `PARTIAL` mirrors `partialDecoding == partial_decode`.
/// - `EXT_DICT` mirrors `dict == usingExtDict`.
/// - `prefix_size` is `dst - lowPrefix`: the number of already-decoded bytes
///   immediately preceding `dst` that matches may reference (64 KiB for
///   `withPrefix64k`).
///
/// Returns the number of decoded bytes, or `-(consumed input) - 1` on error,
/// exactly like upstream. All memory accesses are derived from the `src`,
/// `dst` and `dict_start` raw pointers.
///
/// # Safety
/// `src[..src_size]` must be readable, `dst[..output_size]` writable,
/// `dst - prefix_size .. dst` readable, and `dict_start[..dict_size]`
/// readable when `EXT_DICT`.
#[inline(always)]
unsafe fn decompress_generic<const PARTIAL: bool, const EXT_DICT: bool>(
    src: *const u8,
    dst: *mut u8,
    src_size: usize,
    output_size: usize,
    prefix_size: usize,
    dict_start: *const u8,
    dict_size: usize,
) -> c_int {
    let iend = src_size;
    let oend = output_size;
    let mut ip = 0usize;
    let mut op = 0usize;
    // Offsets beyond `op + low_limit` point outside every buffer
    // (`match + dictSize < lowPrefix`).
    let low_limit = prefix_size + dict_size;

    macro_rules! output_error {
        () => {
            return (-(ip as isize) - 1) as c_int
        };
    }
    macro_rules! try_len {
        ($e:expr) => {
            match $e {
                Some(v) => v,
                None => output_error!(),
            }
        };
    }

    // Special cases.
    if output_size == 0 {
        if PARTIAL {
            return 0;
        }
        return if src_size == 1 && *src == 0 { 0 } else { -1 };
    }
    if src_size == 0 {
        return -1;
    }

    let mut token: usize = 0;
    let mut length: usize = 0;
    let mut offset: usize = 0;
    let mut entry = SafeEntry::Top;

    if oend >= FASTLOOP_SAFE_DISTANCE {
        // Fast loop: decode sequences as long as output < oend - FASTLOOP_SAFE_DISTANCE.
        loop {
            token = *src.add(ip) as usize;
            ip += 1;
            length = token >> DEC_ML_BITS;

            if length == DEC_RUN_MASK {
                let addl = try_len!(read_variable_length(
                    src,
                    &mut ip,
                    iend as isize - DEC_RUN_MASK as isize,
                    true
                ));
                length = try_len!(length.checked_add(addl));
                if op.saturating_add(length).saturating_add(32) > oend
                    || ip.saturating_add(length).saturating_add(32) > iend
                {
                    entry = SafeEntry::LiteralCopy;
                    break;
                }
                wild_copy_32(dst.add(op), src.add(ip), dst.add(op + length));
                ip += length;
                op += length;
            } else if ip + 17 <= iend {
                ptr::copy_nonoverlapping(src.add(ip), dst.add(op), 16);
                ip += length;
                op += length;
            } else {
                entry = SafeEntry::LiteralCopy;
                break;
            }

            offset = read_le16_dec(src.add(ip));
            ip += 2;

            length = token & DEC_ML_MASK;
            if length == DEC_ML_MASK {
                let addl = try_len!(read_variable_length(
                    src,
                    &mut ip,
                    iend as isize - LAST_LITERALS as isize + 1,
                    false
                ));
                length = try_len!(length.checked_add(addl + MINMATCH));
                if op.saturating_add(length) >= oend - FASTLOOP_SAFE_DISTANCE {
                    entry = SafeEntry::MatchCopy;
                    break;
                }
            } else {
                length += MINMATCH;
                if op + length >= oend - FASTLOOP_SAFE_DISTANCE {
                    entry = SafeEntry::MatchCopy;
                    break;
                }
                // Fastpath: skip wildcopy for short, non-overlapping matches.
                if offset >= 8 && offset <= op + prefix_size {
                    let m = dst.add(op).sub(offset) as *const u8;
                    let o = dst.add(op);
                    ptr::copy_nonoverlapping(m, o, 8);
                    ptr::copy_nonoverlapping(m.add(8), o.add(8), 8);
                    ptr::copy_nonoverlapping(m.add(16), o.add(16), 2);
                    op += length;
                    continue;
                }
            }

            if offset > op + low_limit {
                output_error!();
            }
            if EXT_DICT && offset > op + prefix_size {
                if op + length > oend - LAST_LITERALS {
                    if PARTIAL {
                        length = cmp::min(length, oend - op);
                    } else {
                        output_error!();
                    }
                }
                op = copy_ext_dict_match(
                    dst,
                    op,
                    prefix_size,
                    dict_start,
                    dict_size,
                    offset - op - prefix_size,
                    length,
                );
                continue;
            }

            // Copy match within block.
            let cpy = op + length;
            let m = dst.add(op).sub(offset) as *const u8;
            if offset < 16 {
                memcpy_using_offset(dst.add(op), m, dst.add(cpy), offset);
            } else {
                wild_copy_32(dst.add(op), m, dst.add(cpy));
            }
            op = cpy;
        }
    }

    // Safe loop: decode remaining sequences.
    loop {
        if entry == SafeEntry::Top {
            token = *src.add(ip) as usize;
            ip += 1;
            length = token >> DEC_ML_BITS;

            if length != DEC_RUN_MASK && ip + 16 < iend && op + 32 <= oend {
                // Two-stage shortcut: copy 16 literal bytes, then possibly 18 match bytes.
                ptr::copy_nonoverlapping(src.add(ip), dst.add(op), 16);
                op += length;
                ip += length;

                length = token & DEC_ML_MASK;
                offset = read_le16_dec(src.add(ip));
                ip += 2;

                if length != DEC_ML_MASK && offset >= 8 && offset <= op + prefix_size {
                    let m = dst.add(op).sub(offset) as *const u8;
                    let o = dst.add(op);
                    ptr::copy_nonoverlapping(m, o, 8);
                    ptr::copy_nonoverlapping(m.add(8), o.add(8), 8);
                    ptr::copy_nonoverlapping(m.add(16), o.add(16), 2);
                    op += length + MINMATCH;
                    continue;
                }
                entry = SafeEntry::DecodeMatch;
            } else {
                if length == DEC_RUN_MASK {
                    let addl = try_len!(read_variable_length(
                        src,
                        &mut ip,
                        iend as isize - DEC_RUN_MASK as isize,
                        true
                    ));
                    length = try_len!(length.checked_add(addl));
                }
                entry = SafeEntry::LiteralCopy;
            }
        }

        if entry == SafeEntry::LiteralCopy {
            let mut cpy = op.saturating_add(length);
            if cpy.saturating_add(MFLIMIT) > oend
                || ip
                    .saturating_add(length)
                    .saturating_add(2 + 1 + LAST_LITERALS)
                    > iend
            {
                if PARTIAL {
                    if ip.saturating_add(length) > iend {
                        length = iend - ip;
                        cpy = op + length;
                    }
                    if cpy > oend {
                        cpy = oend;
                        length = oend - op;
                    }
                } else if ip.saturating_add(length) != iend || cpy > oend {
                    output_error!();
                }
                ptr::copy(src.add(ip), dst.add(op), length);
                ip += length;
                op += length;
                if !PARTIAL || cpy == oend || ip + 2 >= iend {
                    break;
                }
            } else {
                wild_copy_8(dst.add(op), src.add(ip), dst.add(cpy));
                ip += length;
                op = cpy;
            }

            offset = read_le16_dec(src.add(ip));
            ip += 2;
            length = token & DEC_ML_MASK;
            entry = SafeEntry::DecodeMatch;
        }

        if entry == SafeEntry::DecodeMatch {
            if length == DEC_ML_MASK {
                let addl = try_len!(read_variable_length(
                    src,
                    &mut ip,
                    iend as isize - LAST_LITERALS as isize + 1,
                    false
                ));
                length = try_len!(length.checked_add(addl));
            }
            length += MINMATCH;
        }
        entry = SafeEntry::Top;

        // safe_match_copy:
        if offset > op.saturating_add(low_limit) {
            output_error!();
        }
        if EXT_DICT && offset > op + prefix_size {
            if op.saturating_add(length).saturating_add(LAST_LITERALS) > oend {
                if PARTIAL {
                    length = cmp::min(length, oend - op);
                } else {
                    output_error!();
                }
            }
            op = copy_ext_dict_match(
                dst,
                op,
                prefix_size,
                dict_start,
                dict_size,
                offset - op - prefix_size,
                length,
            );
            continue;
        }

        // Copy match within block.
        let cpy = op.saturating_add(length);
        if !PARTIAL && length > LONG_MATCH && offset != 0 {
            if cpy.saturating_add(LAST_LITERALS) > oend {
                // Last LASTLITERALS bytes must be literals (uncompressed).
                output_error!();
            }
            copy_long_match(dst.add(op), offset, length);
            op = cpy;
            continue;
        }
        let mut m = dst.add(op).sub(offset) as *const u8;

        if PARTIAL && cpy.saturating_add(MATCH_SAFEGUARD_DISTANCE) > oend {
            let mlen = cmp::min(length, oend - op);
            let copy_end = op + mlen;
            if mlen > offset {
                let mut o = dst.add(op);
                let end = dst.add(copy_end);
                while o < end {
                    *o = *m;
                    o = o.add(1);
                    m = m.add(1);
                }
            } else {
                ptr::copy_nonoverlapping(m, dst.add(op), mlen);
            }
            op = copy_end;
            if op == oend {
                break;
            }
            continue;
        }

        let mut o = dst.add(op);
        if offset < 8 {
            ptr::write_unaligned(o as *mut u32, 0);
            *o = *m;
            *o.add(1) = *m.add(1);
            *o.add(2) = *m.add(2);
            *o.add(3) = *m.add(3);
            m = m.add(INC32TABLE[offset]);
            ptr::copy_nonoverlapping(m, o.add(4), 4);
            m = m.offset(-DEC64TABLE[offset]);
        } else {
            ptr::copy_nonoverlapping(m, o, 8);
            m = m.add(8);
        }
        o = o.add(8);

        if cpy.saturating_add(MATCH_SAFEGUARD_DISTANCE) > oend {
            if cpy.saturating_add(LAST_LITERALS) > oend {
                // Last LASTLITERALS bytes must be literals (uncompressed).
                output_error!();
            }
            let o_copy_limit = dst.add(oend - (WILDCOPYLENGTH - 1));
            if o < o_copy_limit {
                wild_copy_8(o, m, o_copy_limit);
                m = m.add(o_copy_limit.offset_from(o) as usize);
                o = o_copy_limit;
            }
            let cpy_ptr = dst.add(cpy);
            while o < cpy_ptr {
                *o = *m;
                o = o.add(1);
                m = m.add(1);
            }
        } else {
            ptr::copy_nonoverlapping(m, o, 8);
            if length > 16 {
                wild_copy_8(o.add(8), m.add(8), dst.add(cpy));
            }
        }
        op = cpy;
    }

    op as c_int
}

/// Read a long length extension without any input bound.
///
/// Mirrors upstream `read_long_length_no_check` (lz4.c:1848).
#[inline(always)]
unsafe fn read_long_length_no_check(src: *const u8, ip: &mut usize) -> usize {
    let mut l = 0usize;
    loop {
        let b = *src.add(*ip) as usize;
        *ip += 1;
        l = l.wrapping_add(b);
        if b != 255 {
            break;
        }
    }
    l
}

/// Core decoder for the deprecated `LZ4_decompress_fast*()` entry points.
/// Presumes well-formed input of unknown size; decodes exactly
/// `decompressed_size` bytes. Returns the number of input bytes read, or -1.
///
/// Mirrors upstream `LZ4_decompress_unsafe_generic` (lz4.c:1866).
///
/// # Safety
/// Input must be readable as far as the stream says; `dst[..decompressed_size]`
/// writable; `dst - prefix_size .. dst` and `dict_start[..dict_size]` readable.
unsafe fn decompress_unsafe_generic(
    istart: *const u8,
    ostart: *mut u8,
    decompressed_size: usize,
    prefix_size: usize,
    dict_start: *const u8,
    dict_size: usize,
) -> c_int {
    let mut ip = 0usize;
    let mut op = 0usize;
    let oend = decompressed_size;

    loop {
        let token = *istart.add(ip) as usize;
        ip += 1;

        // Literals.
        let mut ll = token >> DEC_ML_BITS;
        if ll == 15 {
            ll = ll.wrapping_add(read_long_length_no_check(istart, &mut ip));
        }
        if oend - op < ll {
            return -1;
        }
        ptr::copy(istart.add(ip), ostart.add(op), ll);
        op += ll;
        ip += ll;
        if oend - op < MFLIMIT {
            if op == oend {
                break;
            }
            return -1;
        }

        // Match.
        let mut ml = token & 15;
        let offset = read_le16_dec(istart.add(ip));
        ip += 2;
        if ml == 15 {
            ml = ml.wrapping_add(read_long_length_no_check(istart, &mut ip));
        }
        ml = ml.wrapping_add(MINMATCH);
        if oend - op < ml {
            return -1;
        }

        let prefix_dist = op + prefix_size;
        if offset > prefix_dist + dict_size {
            return -1;
        }
        let match_ptr: *const u8 = if offset > prefix_dist {
            let dict_end = dict_start.add(dict_size);
            let extml = offset - prefix_dist;
            let ext_match = dict_end.sub(extml);
            if extml > ml {
                ptr::copy(ext_match, ostart.add(op), ml);
                op += ml;
                ml = 0;
            } else {
                ptr::copy(ext_match, ostart.add(op), extml);
                op += extml;
                ml -= extml;
            }
            ostart.sub(prefix_size)
        } else {
            ostart.add(op).sub(offset)
        };
        // Slow variant, supporting overlap copy.
        let o = ostart.add(op);
        for u in 0..ml {
            *o.add(u) = *match_ptr.add(u);
        }
        op += ml;
        if oend - op < LAST_LITERALS {
            return -1;
        }
    }
    ip as c_int
}

#[inline(always)]
fn dec_result(r: c_int) -> Option<usize> {
    if r < 0 {
        None
    } else {
        Some(r as usize)
    }
}

/// Decompress a single LZ4 block (no dictionary). Returns the number of bytes
/// written, or `None` on malformed input.
///
/// Mirrors upstream `LZ4_decompress_safe` (lz4.c:2447).
#[inline]
fn decompress_block(src: &[u8], dst: &mut [u8]) -> Option<usize> {
    dec_result(unsafe {
        decompress_generic::<false, false>(
            src.as_ptr(),
            dst.as_mut_ptr(),
            src.len(),
            dst.len(),
            0,
            ptr::null(),
            0,
        )
    })
}

/// Decompress a single LZ4 block whose match offsets may reach back into an
/// external `dict` buffer (linked blocks / external dictionary mode).
///
/// Mirrors upstream `LZ4_decompress_safe_forceExtDict` (lz4.c:2519).
#[inline]
fn decompress_block_with_dict(src: &[u8], dst: &mut [u8], dict: &[u8]) -> Option<usize> {
    if dict.is_empty() {
        return decompress_block(src, dst);
    }
    dec_result(unsafe {
        decompress_generic::<false, true>(
            src.as_ptr(),
            dst.as_mut_ptr(),
            src.len(),
            dst.len(),
            0,
            dict.as_ptr(),
            dict.len(),
        )
    })
}

/// Partial-decompression entry point: stop after producing `target` bytes of
/// output (or earlier if the block ends).
///
/// Mirrors upstream `LZ4_decompress_safe_partial` (lz4.c:2455).
#[cfg(test)]
fn decompress_block_partial(src: &[u8], dst: &mut [u8], target: usize) -> Option<usize> {
    decompress_block_partial_with_dict(src, dst, target, &[])
}

/// Partial-decompression with external dictionary support.
///
/// Mirrors upstream `LZ4_decompress_safe_partial_forceExtDict` (lz4.c:2530).
#[cfg(test)]
fn decompress_block_partial_with_dict(
    src: &[u8],
    dst: &mut [u8],
    target: usize,
    dict: &[u8],
) -> Option<usize> {
    let out = cmp::min(target, dst.len());
    dec_result(unsafe {
        if dict.is_empty() {
            decompress_generic::<true, false>(
                src.as_ptr(),
                dst.as_mut_ptr(),
                src.len(),
                out,
                0,
                ptr::null(),
                0,
            )
        } else {
            decompress_generic::<true, true>(
                src.as_ptr(),
                dst.as_mut_ptr(),
                src.len(),
                out,
                0,
                dict.as_ptr(),
                dict.len(),
            )
        }
    })
}

/// Compute the hash table index for the bytes at `src[pos..]`. On 64-bit
/// platforms uses the 5-byte hash; on 32-bit uses the 4-byte hash. `by_u16`
/// requests the `byU16` table type (extra bit of hash, smaller table).
///
/// Mirrors upstream `LZ4_hashPosition` (lz4.c:793).
fn hash_fast(src: &[u8], pos: usize, by_u16: bool) -> usize {
    if by_u16 {
        hash4_bits(src, pos, LZ4_HASH_BITS_U16)
    } else if usize::BITS == 64 {
        let v = read_u64(&src[pos..]);
        (((v << 24).wrapping_mul(889_523_592_379)) >> (64 - LZ4_HASH_BITS)) as usize
    } else {
        hash4_bits(src, pos, LZ4_HASH_BITS)
    }
}

#[inline(always)]
fn hash_fast_const<const BY_U16: bool>(src: &[u8], pos: usize) -> usize {
    if BY_U16 {
        hash4_bits(src, pos, LZ4_HASH_BITS_U16)
    } else if usize::BITS == 64 {
        let v = read_u64(&src[pos..]);
        (((v << 24).wrapping_mul(889_523_592_379)) >> (64 - LZ4_HASH_BITS)) as usize
    } else {
        hash4_bits(src, pos, LZ4_HASH_BITS)
    }
}

/// Knuth-multiplicative hash of the 4-byte window at `src[pos..]` into a
/// `bits`-bit table index.
///
/// Mirrors upstream `LZ4_hash4` (lz4.c:773).
fn hash4_bits(src: &[u8], pos: usize, bits: usize) -> usize {
    let v = read_u32(&src[pos..]);
    ((v.wrapping_mul(2_654_435_761)) >> (32 - bits)) as usize
}

/// 4-byte hash sized for the LZ4HC match-finder table.
///
/// Mirrors upstream `LZ4HC_hashPtr` (lz4hc.c) — same `2_654_435_761`
/// multiplier as `LZ4_hash4` but shifted to `LZ4HC_HASH_BITS`.
fn hash4_hc(src: &[u8], pos: usize) -> usize {
    let v = read_u32(&src[pos..]);
    ((v.wrapping_mul(2_654_435_761)) >> (32 - LZ4HC_HASH_BITS)) as usize
}

/// 4-byte hash sized for the LZ4MID (medium-compression) hash table.
fn hash4_mid(src: &[u8], pos: usize) -> usize {
    hash4_bits(src, pos, LZ4MID_HASH_BITS)
}

/// 8-byte hash sized for the LZ4MID secondary table, using a 64-bit prime
/// multiplier on the upper bits of the window.
///
/// Mirrors upstream `LZ4MID_hash8` (lz4.c).
fn hash8_mid(src: &[u8], pos: usize) -> usize {
    let v = read_u64(&src[pos..]);
    (((v << 8).wrapping_mul(58_295_818_150_454_627)) >> (64 - LZ4MID_HASH_BITS)) as usize
}

/// Convert a caller-supplied `LZ4F_preferences_t` C struct into our internal
/// `FramePrefs`. A null pointer yields default preferences (matches upstream
/// behavior, which accepts `NULL` as "use defaults").
fn preferences_from_ptr(ptr: *const LZ4FPreferences) -> FramePrefs {
    if ptr.is_null() {
        return FramePrefs::default();
    }
    unsafe {
        let prefs = &*ptr;
        let id = match prefs.frame_info.block_size_id {
            BlockSize::Default | BlockSize::Max64KB => 4,
            BlockSize::Max256KB => 5,
            BlockSize::Max1MB => 6,
            BlockSize::Max4MB => 7,
        };
        FramePrefs {
            block_size_id: id,
            block_independent: matches!(prefs.frame_info.block_mode, BlockMode::Independent),
            block_checksum: matches!(
                prefs.frame_info.block_checksum_flag,
                BlockChecksum::BlockChecksumEnabled
            ),
            content_checksum: matches!(
                prefs.frame_info.content_checksum_flag,
                ContentChecksum::ChecksumEnabled
            ),
            content_size: prefs.frame_info.content_size,
            dict_id: prefs.frame_info.dict_id,
            compression_level: prefs.compression_level as c_int,
            auto_flush: prefs.auto_flush != 0,
            favor_dec_speed: prefs.favor_dec_speed != 0,
        }
    }
}

/// Serialize the LZ4 frame header (magic + FLG/BD + optional content size +
/// optional dictID + header checksum byte) for the given `prefs`. The output
/// is between 7 and 19 bytes.
///
/// Mirrors the header-serialization portion of upstream `LZ4F_compressBegin`
/// (lz4frame.c).
fn frame_header(prefs: FramePrefs) -> Vec<u8> {
    let mut out = Vec::with_capacity(19);
    out.extend_from_slice(&LZ4F_MAGIC);
    let mut flg = 0x40;
    if prefs.block_independent {
        flg |= 0x20;
    }
    if prefs.block_checksum {
        flg |= 0x10;
    }
    if prefs.content_size != 0 {
        flg |= 0x08;
    }
    if prefs.content_checksum {
        flg |= 0x04;
    }
    if prefs.dict_id != 0 {
        flg |= 0x01;
    }
    out.push(flg);
    out.push(prefs.block_size_id << 4);
    if prefs.content_size != 0 {
        out.extend_from_slice(&prefs.content_size.to_le_bytes());
    }
    if prefs.dict_id != 0 {
        out.extend_from_slice(&prefs.dict_id.to_le_bytes());
    }
    let hc = (xxhash32(&out[4..], 0) >> 8) as u8;
    out.push(hc);
    out
}

/// Frame decompression stages. Mirrors upstream `dStage_t` (lz4frame.c),
/// including its numeric values, which `LZ4F_freeDecompressionContext()`
/// reports as the context state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum DStage {
    GetFrameHeader = 0,
    StoreFrameHeader,
    Init,
    GetBlockHeader,
    StoreBlockHeader,
    CopyDirect,
    GetBlockChecksum,
    GetCBlock,
    StoreCBlock,
    FlushOut,
    GetSuffix,
    StoreSuffix,
    GetSFrameSize,
    StoreSFrameSize,
    SkipSkippable,
}

const LZ4F_MIN_FH_SIZE: usize = 7;
const LZ4F_MAX_FH_SIZE: usize = 19;
const LZ4F_BH_SIZE: usize = 4;
const LZ4F_BF_SIZE: usize = 4;
/// Linked-block history retained for the next block (`64 KB` in upstream).
const LZ4F_DEC_HISTORY: usize = 64 * 1024;
/// Allocated size of the history buffer before it gets compacted.
const LZ4F_DEC_HISTORY_CAP: usize = 4 * LZ4F_DEC_HISTORY;

fn read_le32(src: &[u8]) -> u32 {
    u32::from_le_bytes([src[0], src[1], src[2], src[3]])
}

/// Upstream `LZ4F_resetDecompressionContext()`: back to `dstage_getFrameHeader`,
/// dictionary forgotten, `skipChecksum` cleared, `frameRemainingSize` zeroed.
/// Internal buffers are kept for reuse, as upstream does.
fn reset_decompression_ctx(ctx: &mut DecompressionCtx) {
    ctx.stage = DStage::GetFrameHeader;
    ctx.dictionary.clear();
    ctx.skip_checksums = false;
    ctx.frame_remaining = 0;
}

/// Append freshly decoded linked-mode output to the decoding history.
/// Equivalent to upstream `LZ4F_updateDict()`: the next block can reach the
/// last 64 KiB of (dictionary ++ everything decoded so far in this frame).
fn append_decode_history(history: &mut Vec<u8>, src: &[u8]) {
    if src.len() >= LZ4F_DEC_HISTORY {
        history.clear();
        history.extend_from_slice(&src[src.len() - LZ4F_DEC_HISTORY..]);
        return;
    }
    if history.len() + src.len() > LZ4F_DEC_HISTORY_CAP {
        let keep = cmp::min(history.len(), LZ4F_DEC_HISTORY - src.len());
        let start = history.len() - keep;
        history.copy_within(start.., 0);
        history.truncate(keep);
    }
    history.extend_from_slice(src);
}

/// The part of the history a block decoder can reference (`LZ4_DISTANCE_MAX`
/// bytes at most; anything older is unreachable).
fn decode_history(history: &[u8]) -> &[u8] {
    &history[history.len().saturating_sub(LZ4F_DEC_HISTORY)..]
}

/// `LZ4_decompress_safe_usingDict(src, dst, srcSize, maxBlockSize, dict, dictSize)`.
fn decompress_frame_block(src: &[u8], dst: &mut [u8], dict: &[u8]) -> Result<usize, usize> {
    if dict.is_empty() {
        decompress_block(src, dst)
    } else {
        decompress_block_with_dict(src, dst, dict)
    }
    .ok_or(ERROR_DECOMPRESSION_FAILED)
}

/// Translation of upstream `LZ4F_decodeHeader()` (lz4frame.c).
///
/// `src` points at the beginning of the frame; `from_header` is true when
/// `src` is the context's own `header` staging buffer. Updates the frame
/// info and stage; returns the number of bytes read from `src`.
fn decode_frame_header(
    ctx: &mut DecompressionCtx,
    src: &[u8],
    from_header: bool,
) -> Result<usize, usize> {
    if src.len() < LZ4F_MIN_FH_SIZE {
        return Err(ERROR_BAD_HEADER);
    }
    ctx.skippable = false;
    ctx.block_size_id = 0;
    ctx.block_independent = false;
    ctx.block_checksum = false;
    ctx.content_checksum = false;
    ctx.content_size = 0;
    ctx.dict_id = 0;

    let magic = read_le32(src);
    if magic & 0xFFFF_FFF0 == LZ4F_SKIPPABLE_MAGIC_MIN {
        ctx.skippable = true;
        if from_header {
            ctx.tmp_in_size = src.len();
            ctx.tmp_in_target = 8;
            ctx.stage = DStage::StoreSFrameSize;
            return Ok(src.len());
        }
        ctx.stage = DStage::GetSFrameSize;
        return Ok(4);
    }
    if src[..4] != LZ4F_MAGIC {
        return Err(ERROR_FRAME_TYPE_UNKNOWN);
    }

    let flg = src[4];
    let version = (flg >> 6) & 0x03;
    let block_checksum = (flg >> 4) & 1 != 0;
    let block_independent = (flg >> 5) & 1 != 0;
    let content_size_flag = (flg >> 3) & 1 != 0;
    let content_checksum = (flg >> 2) & 1 != 0;
    let dict_id_flag = flg & 1 != 0;
    if (flg >> 1) & 1 != 0 {
        return Err(ERROR_RESERVED_FLAG_SET);
    }
    if version != 1 {
        return Err(ERROR_HEADER_VERSION_WRONG);
    }

    let frame_header_size =
        LZ4F_MIN_FH_SIZE + if content_size_flag { 8 } else { 0 } + if dict_id_flag { 4 } else { 0 };

    if src.len() < frame_header_size {
        if !from_header {
            ctx.header[..src.len()].copy_from_slice(src);
        }
        ctx.tmp_in_size = src.len();
        ctx.tmp_in_target = frame_header_size;
        ctx.stage = DStage::StoreFrameHeader;
        return Ok(src.len());
    }

    let bd = src[5];
    let block_size_id = (bd >> 4) & 0x07;
    if (bd >> 7) & 1 != 0 {
        return Err(ERROR_RESERVED_FLAG_SET);
    }
    if block_size_id < 4 {
        return Err(ERROR_MAX_BLOCK_SIZE_INVALID);
    }
    if bd & 0x0F != 0 {
        return Err(ERROR_RESERVED_FLAG_SET);
    }

    let hc = (xxhash32(&src[4..frame_header_size - 1], 0) >> 8) as u8;
    if hc != src[frame_header_size - 1] {
        return Err(ERROR_HEADER_CHECKSUM_INVALID);
    }

    ctx.block_independent = block_independent;
    ctx.block_checksum = block_checksum;
    ctx.content_checksum = content_checksum;
    ctx.block_size_id = block_size_id;
    ctx.max_block = block_max_size(block_size_id);
    if content_size_flag {
        let content_size = u64::from_le_bytes(src[6..14].try_into().unwrap());
        ctx.content_size = content_size;
        ctx.frame_remaining = content_size;
    }
    if dict_id_flag {
        ctx.dict_id = read_le32(&src[frame_header_size - 5..]);
    }
    ctx.stage = DStage::Init;
    Ok(frame_header_size)
}

/// Returns true if the first 4 bytes of `src` are a skippable-frame magic
/// number (`0x184D2A50` .. `0x184D2A5F`).
fn is_skippable_magic_prefix(src: &[u8]) -> bool {
    if src.len() < 4 {
        return false;
    }
    let magic = read_le32(src);
    (LZ4F_SKIPPABLE_MAGIC_MIN..=LZ4F_SKIPPABLE_MAGIC_MAX).contains(&magic)
}

/// Given the first few bytes of a frame, compute the full header length
/// (7 base bytes plus 8 if content-size is present plus 4 if dictID is
/// present). Returns `None` if the magic doesn't match or the FLG byte is
/// not yet available.
fn expected_frame_header_len(src: &[u8]) -> Option<usize> {
    if src.len() < 5 || src[..4] != LZ4F_MAGIC {
        return None;
    }
    let flg = src[4];
    let mut len = LZ4F_MIN_FH_SIZE;
    if flg & 0x08 != 0 {
        len += 8;
    }
    if flg & 0x01 != 0 {
        len += 4;
    }
    Some(len)
}

/// Decode a block header (the "decode block header" section of upstream
/// `LZ4F_decompress`). Returns `Some(hint)` when the state machine must stop.
fn decode_frame_block_header(
    ctx: &mut DecompressionCtx,
    block_header: u32,
    dst_full: bool,
    src_empty: bool,
) -> Result<Option<usize>, usize> {
    let next_cblock_size = (block_header & 0x7FFF_FFFF) as usize;
    let crc_size = if ctx.block_checksum { LZ4F_BF_SIZE } else { 0 };
    if block_header == 0 {
        ctx.stage = DStage::GetSuffix;
        return Ok(None);
    }
    if next_cblock_size > ctx.max_block {
        return Err(ERROR_MAX_BLOCK_SIZE_INVALID);
    }
    if block_header & 0x8000_0000 != 0 {
        ctx.tmp_in_target = next_cblock_size;
        if ctx.block_checksum {
            ctx.block_hasher = XxHash32::new(0);
        }
        ctx.stage = DStage::CopyDirect;
        return Ok(None);
    }
    ctx.tmp_in_target = next_cblock_size + crc_size;
    ctx.stage = DStage::GetCBlock;
    if dst_full || src_empty {
        return Ok(Some(LZ4F_BH_SIZE + next_cblock_size + crc_size));
    }
    Ok(None)
}

/// Decode a complete compressed block (`block` holds `tmpInTarget` bytes,
/// block checksum included). Decodes straight into `dst` when it can hold a
/// full block, otherwise into `tmp_out` and switches to `dstage_flushOut`.
/// Returns the number of bytes written into `dst`.
fn decode_frame_cblock(
    ctx: &mut DecompressionCtx,
    block: &[u8],
    dst: &mut [u8],
) -> Result<usize, usize> {
    let mut block_len = ctx.tmp_in_target;
    if ctx.block_checksum {
        block_len -= 4;
        let read_crc = read_le32(&block[block_len..]);
        let calc_crc = xxhash32(&block[..block_len], 0);
        if read_crc != calc_crc {
            return Err(ERROR_BLOCK_CHECKSUM_INVALID);
        }
        ctx.tmp_in_target = block_len;
    }
    let block = &block[..block_len];
    let max_block = ctx.max_block;

    if dst.len() >= max_block {
        let out = &mut dst[..max_block];
        let decoded = decompress_frame_block(block, out, decode_history(&ctx.dictionary))?;
        let out = &out[..decoded];
        if ctx.content_checksum && !ctx.skip_checksums {
            ctx.content_hasher.update(out);
        }
        if ctx.content_size != 0 {
            ctx.frame_remaining = ctx.frame_remaining.wrapping_sub(decoded as u64);
        }
        if !ctx.block_independent {
            append_decode_history(&mut ctx.dictionary, out);
        }
        ctx.stage = DStage::GetBlockHeader;
        return Ok(decoded);
    }

    let mut tmp_out = std::mem::take(&mut ctx.tmp_out);
    let result = decompress_frame_block(
        block,
        &mut tmp_out[..max_block],
        decode_history(&ctx.dictionary),
    );
    let decoded = match result {
        Ok(n) => n,
        Err(code) => {
            ctx.tmp_out = tmp_out;
            return Err(code);
        }
    };
    let out = &tmp_out[..decoded];
    if ctx.content_checksum && !ctx.skip_checksums {
        ctx.content_hasher.update(out);
    }
    if ctx.content_size != 0 {
        ctx.frame_remaining = ctx.frame_remaining.wrapping_sub(decoded as u64);
    }
    if !ctx.block_independent {
        append_decode_history(&mut ctx.dictionary, out);
    }
    ctx.tmp_out = tmp_out;
    ctx.tmp_out_size = decoded;
    ctx.tmp_out_start = 0;
    ctx.stage = DStage::FlushOut;
    Ok(0)
}

/// Translation of the upstream `LZ4F_decompress()` state machine
/// (lz4frame.c). Returns `(srcConsumed, dstWritten, nextSrcSizeHint)`.
///
/// Linked-block history is kept in `ctx.dictionary` (owned), so upstream's
/// post-loop "preserve history within tmpOut" step and `stableDst` have no
/// observable effect here.
fn frame_decompress(
    ctx: &mut DecompressionCtx,
    dst: &mut [u8],
    src: &[u8],
) -> Result<(usize, usize, usize), usize> {
    let mut sp = 0usize;
    let mut dp = 0usize;
    let mut hint = 1usize;

    loop {
        match ctx.stage {
            DStage::GetFrameHeader => {
                if src.len() - sp >= LZ4F_MAX_FH_SIZE {
                    sp += decode_frame_header(ctx, &src[sp..], false)?;
                    continue;
                }
                ctx.tmp_in_size = 0;
                if src.len() == sp {
                    return Ok((sp, dp, LZ4F_MIN_FH_SIZE));
                }
                ctx.tmp_in_target = LZ4F_MIN_FH_SIZE;
                ctx.stage = DStage::StoreFrameHeader;
            }

            DStage::StoreFrameHeader => {
                let n = cmp::min(ctx.tmp_in_target - ctx.tmp_in_size, src.len() - sp);
                ctx.header[ctx.tmp_in_size..ctx.tmp_in_size + n].copy_from_slice(&src[sp..sp + n]);
                ctx.tmp_in_size += n;
                sp += n;
                if ctx.tmp_in_size < ctx.tmp_in_target {
                    hint = (ctx.tmp_in_target - ctx.tmp_in_size) + LZ4F_BH_SIZE;
                    break;
                }
                let header = ctx.header;
                let target = ctx.tmp_in_target;
                decode_frame_header(ctx, &header[..target], true)?;
            }

            DStage::Init => {
                if ctx.content_checksum {
                    ctx.content_hasher = XxHash32::new(0);
                }
                if ctx.tmp_in.len() < ctx.max_block + LZ4F_BF_SIZE {
                    ctx.tmp_in = vec![0u8; ctx.max_block + LZ4F_BF_SIZE];
                }
                if ctx.tmp_out.len() < ctx.max_block {
                    ctx.tmp_out = vec![0u8; ctx.max_block];
                }
                ctx.tmp_in_size = 0;
                ctx.tmp_in_target = 0;
                ctx.tmp_out_start = 0;
                ctx.tmp_out_size = 0;
                ctx.stage = DStage::GetBlockHeader;
            }

            DStage::GetBlockHeader => {
                if src.len() - sp >= LZ4F_BH_SIZE {
                    let block_header = read_le32(&src[sp..]);
                    sp += LZ4F_BH_SIZE;
                    if let Some(h) = decode_frame_block_header(
                        ctx,
                        block_header,
                        dp == dst.len(),
                        sp == src.len(),
                    )? {
                        hint = h;
                        break;
                    }
                } else {
                    ctx.tmp_in_size = 0;
                    ctx.stage = DStage::StoreBlockHeader;
                }
            }

            DStage::StoreBlockHeader => {
                let n = cmp::min(LZ4F_BH_SIZE - ctx.tmp_in_size, src.len() - sp);
                ctx.tmp_in[ctx.tmp_in_size..ctx.tmp_in_size + n].copy_from_slice(&src[sp..sp + n]);
                sp += n;
                ctx.tmp_in_size += n;
                if ctx.tmp_in_size < LZ4F_BH_SIZE {
                    hint = LZ4F_BH_SIZE - ctx.tmp_in_size;
                    break;
                }
                let block_header = read_le32(&ctx.tmp_in);
                if let Some(h) =
                    decode_frame_block_header(ctx, block_header, dp == dst.len(), sp == src.len())?
                {
                    hint = h;
                    break;
                }
            }

            DStage::CopyDirect => {
                let n = cmp::min(ctx.tmp_in_target, cmp::min(src.len() - sp, dst.len() - dp));
                if n > 0 {
                    let chunk = &src[sp..sp + n];
                    dst[dp..dp + n].copy_from_slice(chunk);
                    if !ctx.skip_checksums {
                        if ctx.block_checksum {
                            ctx.block_hasher.update(chunk);
                        }
                        if ctx.content_checksum {
                            ctx.content_hasher.update(chunk);
                        }
                    }
                    if ctx.content_size != 0 {
                        ctx.frame_remaining = ctx.frame_remaining.wrapping_sub(n as u64);
                    }
                    if !ctx.block_independent {
                        append_decode_history(&mut ctx.dictionary, chunk);
                    }
                    sp += n;
                    dp += n;
                }
                if n == ctx.tmp_in_target {
                    if ctx.block_checksum {
                        ctx.tmp_in_size = 0;
                        ctx.stage = DStage::GetBlockChecksum;
                    } else {
                        ctx.stage = DStage::GetBlockHeader;
                    }
                    continue;
                }
                ctx.tmp_in_target -= n;
                hint = ctx.tmp_in_target
                    + if ctx.block_checksum { LZ4F_BF_SIZE } else { 0 }
                    + LZ4F_BH_SIZE;
                break;
            }

            DStage::GetBlockChecksum => {
                let read_crc;
                if src.len() - sp >= 4 && ctx.tmp_in_size == 0 {
                    read_crc = read_le32(&src[sp..]);
                    sp += 4;
                } else {
                    let n = cmp::min(4 - ctx.tmp_in_size, src.len() - sp);
                    ctx.header[ctx.tmp_in_size..ctx.tmp_in_size + n]
                        .copy_from_slice(&src[sp..sp + n]);
                    ctx.tmp_in_size += n;
                    sp += n;
                    if ctx.tmp_in_size < 4 {
                        break;
                    }
                    read_crc = read_le32(&ctx.header);
                }
                if !ctx.skip_checksums && read_crc != ctx.block_hasher.digest() {
                    return Err(ERROR_BLOCK_CHECKSUM_INVALID);
                }
                ctx.stage = DStage::GetBlockHeader;
            }

            DStage::GetCBlock => {
                if src.len() - sp < ctx.tmp_in_target {
                    ctx.tmp_in_size = 0;
                    ctx.stage = DStage::StoreCBlock;
                    continue;
                }
                let block = &src[sp..sp + ctx.tmp_in_target];
                sp += ctx.tmp_in_target;
                dp += decode_frame_cblock(ctx, block, &mut dst[dp..])?;
            }

            DStage::StoreCBlock => {
                let n = cmp::min(ctx.tmp_in_target - ctx.tmp_in_size, src.len() - sp);
                ctx.tmp_in[ctx.tmp_in_size..ctx.tmp_in_size + n].copy_from_slice(&src[sp..sp + n]);
                ctx.tmp_in_size += n;
                sp += n;
                if ctx.tmp_in_size < ctx.tmp_in_target {
                    hint = (ctx.tmp_in_target - ctx.tmp_in_size)
                        + if ctx.block_checksum { LZ4F_BF_SIZE } else { 0 }
                        + LZ4F_BH_SIZE;
                    break;
                }
                let tmp_in = std::mem::take(&mut ctx.tmp_in);
                let target = ctx.tmp_in_target;
                let result = decode_frame_cblock(ctx, &tmp_in[..target], &mut dst[dp..]);
                ctx.tmp_in = tmp_in;
                dp += result?;
            }

            DStage::FlushOut => {
                let n = cmp::min(ctx.tmp_out_size - ctx.tmp_out_start, dst.len() - dp);
                dst[dp..dp + n]
                    .copy_from_slice(&ctx.tmp_out[ctx.tmp_out_start..ctx.tmp_out_start + n]);
                ctx.tmp_out_start += n;
                dp += n;
                if ctx.tmp_out_start == ctx.tmp_out_size {
                    ctx.stage = DStage::GetBlockHeader;
                    continue;
                }
                hint = LZ4F_BH_SIZE;
                break;
            }

            DStage::GetSuffix => {
                if ctx.frame_remaining != 0 {
                    return Err(ERROR_FRAME_SIZE_WRONG);
                }
                if !ctx.content_checksum {
                    hint = 0;
                    reset_decompression_ctx(ctx);
                    break;
                }
                if src.len() - sp < 4 {
                    ctx.tmp_in_size = 0;
                    ctx.stage = DStage::StoreSuffix;
                    continue;
                }
                let read_crc = read_le32(&src[sp..]);
                sp += 4;
                if !ctx.skip_checksums && read_crc != ctx.content_hasher.digest() {
                    return Err(ERROR_CHECKSUM_INVALID);
                }
                hint = 0;
                reset_decompression_ctx(ctx);
                break;
            }

            DStage::StoreSuffix => {
                let n = cmp::min(4 - ctx.tmp_in_size, src.len() - sp);
                ctx.tmp_in[ctx.tmp_in_size..ctx.tmp_in_size + n].copy_from_slice(&src[sp..sp + n]);
                sp += n;
                ctx.tmp_in_size += n;
                if ctx.tmp_in_size < 4 {
                    hint = 4 - ctx.tmp_in_size;
                    break;
                }
                let read_crc = read_le32(&ctx.tmp_in);
                if !ctx.skip_checksums && read_crc != ctx.content_hasher.digest() {
                    return Err(ERROR_CHECKSUM_INVALID);
                }
                hint = 0;
                reset_decompression_ctx(ctx);
                break;
            }

            DStage::GetSFrameSize => {
                if src.len() - sp >= 4 {
                    let size = read_le32(&src[sp..]);
                    sp += 4;
                    ctx.content_size = u64::from(size);
                    ctx.tmp_in_target = size as usize;
                    ctx.stage = DStage::SkipSkippable;
                } else {
                    ctx.tmp_in_size = 4;
                    ctx.tmp_in_target = 8;
                    ctx.stage = DStage::StoreSFrameSize;
                }
            }

            DStage::StoreSFrameSize => {
                let n = cmp::min(ctx.tmp_in_target - ctx.tmp_in_size, src.len() - sp);
                ctx.header[ctx.tmp_in_size..ctx.tmp_in_size + n].copy_from_slice(&src[sp..sp + n]);
                sp += n;
                ctx.tmp_in_size += n;
                if ctx.tmp_in_size < ctx.tmp_in_target {
                    hint = ctx.tmp_in_target - ctx.tmp_in_size;
                    break;
                }
                let size = read_le32(&ctx.header[4..]);
                ctx.content_size = u64::from(size);
                ctx.tmp_in_target = size as usize;
                ctx.stage = DStage::SkipSkippable;
            }

            DStage::SkipSkippable => {
                let n = cmp::min(ctx.tmp_in_target, src.len() - sp);
                sp += n;
                ctx.tmp_in_target -= n;
                hint = ctx.tmp_in_target;
                if hint == 0 {
                    reset_decompression_ctx(ctx);
                }
                break;
            }
        }
    }
    Ok((sp, dp, hint))
}

/// Reconstruct an `LZ4F_frameInfo_t` from the decompression context, for
/// callers of `LZ4F_getFrameInfo` (upstream copies `dctx->frameInfo`).
fn frame_info_from_decompression_ctx(ctx: &DecompressionCtx) -> LZ4FFrameInfo {
    LZ4FFrameInfo {
        block_size_id: match ctx.block_size_id {
            4 => BlockSize::Max64KB,
            5 => BlockSize::Max256KB,
            6 => BlockSize::Max1MB,
            7 => BlockSize::Max4MB,
            _ => BlockSize::Default,
        },
        block_mode: if ctx.block_independent {
            BlockMode::Independent
        } else {
            BlockMode::Linked
        },
        content_checksum_flag: if ctx.content_checksum {
            ContentChecksum::ChecksumEnabled
        } else {
            ContentChecksum::NoChecksum
        },
        frame_type: if ctx.skippable {
            FrameType::SkippableFrame
        } else {
            FrameType::Frame
        },
        content_size: ctx.content_size,
        dict_id: ctx.dict_id,
        block_checksum_flag: if ctx.block_checksum {
            BlockChecksum::BlockChecksumEnabled
        } else {
            BlockChecksum::NoBlockChecksum
        },
    }
}

/// Maximum uncompressed block size in bytes for a given BD-byte block-size
/// id (4 → 64 KiB, 5 → 256 KiB, 6 → 1 MiB, 7 → 4 MiB).
fn block_max_size(id: u8) -> usize {
    match id {
        5 => 256 * 1024,
        6 => 1024 * 1024,
        7 => 4 * 1024 * 1024,
        _ => 64 * 1024,
    }
}

/// One-shot XXH32 hash of `input` with the given seed. Used for the frame
/// header checksum byte, the per-block checksum, and the content checksum.
///
/// Mirrors upstream `XXH32` (xxhash.c).
fn xxhash32(input: &[u8], seed: u32) -> u32 {
    let mut h = XxHash32::new(seed);
    h.update(input);
    h.digest()
}

#[derive(Clone, Copy, Debug)]
struct XxHash32 {
    total: u64,
    seed: u32,
    v1: u32,
    v2: u32,
    v3: u32,
    v4: u32,
    mem: [u8; 16],
    mem_len: usize,
}

impl XxHash32 {
    fn new(seed: u32) -> Self {
        Self {
            total: 0,
            seed,
            v1: seed.wrapping_add(0x9E37_79B1).wrapping_add(0x85EB_CA77),
            v2: seed.wrapping_add(0x85EB_CA77),
            v3: seed,
            v4: seed.wrapping_sub(0x9E37_79B1),
            mem: [0; 16],
            mem_len: 0,
        }
    }

    fn update(&mut self, mut input: &[u8]) {
        self.total += input.len() as u64;
        if self.mem_len + input.len() < 16 {
            self.mem[self.mem_len..self.mem_len + input.len()].copy_from_slice(input);
            self.mem_len += input.len();
            return;
        }
        if self.mem_len > 0 {
            let fill = 16 - self.mem_len;
            self.mem[self.mem_len..16].copy_from_slice(&input[..fill]);
            let block = self.mem;
            self.process(&block);
            input = &input[fill..];
            self.mem_len = 0;
        }
        let mut v1 = self.v1;
        let mut v2 = self.v2;
        let mut v3 = self.v3;
        let mut v4 = self.v4;
        let mut p = input.as_ptr();
        let end = unsafe { p.add(input.len() & !15) };
        while p < end {
            v1 = round(v1, read_u32_ptr(p));
            v2 = round(v2, read_u32_ptr(unsafe { p.add(4) }));
            v3 = round(v3, read_u32_ptr(unsafe { p.add(8) }));
            v4 = round(v4, read_u32_ptr(unsafe { p.add(12) }));
            p = unsafe { p.add(16) };
        }
        self.v1 = v1;
        self.v2 = v2;
        self.v3 = v3;
        self.v4 = v4;
        let consumed = input.len() & !15;
        input = &input[consumed..];
        self.mem[..input.len()].copy_from_slice(input);
        self.mem_len = input.len();
    }

    fn digest(&self) -> u32 {
        let mut h = if self.total >= 16 {
            self.v1
                .rotate_left(1)
                .wrapping_add(self.v2.rotate_left(7))
                .wrapping_add(self.v3.rotate_left(12))
                .wrapping_add(self.v4.rotate_left(18))
        } else {
            self.seed.wrapping_add(0x1656_67B1)
        };
        h = h.wrapping_add(self.total as u32);
        let mut p = &self.mem[..self.mem_len];
        while p.len() >= 4 {
            h = h
                .wrapping_add(read_u32(p).wrapping_mul(0xC2B2_AE3D))
                .rotate_left(17)
                .wrapping_mul(0x27D4_EB2F);
            p = &p[4..];
        }
        for &b in p {
            h = h
                .wrapping_add((b as u32).wrapping_mul(0x1656_67B1))
                .rotate_left(11)
                .wrapping_mul(0x9E37_79B1);
        }
        h ^= h >> 15;
        h = h.wrapping_mul(0x85EB_CA77);
        h ^= h >> 13;
        h = h.wrapping_mul(0xC2B2_AE3D);
        h ^ (h >> 16)
    }

    fn process(&mut self, block: &[u8]) {
        self.v1 = round(self.v1, read_u32(&block[0..]));
        self.v2 = round(self.v2, read_u32(&block[4..]));
        self.v3 = round(self.v3, read_u32(&block[8..]));
        self.v4 = round(self.v4, read_u32(&block[12..]));
    }
}

/// XXH32 mixing round: `acc = ROTL((acc + input*PRIME32_2), 13) * PRIME32_1`.
///
/// Mirrors upstream `XXH32_round` (xxhash.c:269).
fn round(acc: u32, input: u32) -> u32 {
    acc.wrapping_add(input.wrapping_mul(0x85EB_CA77))
        .rotate_left(13)
        .wrapping_mul(0x9E37_79B1)
}

/// Little-endian unaligned 32-bit load from the start of `input`.
///
/// Mirrors upstream `LZ4_read32` / `LZ4_readLE32` (lz4.c:380).
#[inline]
fn read_u32(input: &[u8]) -> u32 {
    unsafe { ptr::read_unaligned(input.as_ptr() as *const u32).to_le() }
}

/// Little-endian unaligned 16-bit load from the start of `input`.
///
/// Mirrors upstream `LZ4_read16` / `LZ4_readLE16` (lz4.c:379).
#[inline]
#[allow(dead_code)]
fn read_u16(input: &[u8]) -> u16 {
    unsafe { ptr::read_unaligned(input.as_ptr() as *const u16).to_le() }
}

/// Pointer-based variant of `read_u16` for callers operating on raw
/// `*const u8` (no slice length to check).
#[inline]
fn read_u16_ptr(input: *const u8) -> u16 {
    unsafe { ptr::read_unaligned(input as *const u16).to_le() }
}

/// Pointer-based variant of `read_u32` for callers operating on raw
/// `*const u8` (no slice length to check).
#[inline]
fn read_u32_ptr(input: *const u8) -> u32 {
    unsafe { ptr::read_unaligned(input as *const u32).to_le() }
}

/// Little-endian unaligned 64-bit load from the start of `input`.
///
/// Mirrors upstream `LZ4_read_ARCH` (lz4.c:381) on 64-bit targets.
#[inline]
fn read_u64(input: &[u8]) -> u64 {
    unsafe { ptr::read_unaligned(input.as_ptr() as *const u64).to_le() }
}

/// Pointer-based variant of `read_u64` for callers operating on raw
/// `*const u8` (no slice length to check).
#[inline]
fn read_u64_ptr(input: *const u8) -> u64 {
    unsafe { ptr::read_unaligned(input as *const u64).to_le() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_error_code_mapping_matches_upstream_numbers() {
        unsafe {
            assert_eq!(LZ4F_isError(0), 0);
            assert_eq!(LZ4F_getErrorCode(0), 0);
            assert_eq!(
                std::ffi::CStr::from_ptr(LZ4F_getErrorName(0)).to_bytes(),
                b"Unspecified error code"
            );

            let cases = [
                (ERROR_GENERIC, 1, b"ERROR_GENERIC".as_slice()),
                (
                    ERROR_MAX_BLOCK_SIZE_INVALID,
                    2,
                    b"ERROR_maxBlockSize_invalid".as_slice(),
                ),
                (
                    ERROR_BLOCK_MODE_INVALID,
                    3,
                    b"ERROR_blockMode_invalid".as_slice(),
                ),
                (
                    ERROR_PARAMETER_INVALID,
                    4,
                    b"ERROR_parameter_invalid".as_slice(),
                ),
                (
                    ERROR_COMPRESSION_LEVEL_INVALID,
                    5,
                    b"ERROR_compressionLevel_invalid".as_slice(),
                ),
                (
                    ERROR_HEADER_VERSION_WRONG,
                    6,
                    b"ERROR_headerVersion_wrong".as_slice(),
                ),
                (
                    ERROR_BLOCK_CHECKSUM_INVALID,
                    7,
                    b"ERROR_blockChecksum_invalid".as_slice(),
                ),
                (
                    ERROR_RESERVED_FLAG_SET,
                    8,
                    b"ERROR_reservedFlag_set".as_slice(),
                ),
                (
                    ERROR_ALLOCATION_FAILED,
                    9,
                    b"ERROR_allocation_failed".as_slice(),
                ),
                (
                    ERROR_SRC_SIZE_TOO_LARGE,
                    10,
                    b"ERROR_srcSize_tooLarge".as_slice(),
                ),
                (
                    ERROR_DST_TOO_SMALL,
                    11,
                    b"ERROR_dstMaxSize_tooSmall".as_slice(),
                ),
                (
                    ERROR_BAD_HEADER,
                    12,
                    b"ERROR_frameHeader_incomplete".as_slice(),
                ),
                (
                    ERROR_FRAME_SIZE_WRONG,
                    14,
                    b"ERROR_frameSize_wrong".as_slice(),
                ),
                (
                    ERROR_FRAME_TYPE_UNKNOWN,
                    13,
                    b"ERROR_frameType_unknown".as_slice(),
                ),
                (ERROR_SRC_PTR_WRONG, 15, b"ERROR_srcPtr_wrong".as_slice()),
                (
                    ERROR_DECOMPRESSION_FAILED,
                    16,
                    b"ERROR_decompressionFailed".as_slice(),
                ),
                (
                    ERROR_HEADER_CHECKSUM_INVALID,
                    17,
                    b"ERROR_headerChecksum_invalid".as_slice(),
                ),
                (
                    ERROR_CHECKSUM_INVALID,
                    18,
                    b"ERROR_contentChecksum_invalid".as_slice(),
                ),
                (
                    ERROR_FRAME_DECODING_ALREADY_STARTED,
                    19,
                    b"ERROR_frameDecoding_alreadyStarted".as_slice(),
                ),
                (
                    ERROR_COMPRESSION_STATE_UNINITIALIZED,
                    20,
                    b"ERROR_compressionState_uninitialized".as_slice(),
                ),
                (ERROR_PARAMETER_NULL, 21, b"ERROR_parameter_null".as_slice()),
                (ERROR_IO_WRITE, 22, b"ERROR_io_write".as_slice()),
                (ERROR_IO_READ, 23, b"ERROR_io_read".as_slice()),
            ];
            for (value, code, name) in cases {
                assert_eq!(LZ4F_isError(value), 1);
                assert_eq!(LZ4F_getErrorCode(value), code);
                assert_eq!(
                    std::ffi::CStr::from_ptr(LZ4F_getErrorName(value)).to_bytes(),
                    name
                );
            }
        }
    }

    #[test]
    fn frame_default_block_size_id_maps_to_64kb() {
        assert_eq!(LZ4F_getBlockSize(0), 64 * 1024);
        assert_eq!(LZ4F_getBlockSize(4), 64 * 1024);
        assert_eq!(LZ4F_getBlockSize(3), ERROR_MAX_BLOCK_SIZE_INVALID);
    }

    #[test]
    fn fast_contiguous_blocks_catch_up_into_prefix() {
        unsafe {
            let input = [b'a'; 200];
            let mut out = [0u8; 128];
            let stream = LZ4_createStream();
            for (chunk, expected) in input
                .chunks(100)
                .zip(["1f6101004b506161616161", "0f01004c506161616161"])
            {
                let n = LZ4_compress_fast_continue(
                    stream,
                    chunk.as_ptr().cast(),
                    out.as_mut_ptr().cast(),
                    100,
                    128,
                    1,
                );
                assert!(n > 0);
                assert_eq!(&out[..n as usize], decode_hex(expected));
            }
            let mut saved = [0u8; 200];
            assert_eq!(LZ4_saveDict(stream, saved.as_mut_ptr().cast(), 200), 200);
            assert_eq!(saved, input);
            LZ4_freeStream(stream);
        }
    }

    #[test]
    fn overlapping_matches_around_the_long_copy_threshold() {
        fn push_len(block: &mut Vec<u8>, mut len: usize) {
            while len >= 255 {
                block.push(255);
                len -= 255;
            }
            block.push(len as u8);
        }
        fn push_literals(block: &mut Vec<u8>, literals: &[u8], match_code: usize) {
            block.push((literals.len().min(15) << 4) as u8 | match_code.min(15) as u8);
            if literals.len() >= 15 {
                push_len(block, literals.len() - 15);
            }
            block.extend_from_slice(literals);
        }

        let literals: Vec<u8> = (0..200u8).map(|i| i.wrapping_mul(37) ^ 0x5A).collect();
        for offset in 1..=64usize {
            for length in (LONG_MATCH - 6..=LONG_MATCH + 9).chain([128, 1000]) {
                // The match ends 0 to 12 bytes before the end of the block,
                // or far enough from it to be copied by the fast loop.
                for tail in (0..=12).chain([80, 150]) {
                    let mut block = Vec::new();
                    push_literals(&mut block, &literals[..offset], length - MINMATCH);
                    block.extend_from_slice(&(offset as u16).to_le_bytes());
                    push_len(&mut block, length - MINMATCH - 15);
                    push_literals(&mut block, &literals[literals.len() - tail..], 0);

                    let mut expected = literals[..offset].to_vec();
                    for i in 0..length {
                        expected.push(expected[i]);
                    }
                    let match_end = expected.len();
                    expected.extend_from_slice(&literals[literals.len() - tail..]);

                    // 16 guard bytes on both sides of the output.
                    let n = expected.len();
                    let mut out = vec![0xA5u8; n + 32];
                    let result = unsafe {
                        LZ4_decompress_safe(
                            block.as_ptr().cast(),
                            out[16..].as_mut_ptr().cast(),
                            block.len() as c_int,
                            n as c_int,
                        )
                    };
                    let case = format!("offset {offset} length {length} tail {tail}");
                    assert!(out[..16].iter().all(|&b| b == 0xA5), "{case}");
                    assert!(out[16 + n..].iter().all(|&b| b == 0xA5), "{case}");
                    if tail < LAST_LITERALS {
                        assert!(result < 0, "{case}");
                        continue;
                    }
                    assert_eq!(result, n as c_int, "{case}");
                    assert_eq!(out[16..16 + n], expected[..], "{case}");

                    // The same match reaching back into a contiguous prefix.
                    let skip = 1 + usize::from(offset >= 15) + offset;
                    let mut block = block[skip..].to_vec();
                    block.insert(0, 15);
                    out[16 + offset..].fill(0xA5);
                    let result = unsafe {
                        let base = out.as_mut_ptr().add(16);
                        LZ4_decompress_safe_usingDict(
                            block.as_ptr().cast(),
                            base.add(offset).cast(),
                            block.len() as c_int,
                            (n - offset) as c_int,
                            base.cast(),
                            offset as c_int,
                        )
                    };
                    assert_eq!(result, (n - offset) as c_int, "{case}");
                    assert_eq!(out[16..16 + n], expected[..], "{case}");
                    assert!(out[16 + n..].iter().all(|&b| b == 0xA5), "{case}");

                    // Stop inside the match.
                    let target = match_end - offset - 3;
                    let mut out = vec![0xA5u8; offset + target + 16];
                    out[..offset].copy_from_slice(&expected[..offset]);
                    let result = unsafe {
                        let base = out.as_mut_ptr();
                        LZ4_decompress_safe_partial_usingDict(
                            block.as_ptr().cast(),
                            base.add(offset).cast(),
                            block.len() as c_int,
                            target as c_int,
                            target as c_int,
                            base.cast(),
                            offset as c_int,
                        )
                    };
                    assert_eq!(result, target as c_int, "{case}");
                    assert_eq!(
                        out[..offset + target],
                        expected[..offset + target],
                        "{case}"
                    );
                    assert!(out[offset + target..].iter().all(|&b| b == 0xA5), "{case}");
                }
            }
        }
    }

    #[test]
    fn empty_block_keeps_contiguous_fast_history() {
        // Incompressible first half, repeated as the second block.
        let mut data: Vec<u8> = (0..500u32)
            .map(|i| (i.wrapping_mul(2_654_435_761) >> 24) as u8)
            .collect();
        data.extend_from_within(..);
        let mut out = [0u8; 600];
        unsafe {
            let stream = LZ4_createStream();
            let src = data.as_ptr().cast::<c_char>();
            let dst = out.as_mut_ptr().cast::<c_char>();
            assert!(LZ4_compress_fast_continue(stream, src, dst, 500, 600, 1) > 400);
            assert_eq!(
                LZ4_compress_fast_continue(stream, src.add(500), dst, 0, 600, 1),
                1
            );
            assert!(LZ4_compress_fast_continue(stream, src.add(500), dst, 500, 600, 1) < 100);
            LZ4_freeStream(stream);
        }
    }

    #[test]
    fn optimal_parser_searches_twelve_byte_blocks() {
        let dict = *b"abcdefghijklabcdefghijkl";
        let block = *b"abcdefghijkl";
        for (level, len) in [(9, 13), (10, 9), (12, 9)] {
            let mut out = [0u8; 32];
            unsafe {
                let stream = LZ4_createStreamHC();
                LZ4_resetStreamHC_fast(stream, level);
                LZ4_loadDictHC(stream, dict.as_ptr().cast(), 24);
                let dst = out.as_mut_ptr().cast();
                let n = LZ4_compress_HC_continue(stream, block.as_ptr().cast(), dst, 12, 32);
                LZ4_freeStreamHC(stream);
                assert_eq!(n, len, "level {level}");
            }
        }
    }

    #[test]
    fn fast_attachment_and_detachment_preserve_working_history() {
        unsafe {
            let input = [b'a'; 128];
            let dict = [b'd'; 128];
            let mut out = [0u8; 256];
            let dictionary = LZ4_createStream();
            LZ4_loadDict(dictionary, dict.as_ptr().cast(), 128);
            for mode in 0..3 {
                let stream = LZ4_createStream();
                LZ4_attach_dictionary(stream, dictionary);
                assert_eq!(LZ4_saveDict(stream, out.as_mut_ptr().cast(), 128), 0);
                LZ4_attach_dictionary(stream, ptr::null());
                assert!(
                    LZ4_compress_fast_continue(
                        stream,
                        input.as_ptr().cast(),
                        out.as_mut_ptr().cast(),
                        64,
                        256,
                        1
                    ) > 0
                );
                if mode != 0 {
                    LZ4_attach_dictionary(stream, dictionary);
                }
                if mode != 2 {
                    LZ4_attach_dictionary(stream, ptr::null());
                }
                let n = LZ4_compress_fast_continue(
                    stream,
                    input[64..].as_ptr().cast(),
                    out.as_mut_ptr().cast(),
                    64,
                    256,
                    1,
                );
                assert_eq!(n, 10);
                assert_eq!(&out[..10], decode_hex("0f010028506161616161"));
                LZ4_freeStream(stream);
            }
            LZ4_freeStream(dictionary);
        }
    }

    #[test]
    fn mid_contiguous_blocks_reuse_previous_probes() {
        unsafe {
            let input = [b'a'; 78];
            let stream = LZ4_createStreamHC();
            for fill in [false, true] {
                LZ4_resetStreamHC_fast(stream, 2);
                for (chunk, expected) in input.chunks(26).zip([
                    "1f61010001506161616161",
                    "0f170002506161616161",
                    "0f180002506161616161",
                ]) {
                    let mut out = [0u8; 64];
                    let mut size = 26;
                    let n = if fill {
                        LZ4_compress_HC_continue_destSize(
                            stream,
                            chunk.as_ptr().cast(),
                            out.as_mut_ptr().cast(),
                            &mut size,
                            13,
                        )
                    } else {
                        LZ4_compress_HC_continue(
                            stream,
                            chunk.as_ptr().cast(),
                            out.as_mut_ptr().cast(),
                            size,
                            64,
                        )
                    };
                    assert_eq!(size, 26);
                    assert!(n > 0);
                    assert_eq!(&out[..n as usize], decode_hex(expected));
                }
            }
            LZ4_freeStreamHC(stream);
        }
    }

    #[test]
    fn frame_context_size_counts_buffered_input_and_tables() {
        unsafe {
            let mut ctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_cctx_size(ctx), 0);
            LZ4F_createCompressionContext(&mut ctx, LZ4F_VERSION);
            let initial = LZ4F_cctx_size(ctx);
            let input = vec![0u8; 32768];
            let mut out = vec![0u8; 65560];
            for level in [1, 2] {
                let mut prefs = hc_frame_fixture_prefs(level);
                prefs.frame_info.block_mode = BlockMode::Linked;
                prefs.auto_flush = 0;
                assert_eq!(
                    LZ4F_compressBegin(ctx, out.as_mut_ptr(), out.len(), &prefs),
                    7
                );
                assert_eq!(
                    LZ4F_compressUpdate(
                        ctx,
                        out.as_mut_ptr(),
                        out.len(),
                        input.as_ptr(),
                        input.len(),
                        ptr::null()
                    ),
                    0
                );
                assert!(LZ4F_cctx_size(ctx) >= initial + input.len());
                assert_eq!(
                    LZ4F_isError(LZ4F_flush(ctx, out.as_mut_ptr(), out.len(), ptr::null())),
                    0
                );
                let table_size = if level == 1 {
                    std::mem::size_of::<EncodeStreamCtx>()
                } else {
                    std::mem::size_of::<MidTables>()
                };
                assert!(LZ4F_cctx_size(ctx) >= initial + table_size);
            }
            LZ4F_freeCompressionContext(ctx);
        }
    }

    #[test]
    fn hc_dest_size_matches_upstream_at_length_extensions() {
        unsafe {
            let stream = LZ4_createStreamHC();
            let input = [b'a'; 4096];
            for level in [2, 7, 12] {
                for (cap, consumed, expected) in [
                    (9, 8, "806161616161616161"),
                    (10, 24, "1e610100506161616161"),
                    (11, 279, "1f610100fe506161616161"),
                    (12, 534, "1f610100fffe506161616161"),
                ] {
                    let mut out = [0u8; 12];
                    let mut size = input.len() as c_int;
                    let n = LZ4_compress_HC_destSize(
                        stream.cast(),
                        input.as_ptr().cast(),
                        out.as_mut_ptr().cast(),
                        &mut size,
                        cap,
                        level,
                    );
                    assert_eq!((n, size), (cap, consumed), "level {level}");
                    assert_eq!(&out[..n as usize], decode_hex(expected));
                }
            }
            LZ4_freeStreamHC(stream);
        }
    }

    #[test]
    fn frame_bounds_and_short_header_match_upstream() {
        unsafe {
            assert_eq!(LZ4F_compressBound(0, ptr::null()), 65551);
            assert_eq!(LZ4F_compressFrameBound(0, ptr::null()), 23);
            let mut ctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut ctx, LZ4F_VERSION), 0);
            let mut out = [0u8; 19];
            assert_eq!(
                LZ4F_compressBegin(ctx, out.as_mut_ptr(), 18, ptr::null()),
                ERROR_DST_TOO_SMALL
            );
            assert_eq!(
                LZ4F_compressBegin(ctx, out.as_mut_ptr(), 19, ptr::null()),
                7
            );
            LZ4F_freeCompressionContext(ctx);
        }
    }

    #[test]
    fn frame_compression_state_errors_match_upstream() {
        unsafe {
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let input = b"not started";
            let mut output = vec![0u8; 128];

            assert_eq!(
                LZ4F_compressUpdate(
                    cctx,
                    output.as_mut_ptr(),
                    output.len(),
                    input.as_ptr(),
                    input.len(),
                    ptr::null(),
                ),
                ERROR_COMPRESSION_STATE_UNINITIALIZED
            );
            assert_eq!(
                LZ4F_uncompressedUpdate(
                    cctx,
                    output.as_mut_ptr() as *mut c_void,
                    output.len(),
                    input.as_ptr() as *const c_void,
                    input.len(),
                    ptr::null(),
                ),
                ERROR_COMPRESSION_STATE_UNINITIALIZED
            );
            assert_eq!(
                LZ4F_flush(cctx, output.as_mut_ptr(), output.len(), ptr::null()),
                0
            );
            assert_eq!(
                LZ4F_compressEnd(cctx, output.as_mut_ptr(), output.len(), ptr::null()),
                4
            );

            let header_len =
                LZ4F_compressBegin(cctx, output.as_mut_ptr(), output.len(), ptr::null());
            assert_eq!(LZ4F_isError(header_len), 0);
            assert_eq!(
                LZ4F_compressEnd(
                    cctx,
                    output.as_mut_ptr().add(header_len),
                    output.len() - header_len,
                    ptr::null(),
                ),
                4
            );
            assert_eq!(
                LZ4F_compressEnd(cctx, output.as_mut_ptr(), output.len(), ptr::null()),
                4
            );
            LZ4F_freeCompressionContext(cctx);
        }
    }

    #[test]
    fn block_round_trip_repeated() {
        let input = b"Some data Some data Some data Some data";
        let mut compressed = vec![0u8; unsafe { LZ4_compressBound(input.len() as c_int) } as usize];
        let clen = unsafe {
            LZ4_compress_default(
                input.as_ptr() as *const c_char,
                compressed.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                compressed.len() as c_int,
            )
        };
        assert!(clen > 0);
        let mut output = vec![0u8; input.len()];
        let olen = unsafe {
            LZ4_decompress_safe(
                compressed.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                clen,
                output.len() as c_int,
            )
        };
        assert_eq!(olen as usize, input.len());
        assert_eq!(&output, input);
    }

    #[test]
    fn block_fast_accepts_null_empty_source_and_rejects_oversize() {
        unsafe {
            let mut dst = [0u8; 16];
            let empty_len = LZ4_compress_fast(
                ptr::null(),
                dst.as_mut_ptr() as *mut c_char,
                0,
                dst.len() as c_int,
                1,
            );
            assert_eq!(empty_len, 1);
            assert_eq!(dst[0], 0);

            assert_eq!(
                LZ4_compress_fast(
                    ptr::null(),
                    dst.as_mut_ptr() as *mut c_char,
                    1,
                    dst.len() as c_int,
                    1,
                ),
                0
            );

            let src = [0u8; 1];
            assert_eq!(
                LZ4_compress_fast(
                    src.as_ptr() as *const c_char,
                    dst.as_mut_ptr() as *mut c_char,
                    LZ4_MAX_INPUT_SIZE + 1,
                    dst.len() as c_int,
                    1,
                ),
                0
            );
        }
    }

    #[test]
    fn block_compressors_accept_null_for_empty_input() {
        unsafe {
            let fast = LZ4_createStream();
            let hc = LZ4_createStreamHC();
            let mut size = 0;
            let mut byte = 0xffu8;
            let dst = ptr::addr_of_mut!(byte).cast();
            macro_rules! empty_block {
                ($call:expr) => {{
                    byte = 0xff;
                    assert_eq!($call, 1, stringify!($call));
                    assert_eq!(byte, 0);
                    assert_eq!(size, 0);
                }};
            }
            empty_block!(LZ4_compress_destSize(ptr::null(), dst, &mut size, 1));
            empty_block!(LZ4_compress_destSize_extState(
                fast.cast(),
                ptr::null(),
                dst,
                &mut size,
                1,
                1
            ));
            empty_block!(LZ4_compress_fast_continue(fast, ptr::null(), dst, 0, 1, 1));
            empty_block!(LZ4_compress_HC(ptr::null(), dst, 0, 1, 9));
            empty_block!(LZ4_compress_HC_destSize(
                hc.cast(),
                ptr::null(),
                dst,
                &mut size,
                1,
                9
            ));
            empty_block!(LZ4_compress_HC_continue(hc, ptr::null(), dst, 0, 1));
            empty_block!(LZ4_compress_HC_continue_destSize(
                hc,
                ptr::null(),
                dst,
                &mut size,
                1
            ));
            size = 1;
            assert_eq!(LZ4_compress_destSize(ptr::null(), dst, &mut size, 1), 0);
            assert_eq!(
                LZ4_compress_HC_continue_destSize(hc, ptr::null(), dst, &mut size, 1),
                0
            );
            LZ4_freeStream(fast);
            LZ4_freeStreamHC(hc);
        }
    }

    #[test]
    fn dest_size_ext_state_clears_previous_dictionary() {
        unsafe {
            let stream = LZ4_createStream();
            let dict = [b'a'; 128];
            let mut out = [0u8; 128];
            for capacity in [16, 128] {
                assert_eq!(LZ4_loadDict(stream, dict.as_ptr().cast(), 128), 128);
                let mut size = 64;
                assert_eq!(
                    LZ4_compress_destSize_extState(
                        stream.cast(),
                        dict.as_ptr().cast(),
                        out.as_mut_ptr().cast(),
                        &mut size,
                        capacity,
                        1
                    ),
                    11
                );
                assert_eq!(size, 64);
                assert_eq!(LZ4_saveDict(stream, out.as_mut_ptr().cast(), 128), 0);
            }
            LZ4_freeStream(stream);
        }
    }

    #[test]
    fn acceleration_is_clamped_to_upstream_range() {
        assert_eq!(normalize_acceleration(c_int::MIN), 1);
        assert_eq!(normalize_acceleration(0), 1);
        assert_eq!(normalize_acceleration(4), 4);
        assert_eq!(normalize_acceleration(65_537), 65_537);
        assert_eq!(normalize_acceleration(65_538), 65_537);
        assert_eq!(normalize_acceleration(c_int::MAX), 65_537);
    }

    #[test]
    fn block_dest_size_and_ext_state_round_trip() {
        let input = b"dest-size-data-".repeat(2048);
        let bound = unsafe { LZ4_compressBound(input.len() as c_int) } as usize;
        let mut state = vec![0u8; LZ4_sizeofState() as usize];
        let mut compressed = vec![0u8; bound];
        let compressed_len = unsafe {
            LZ4_compress_fast_extState(
                state.as_mut_ptr() as *mut c_void,
                input.as_ptr() as *const c_char,
                compressed.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                compressed.len() as c_int,
                1,
            )
        };
        assert!(compressed_len > 0);
        assert!(state.iter().any(|&b| b != 0));

        let mut output = vec![0u8; input.len()];
        let output_len = unsafe {
            LZ4_decompress_safe(
                compressed.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                compressed_len,
                output.len() as c_int,
            )
        };
        assert_eq!(output_len as usize, input.len());
        assert_eq!(output, input);

        let mut src_size = input.len() as c_int;
        let mut tiny = vec![0u8; compressed_len as usize / 2];
        let tiny_len = unsafe {
            LZ4_compress_destSize(
                input.as_ptr() as *const c_char,
                tiny.as_mut_ptr() as *mut c_char,
                &mut src_size,
                tiny.len() as c_int,
            )
        };
        assert!(tiny_len > 0);
        assert!(src_size > 0);
        assert!(src_size < input.len() as c_int);

        let mut dest_state = vec![0u8; LZ4_sizeofState() as usize];
        src_size = input.len() as c_int;
        let null_state_len = unsafe {
            LZ4_compress_destSize_extState(
                std::ptr::null_mut(),
                input.as_ptr() as *const c_char,
                tiny.as_mut_ptr() as *mut c_char,
                &mut src_size,
                tiny.len() as c_int,
                1,
            )
        };
        assert_eq!(null_state_len, 0);

        let mut fast_accel4 = vec![0u8; bound];
        let fast_accel4_len = unsafe {
            LZ4_compress_fast(
                input.as_ptr() as *const c_char,
                fast_accel4.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                fast_accel4.len() as c_int,
                4,
            )
        };
        assert!(fast_accel4_len > 0);

        let mut dest_accel4 = vec![0u8; bound];
        src_size = input.len() as c_int;
        let dest_accel4_len = unsafe {
            LZ4_compress_destSize_extState(
                dest_state.as_mut_ptr() as *mut c_void,
                input.as_ptr() as *const c_char,
                dest_accel4.as_mut_ptr() as *mut c_char,
                &mut src_size,
                dest_accel4.len() as c_int,
                4,
            )
        };
        assert_eq!(src_size as usize, input.len());
        assert_eq!(dest_accel4_len, fast_accel4_len);
        assert!(dest_state.iter().any(|&b| b != 0));
        assert_eq!(
            &dest_accel4[..dest_accel4_len as usize],
            &fast_accel4[..fast_accel4_len as usize]
        );

        let mut fast_reset = vec![0u8; bound];
        let fast_reset_len = unsafe {
            LZ4_compress_fast_extState_fastReset(
                state.as_mut_ptr() as *mut c_void,
                input.as_ptr() as *const c_char,
                fast_reset.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                fast_reset.len() as c_int,
                4,
            )
        };
        assert_eq!(fast_reset_len, fast_accel4_len);
        assert_eq!(
            &fast_reset[..fast_reset_len as usize],
            &fast_accel4[..fast_accel4_len as usize]
        );

        let mut hc_state = vec![0u8; LZ4_sizeofStateHC() as usize];
        let hc_stream =
            unsafe { LZ4_initStreamHC(hc_state.as_mut_ptr() as *mut c_void, hc_state.len()) };
        assert!(!hc_stream.is_null());
        let mut hc_fast_reset = vec![0u8; bound];
        let hc_fast_reset_len = unsafe {
            LZ4_compress_HC_extStateHC_fastReset(
                hc_state.as_mut_ptr() as *mut c_void,
                input.as_ptr() as *const c_char,
                hc_fast_reset.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                hc_fast_reset.len() as c_int,
                9,
            )
        };
        assert!(hc_fast_reset_len > 0);
        output.fill(0);
        let hc_output_len = unsafe {
            LZ4_decompress_safe(
                hc_fast_reset.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                hc_fast_reset_len,
                output.len() as c_int,
            )
        };
        assert_eq!(hc_output_len as usize, input.len());
        assert_eq!(output, input);
    }

    #[test]
    fn fast_stream_compression_references_loaded_dictionary() {
        unsafe {
            let dict = b"abcdefghijklmnop".to_vec();
            let input = b"abcdefghijklmnop";
            let stream = LZ4_createStream();
            assert!(!stream.is_null());
            assert_eq!(
                LZ4_loadDict(stream, dict.as_ptr() as *const c_char, dict.len() as c_int),
                dict.len() as c_int
            );
            let mut compressed = vec![0u8; LZ4_compressBound(input.len() as c_int) as usize];
            let compressed_len = LZ4_compress_continue(
                stream,
                input.as_ptr() as *const c_char,
                compressed.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                compressed.len() as c_int,
            );
            assert!(compressed_len > 0);
            assert!((compressed_len as usize) < input.len() + 1);

            let mut saved = vec![0u8; dict.len() + input.len()];
            let saved_len = LZ4_saveDict(
                stream,
                saved.as_mut_ptr() as *mut c_char,
                saved.len() as c_int,
            );
            assert!(saved_len >= input.len() as c_int);
            LZ4_freeStream(stream);

            let mut output = vec![0u8; input.len()];
            let output_len = LZ4_decompress_safe_usingDict(
                compressed.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                compressed_len,
                output.len() as c_int,
                dict.as_ptr() as *const c_char,
                dict.len() as c_int,
            );
            assert_eq!(output_len as usize, input.len());
            assert_eq!(output, input);
        }
    }

    #[test]
    fn fast_stream_init_and_tiny_load_dict_match_upstream() {
        unsafe {
            let mut stream_storage = vec![0u8; LZ4_sizeofStreamState() as usize];
            assert!(LZ4_initStream(ptr::null_mut(), stream_storage.len()).is_null());
            assert!(LZ4_initStream(stream_storage.as_mut_ptr() as *mut c_void, 1).is_null());
            let stream = LZ4_initStream(
                stream_storage.as_mut_ptr() as *mut c_void,
                stream_storage.len(),
            );
            assert!(!stream.is_null());

            let dict = b"abcdefghijklmnop";
            for len in 0..HASH_UNIT {
                assert_eq!(
                    LZ4_loadDict(stream, dict.as_ptr() as *const c_char, len as c_int),
                    0,
                    "{len}"
                );
                assert_eq!(
                    LZ4_loadDictSlow(stream, dict.as_ptr() as *const c_char, len as c_int),
                    0,
                    "{len}"
                );
            }
            assert_eq!(
                LZ4_loadDict(stream, dict.as_ptr() as *const c_char, HASH_UNIT as c_int),
                HASH_UNIT as c_int
            );

            let mut hc_storage = vec![0u8; LZ4_sizeofStreamStateHC() as usize];
            assert!(LZ4_initStreamHC(ptr::null_mut(), hc_storage.len()).is_null());
            assert!(LZ4_initStreamHC(hc_storage.as_mut_ptr() as *mut c_void, 1).is_null());
            let hc_stream =
                LZ4_initStreamHC(hc_storage.as_mut_ptr() as *mut c_void, hc_storage.len());
            assert!(!hc_stream.is_null());
            for len in 0..HASH_UNIT {
                assert_eq!(
                    LZ4_loadDictHC(hc_stream, dict.as_ptr() as *const c_char, len as c_int),
                    len as c_int,
                    "{len}"
                );
            }
        }
    }

    #[test]
    fn hc_save_dict_treats_tiny_requested_dictionary_as_empty() {
        unsafe {
            let dict = b"abcdefghijklmnop";
            let stream = LZ4_createStreamHC();
            assert!(!stream.is_null());
            assert_eq!(
                LZ4_loadDictHC(stream, dict.as_ptr() as *const c_char, dict.len() as c_int),
                dict.len() as c_int
            );

            let mut saved = [0u8; 16];
            assert_eq!(
                LZ4_saveDictHC(stream, saved.as_mut_ptr() as *mut c_char, 3),
                0
            );
            assert_eq!(
                LZ4_saveDictHC(stream, saved.as_mut_ptr() as *mut c_char, 4),
                0
            );

            assert_eq!(
                LZ4_loadDictHC(stream, dict.as_ptr() as *const c_char, dict.len() as c_int),
                dict.len() as c_int
            );
            assert_eq!(
                LZ4_saveDictHC(stream, saved.as_mut_ptr() as *mut c_char, 4),
                4
            );
            assert_eq!(&saved[..4], &dict[dict.len() - 4..]);
            LZ4_freeStreamHC(stream);
        }
    }

    #[test]
    fn decoder_ring_buffer_size_matches_upstream_boundaries() {
        let overhead = (LZ4_DISTANCE_MAX + 1 + 14) as c_int;
        assert_eq!(LZ4_decoderRingBufferSize(-1), 0);
        assert_eq!(LZ4_decoderRingBufferSize(0), overhead + 16);
        assert_eq!(LZ4_decoderRingBufferSize(15), overhead + 16);
        assert_eq!(LZ4_decoderRingBufferSize(16), overhead + 16);
        assert_eq!(LZ4_decoderRingBufferSize(64 * 1024), overhead + 64 * 1024);
        assert_eq!(
            LZ4_decoderRingBufferSize(LZ4_MAX_INPUT_SIZE),
            overhead + LZ4_MAX_INPUT_SIZE
        );
        assert_eq!(LZ4_decoderRingBufferSize(LZ4_MAX_INPUT_SIZE + 1), 0);
    }

    #[test]
    fn fast_attach_dictionary_is_cleared_after_first_compression() {
        unsafe {
            let dict = b"abcdefghijklmnop0123456789";
            let first = b"zzzzzzzzzzzzzzzz";
            let second = b"abcdefghijklmnop0123456789";

            let dict_stream = LZ4_createStream();
            let work_stream = LZ4_createStream();
            assert!(!dict_stream.is_null());
            assert!(!work_stream.is_null());
            assert_eq!(
                LZ4_loadDict(
                    dict_stream,
                    dict.as_ptr() as *const c_char,
                    dict.len() as c_int
                ),
                dict.len() as c_int
            );
            LZ4_attach_dictionary(work_stream, dict_stream);

            let mut first_compressed = vec![0u8; LZ4_compressBound(first.len() as c_int) as usize];
            let first_len = LZ4_compress_fast_continue(
                work_stream,
                first.as_ptr() as *const c_char,
                first_compressed.as_mut_ptr() as *mut c_char,
                first.len() as c_int,
                first_compressed.len() as c_int,
                1,
            );
            assert!(first_len > 0);

            let mut second_compressed =
                vec![0u8; LZ4_compressBound(second.len() as c_int) as usize];
            let second_len = LZ4_compress_fast_continue(
                work_stream,
                second.as_ptr() as *const c_char,
                second_compressed.as_mut_ptr() as *mut c_char,
                second.len() as c_int,
                second_compressed.len() as c_int,
                1,
            );
            assert!(second_len > 0);

            let mut output = vec![0u8; second.len()];
            let output_len = LZ4_decompress_safe(
                second_compressed.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                second_len,
                output.len() as c_int,
            );
            assert_eq!(output_len, second.len() as c_int);
            assert_eq!(output, second);

            LZ4_freeStream(dict_stream);
            LZ4_freeStream(work_stream);
        }
    }

    #[test]
    fn hc_attach_dictionary_is_cleared_after_first_compression() {
        unsafe {
            let dict = b"abcdefghijklmnop0123456789";
            let first = b"zzzzzzzzzzzzzzzz";
            let second = b"abcdefghijklmnop0123456789";

            let dict_stream = LZ4_createStreamHC();
            let work_stream = LZ4_createStreamHC();
            assert!(!dict_stream.is_null());
            assert!(!work_stream.is_null());
            assert_eq!(
                LZ4_loadDictHC(
                    dict_stream,
                    dict.as_ptr() as *const c_char,
                    dict.len() as c_int
                ),
                dict.len() as c_int
            );
            LZ4_attach_HC_dictionary(work_stream, dict_stream);

            let mut first_compressed = vec![0u8; LZ4_compressBound(first.len() as c_int) as usize];
            let first_len = LZ4_compress_HC_continue(
                work_stream,
                first.as_ptr() as *const c_char,
                first_compressed.as_mut_ptr() as *mut c_char,
                first.len() as c_int,
                first_compressed.len() as c_int,
            );
            assert!(first_len > 0);

            let mut second_compressed =
                vec![0u8; LZ4_compressBound(second.len() as c_int) as usize];
            let second_len = LZ4_compress_HC_continue(
                work_stream,
                second.as_ptr() as *const c_char,
                second_compressed.as_mut_ptr() as *mut c_char,
                second.len() as c_int,
                second_compressed.len() as c_int,
            );
            assert!(second_len > 0);

            let mut output = vec![0u8; second.len()];
            let output_len = LZ4_decompress_safe_usingDict(
                second_compressed.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                second_len,
                output.len() as c_int,
                first.as_ptr() as *const c_char,
                first.len() as c_int,
            );
            assert_eq!(output_len, second.len() as c_int);
            assert_eq!(output, second);

            LZ4_freeStreamHC(dict_stream);
            LZ4_freeStreamHC(work_stream);
        }
    }

    #[test]
    fn hc_deprecated_continue_uses_stream_dictionary_and_updates_history() {
        unsafe {
            let dict = b"abcdefghijklmnop0123456789";
            let input = b"abcdefghijklmnop0123456789";
            let stream = LZ4_createStreamHC();
            assert!(!stream.is_null());
            assert_eq!(
                LZ4_loadDictHC(stream, dict.as_ptr() as *const c_char, dict.len() as c_int),
                dict.len() as c_int
            );

            let mut compressed = vec![0u8; LZ4_compressBound(input.len() as c_int) as usize];
            let compressed_len = LZ4_compressHC2_continue(
                stream as *mut c_void,
                input.as_ptr() as *const c_char,
                compressed.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                9,
            );
            assert!(compressed_len > 0);
            assert!((compressed_len as usize) < input.len());

            let mut output = vec![0u8; input.len()];
            let output_len = LZ4_decompress_safe_usingDict(
                compressed.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                compressed_len,
                output.len() as c_int,
                dict.as_ptr() as *const c_char,
                dict.len() as c_int,
            );
            assert_eq!(output_len, input.len() as c_int);
            assert_eq!(output, input);

            let mut saved = [0u8; 64];
            let saved_len = LZ4_saveDictHC(
                stream,
                saved.as_mut_ptr() as *mut c_char,
                saved.len() as c_int,
            );
            assert!(saved_len >= input.len() as c_int);
            let saved_len = saved_len as usize;
            assert_eq!(&saved[saved_len - input.len()..saved_len], input);
            LZ4_freeStreamHC(stream);
        }
    }

    #[test]
    fn hc_favor_decompression_speed_matches_upstream_repeated_bytes() {
        unsafe {
            let input = vec![b'a'; 4096];
            let bound = LZ4_compressBound(input.len() as c_int);
            let stream = LZ4_createStreamHC();
            assert!(!stream.is_null());
            LZ4_setCompressionLevel(stream, 10);

            let mut normal = vec![0u8; bound as usize];
            let normal_len = LZ4_compress_HC_continue(
                stream,
                input.as_ptr() as *const c_char,
                normal.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                normal.len() as c_int,
            );
            assert!(normal_len > 0);
            assert!(block_has_offset_below(&normal[..normal_len as usize], 8));

            LZ4_resetStreamHC_fast(stream, 10);
            LZ4_favorDecompressionSpeed(stream, 1);
            let mut favored = vec![0u8; bound as usize];
            let favored_len = LZ4_compress_HC_continue(
                stream,
                input.as_ptr() as *const c_char,
                favored.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                favored.len() as c_int,
            );
            assert!(favored_len > 0);
            assert!(favored_len >= normal_len);
            // Upstream still finds a distance-two match via its pattern search.
            assert_eq!(&favored[..5], &[0x2f, b'a', b'a', 2, 0]);

            LZ4_resetStreamHC(stream, 10);
            let mut reset = vec![0u8; bound as usize];
            let reset_len = LZ4_compress_HC_continue(
                stream,
                input.as_ptr() as *const c_char,
                reset.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                reset.len() as c_int,
            );
            LZ4_freeStreamHC(stream);

            assert_eq!(reset_len, normal_len);
            assert_eq!(&reset[..reset_len as usize], &normal[..normal_len as usize]);
            assert!(block_has_offset_below(&reset[..reset_len as usize], 8));

            let mut output = vec![0u8; input.len()];
            let output_len = LZ4_decompress_safe(
                favored.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                favored_len,
                output.len() as c_int,
            );
            assert_eq!(output_len as usize, input.len());
            assert_eq!(output, input);
        }
    }

    #[test]
    fn fast_obsolete_slide_input_buffer_reports_saved_dictionary() {
        unsafe {
            let input = b"slide-input-buffer-dictionary".repeat(4);
            let stream = LZ4_createStream();
            assert!(!stream.is_null());
            assert!(LZ4_slideInputBuffer(stream as *mut c_void).is_null());

            let mut compressed = vec![0u8; LZ4_compressBound(input.len() as c_int) as usize];
            let compressed_len = LZ4_compress_fast_continue(
                stream,
                input.as_ptr() as *const c_char,
                compressed.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                compressed.len() as c_int,
                1,
            );
            assert!(compressed_len > 0);

            let ptr = LZ4_slideInputBuffer(stream as *mut c_void);
            assert!(!ptr.is_null());
            let saved = slice::from_raw_parts(ptr as *const u8, input.len());
            assert_eq!(saved, input);
            LZ4_freeStream(stream);
        }
    }

    #[test]
    fn fast_deprecated_state_wrappers_round_trip_and_reset() {
        unsafe {
            let input = b"deprecated-fast-state-wrapper-".repeat(2048);
            let bound = LZ4_compressBound(input.len() as c_int) as usize;
            let state_size = LZ4_sizeofStreamState();
            assert!(state_size > 0);
            let mut state = vec![0u8; state_size as usize];

            assert_eq!(
                LZ4_resetStreamState(
                    state.as_mut_ptr() as *mut c_void,
                    input.as_ptr() as *mut c_char,
                ),
                0
            );
            assert!(LZ4_slideInputBuffer(state.as_mut_ptr() as *mut c_void).is_null());

            let mut compressed = vec![0u8; bound];
            let compressed_len = LZ4_compress_withState(
                state.as_mut_ptr() as *mut c_void,
                input.as_ptr() as *const c_char,
                compressed.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
            );
            assert!(compressed_len > 0);

            let mut output = vec![0u8; input.len()];
            let output_len = LZ4_decompress_safe(
                compressed.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                compressed_len,
                output.len() as c_int,
            );
            assert_eq!(output_len as usize, input.len());
            assert_eq!(output, input);

            assert_eq!(
                LZ4_resetStreamState(state.as_mut_ptr() as *mut c_void, ptr::null_mut(),),
                0
            );
            let mut limited = vec![0u8; compressed_len as usize];
            let limited_len = LZ4_compress_limitedOutput_withState(
                state.as_mut_ptr() as *mut c_void,
                input.as_ptr() as *const c_char,
                limited.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                limited.len() as c_int,
            );
            assert!(limited_len > 0);

            output.fill(0);
            let output_len = LZ4_decompress_safe(
                limited.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                limited_len,
                output.len() as c_int,
            );
            assert_eq!(output_len as usize, input.len());
            assert_eq!(output, input);

            let obsolete = LZ4_create(ptr::null_mut());
            assert!(!obsolete.is_null());
            assert_eq!(LZ4_freeStream(obsolete as *mut LZ4StreamEncode), 0);
        }
    }

    #[test]
    fn hc_obsolete_slide_input_buffer_clears_history() {
        unsafe {
            let dict = b"abcdefghijklmnop0123456789";
            let stream = LZ4_createStreamHC();
            assert!(!stream.is_null());
            assert!(LZ4_slideInputBufferHC(stream as *mut c_void).is_null());
            assert_eq!(
                LZ4_loadDictHC(stream, dict.as_ptr() as *const c_char, dict.len() as c_int),
                dict.len() as c_int
            );

            let ptr = LZ4_slideInputBufferHC(stream as *mut c_void);
            assert!(!ptr.is_null());

            let mut compressed = vec![0u8; LZ4_compressBound(dict.len() as c_int) as usize];
            let compressed_len = LZ4_compress_HC_continue(
                stream,
                dict.as_ptr() as *const c_char,
                compressed.as_mut_ptr() as *mut c_char,
                dict.len() as c_int,
                compressed.len() as c_int,
            );
            assert!(compressed_len > 0);

            let mut output = vec![0u8; dict.len()];
            let output_len = LZ4_decompress_safe(
                compressed.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                compressed_len,
                output.len() as c_int,
            );
            assert_eq!(output_len, dict.len() as c_int);
            assert_eq!(output, dict);
            LZ4_freeStreamHC(stream);
        }
    }

    #[test]
    fn decompress_safe_partial_returns_prefix() {
        let input = b"partial output data ".repeat(1024);
        let bound = unsafe { LZ4_compressBound(input.len() as c_int) } as usize;
        let mut compressed = vec![0u8; bound];
        let compressed_len = unsafe {
            LZ4_compress_default(
                input.as_ptr() as *const c_char,
                compressed.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                compressed.len() as c_int,
            )
        };
        assert!(compressed_len > 0);
        let target = 1234usize;
        let mut output = vec![0u8; input.len()];
        let output_len = unsafe {
            LZ4_decompress_safe_partial(
                compressed.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                compressed_len,
                target as c_int,
                output.len() as c_int,
            )
        };
        assert_eq!(output_len as usize, target);
        assert_eq!(&output[..target], &input[..target]);
    }

    #[test]
    fn decompress_safe_rejects_block_ending_in_match() {
        let compressed = [0x15, b'a', 0x01, 0x00];
        let mut output = vec![0u8; 10];

        let output_len = unsafe {
            LZ4_decompress_safe(
                compressed.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                compressed.len() as c_int,
                output.len() as c_int,
            )
        };
        assert_eq!(output_len, -2);

        let dict_compressed = [0x02u8, 0x03, 0x00];
        let dict = b"abc";
        let mut dict_output = vec![0u8; 6];
        let dict_output_len = unsafe {
            LZ4_decompress_safe_usingDict(
                dict_compressed.as_ptr() as *const c_char,
                dict_output.as_mut_ptr() as *mut c_char,
                dict_compressed.len() as c_int,
                dict_output.len() as c_int,
                dict.as_ptr() as *const c_char,
                dict.len() as c_int,
            )
        };
        assert_eq!(dict_output_len, -2);
    }

    #[test]
    fn decompress_safe_partial_clamps_target_to_capacity() {
        let compressed = [
            0xa0, b'a', b'b', b'c', b'd', b'e', b'f', b'g', b'h', b'i', b'j',
        ];
        let mut output = vec![0u8; 5];

        let output_len = unsafe {
            LZ4_decompress_safe_partial(
                compressed.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                compressed.len() as c_int,
                10,
                output.len() as c_int,
            )
        };
        assert_eq!(output_len, output.len() as c_int);
        assert_eq!(&output, b"abcde");

        let dict_compressed = [0x02u8, 0x03, 0x00, 0x50, 1, 2, 3, 4, 5];
        let dict = b"abc";
        let mut dict_output = vec![0u8; 4];
        let dict_output_len = unsafe {
            LZ4_decompress_safe_partial_usingDict(
                dict_compressed.as_ptr() as *const c_char,
                dict_output.as_mut_ptr() as *mut c_char,
                dict_compressed.len() as c_int,
                9,
                dict_output.len() as c_int,
                dict.as_ptr() as *const c_char,
                dict.len() as c_int,
            )
        };
        assert_eq!(dict_output_len, dict_output.len() as c_int);
        assert_eq!(&dict_output, b"abca");
    }

    #[test]
    fn decompress_fast_returns_consumed_bytes() {
        let input = b"fast decode consumed bytes ".repeat(256);
        let bound = unsafe { LZ4_compressBound(input.len() as c_int) } as usize;
        let mut compressed = vec![0u8; bound];
        let compressed_len = unsafe {
            LZ4_compress_default(
                input.as_ptr() as *const c_char,
                compressed.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                compressed.len() as c_int,
            )
        };
        assert!(compressed_len > 0);
        let mut output = vec![0u8; input.len()];
        let consumed = unsafe {
            LZ4_decompress_fast(
                compressed.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                output.len() as c_int,
            )
        };
        assert!(consumed > 0);
        assert!(consumed <= compressed_len);
        assert_eq!(output, input);

        let dict = b"abc";
        let dict_compressed = [0x30, b'x', b'y', b'z'];
        let mut dict_output = vec![0u8; 3];
        let consumed = unsafe {
            LZ4_decompress_fast_usingDict(
                dict_compressed.as_ptr() as *const c_char,
                dict_output.as_mut_ptr() as *mut c_char,
                dict_output.len() as c_int,
                dict.as_ptr() as *const c_char,
                dict.len() as c_int,
            )
        };
        assert_eq!(consumed, dict_compressed.len() as c_int);
        assert_eq!(dict_output, b"xyz");
    }

    #[test]
    fn decodes_known_empty_block() {
        let compressed = [0u8];
        let mut output = [];
        let len = unsafe {
            LZ4_decompress_safe(
                compressed.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                compressed.len() as c_int,
                2,
            )
        };
        assert_eq!(len, 0);
    }

    #[test]
    fn xxh32_keeps_long_input_state_across_four_gib() {
        // Reference digest from xxhash.c with total_len_32=0xfffffff0 and large_len=1.
        let mut hash = XxHash32::new(0);
        hash.total = u32::MAX as u64 - 15;
        hash.update(&[0; 16]);
        assert_eq!(hash.digest(), 0x66da98cd);
    }

    #[test]
    fn streaming_decode_keeps_only_the_previous_prefix_on_buffer_switch() {
        unsafe {
            for second in [8, 50] {
                let stream = LZ4_createStreamDecode();
                let mut out = [0u8; 128];
                let mut decode = |offset: usize, block: &[u8]| {
                    LZ4_decompress_safe_continue(
                        stream,
                        block.as_ptr().cast(),
                        out.as_mut_ptr().add(offset).cast(),
                        block.len() as c_int,
                        16,
                    )
                };
                assert_eq!(decode(0, b"\x80abcdefgh"), 8);
                assert_eq!(
                    LZ4_decompress_safe_continue(
                        stream,
                        b"\0".as_ptr().cast(),
                        ptr::null_mut(),
                        1,
                        0
                    ),
                    0
                );
                assert_eq!(decode(second, b"\x80ijklmnop"), 8);
                let n = decode(100, b"\x03\x10\x00\x50uvwxy");
                if second == 8 {
                    assert_eq!(n, 12);
                    assert_eq!(&out[100..112], b"abcdefguvwxy");
                } else {
                    assert_eq!(n, -4);
                }
                LZ4_freeStreamDecode(stream);
            }
        }
    }

    #[test]
    fn streaming_decode_uses_dictionary() {
        unsafe {
            let compressed = [0x08, 0x03, 0x00, 0x50, b'a', b'b', b'c', b'd', b'e'];
            let expected = b"abcabcabcabcabcde";
            let mut direct = vec![0u8; expected.len()];
            assert_eq!(
                decompress_block_with_dict(&compressed, &mut direct, b"abc"),
                Some(expected.len())
            );
            let dict = b"abc";
            let mut using_dict = vec![0u8; expected.len()];
            let using_dict_len = LZ4_decompress_safe_usingDict(
                compressed.as_ptr() as *const c_char,
                using_dict.as_mut_ptr() as *mut c_char,
                compressed.len() as c_int,
                using_dict.len() as c_int,
                dict.as_ptr() as *const c_char,
                dict.len() as c_int,
            );
            assert_eq!(using_dict_len, using_dict.len() as c_int);
            assert_eq!(using_dict, expected);

            let stream = LZ4_createStreamDecode();
            assert!(!stream.is_null());
            assert_eq!(
                LZ4_setStreamDecode(stream, dict.as_ptr() as *const c_char, dict.len() as c_int),
                1
            );
            let mut output = vec![0u8; expected.len()];
            let len = LZ4_decompress_safe_continue(
                stream,
                compressed.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                compressed.len() as c_int,
                output.len() as c_int,
            );
            assert_eq!(len, output.len() as c_int);
            assert_eq!(output, expected);
            LZ4_freeStreamDecode(stream);
        }
    }

    #[test]
    fn decompress_match_copy_handles_small_overlap() {
        let compressed = [0x15, b'a', 0x01, 0x00, 0x50, b'b', b'c', b'd', b'e', b'f'];
        let mut output = vec![0u8; 15];

        assert_eq!(decompress_block(&compressed, &mut output), Some(15));
        assert_eq!(&output[..10], &[b'a'; 10]);
        assert_eq!(&output[10..], b"bcdef");

        let mut partial = vec![0u8; 10];
        assert_eq!(
            decompress_block_partial(&compressed, &mut partial, 7),
            Some(7)
        );
        assert_eq!(&partial[..7], b"aaaaaaa");
    }

    #[test]
    fn decompress_match_copy_spans_dictionary_and_prefix() {
        let compressed = [
            0x24, b'd', b'e', 0x04, 0x00, 0x50, b'f', b'g', b'h', b'i', b'j',
        ];
        let mut output = vec![0u8; 15];

        assert_eq!(
            decompress_block_with_dict(&compressed, &mut output, b"abc"),
            Some(15)
        );
        assert_eq!(output, b"debcdebcdefghij");

        let mut fast_output = vec![0u8; 15];
        let consumed = unsafe {
            LZ4_decompress_fast_usingDict(
                compressed.as_ptr() as *const c_char,
                fast_output.as_mut_ptr() as *mut c_char,
                fast_output.len() as c_int,
                b"abc".as_ptr() as *const c_char,
                3,
            )
        };
        assert_eq!(consumed, compressed.len() as c_int);
        assert_eq!(fast_output, b"debcdebcdefghij");
    }

    #[test]
    fn frame_round_trip_raw_blocks() {
        unsafe {
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::ChecksumEnabled,
                    frame_type: FrameType::Frame,
                    content_size: 0,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::BlockChecksumEnabled,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let input = b"frame data";
            let mut encoded = vec![0u8; 128];
            let mut pos = LZ4F_compressBegin(cctx, encoded.as_mut_ptr(), encoded.len(), &prefs);
            pos += LZ4F_compressUpdate(
                cctx,
                encoded.as_mut_ptr().add(pos),
                encoded.len() - pos,
                input.as_ptr(),
                input.len(),
                ptr::null(),
            );
            pos += LZ4F_compressEnd(
                cctx,
                encoded.as_mut_ptr().add(pos),
                encoded.len() - pos,
                ptr::null(),
            );
            encoded.truncate(pos);
            LZ4F_freeCompressionContext(cctx);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut out = vec![0u8; input.len()];
            let mut dst_size = out.len();
            let mut src_size = encoded.len();
            let code = LZ4F_decompress(
                dctx,
                out.as_mut_ptr(),
                &mut dst_size,
                encoded.as_ptr(),
                &mut src_size,
                ptr::null(),
            );
            assert!(!LZ4F_isError(code).eq(&1));
            assert_eq!(dst_size, input.len());
            assert_eq!(&out, input);
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    #[test]
    fn frame_rejects_block_larger_than_declared_max_size() {
        unsafe {
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: 0,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let mut header = vec![0u8; 32];
            let header_len = LZ4F_compressBegin(cctx, header.as_mut_ptr(), header.len(), &prefs);
            assert_eq!(LZ4F_isError(header_len), 0);
            header.truncate(header_len);
            LZ4F_freeCompressionContext(cctx);

            let too_large_block_len = (64 * 1024 + 1u32).to_le_bytes();
            let mut encoded = header.clone();
            encoded.extend_from_slice(&too_large_block_len);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut out = [0u8; 1];
            let mut dst_size = out.len();
            let mut src_size = encoded.len();
            let code = LZ4F_decompress(
                dctx,
                out.as_mut_ptr(),
                &mut dst_size,
                encoded.as_ptr(),
                &mut src_size,
                ptr::null(),
            );
            assert_eq!(code, ERROR_MAX_BLOCK_SIZE_INVALID);
            LZ4F_freeDecompressionContext(dctx);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut empty_dst_size = 0usize;
            let mut header_src_size = header.len();
            let hint = LZ4F_decompress(
                dctx,
                ptr::null_mut(),
                &mut empty_dst_size,
                header.as_ptr(),
                &mut header_src_size,
                ptr::null(),
            );
            assert_eq!(LZ4F_isError(hint), 0);

            let mut dst_size = out.len();
            let mut src_size = too_large_block_len.len();
            let code = LZ4F_decompress(
                dctx,
                out.as_mut_ptr(),
                &mut dst_size,
                too_large_block_len.as_ptr(),
                &mut src_size,
                ptr::null(),
            );
            assert_eq!(code, ERROR_MAX_BLOCK_SIZE_INVALID);
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    #[test]
    fn frame_uncompressed_update_splits_large_raw_blocks() {
        unsafe {
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::ChecksumEnabled,
                    frame_type: FrameType::Frame,
                    content_size: 0,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::BlockChecksumEnabled,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let input = patterned_hc_input(150_000);
            let mut encoded = vec![0u8; LZ4F_compressBound(input.len(), &prefs) + 32];
            let mut pos = LZ4F_compressBegin(cctx, encoded.as_mut_ptr(), encoded.len(), &prefs);
            let update = LZ4F_uncompressedUpdate(
                cctx,
                encoded.as_mut_ptr().add(pos) as *mut c_void,
                encoded.len() - pos,
                input.as_ptr() as *const c_void,
                input.len(),
                ptr::null(),
            );
            assert_eq!(LZ4F_isError(update), 0);
            let first_header = u32::from_le_bytes(encoded[pos..pos + 4].try_into().unwrap());
            assert_eq!(first_header, 0x8000_0000 | (64 * 1024));
            let second_pos = pos + 4 + 64 * 1024 + 4;
            let second_header =
                u32::from_le_bytes(encoded[second_pos..second_pos + 4].try_into().unwrap());
            assert_eq!(second_header, 0x8000_0000 | (64 * 1024));
            pos += update;
            pos += LZ4F_compressEnd(
                cctx,
                encoded.as_mut_ptr().add(pos),
                encoded.len() - pos,
                ptr::null(),
            );
            encoded.truncate(pos);
            LZ4F_freeCompressionContext(cctx);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut output = vec![0u8; input.len()];
            let mut src_offset = 0usize;
            let mut dst_offset = 0usize;
            loop {
                let mut src_size = encoded.len() - src_offset;
                let mut dst_size = output.len() - dst_offset;
                let code = LZ4F_decompress(
                    dctx,
                    output[dst_offset..].as_mut_ptr(),
                    &mut dst_size,
                    encoded.as_ptr().add(src_offset),
                    &mut src_size,
                    ptr::null(),
                );
                assert_eq!(LZ4F_isError(code), 0);
                src_offset += src_size;
                dst_offset += dst_size;
                if code == 0 {
                    break;
                }
            }
            assert_eq!(output, input);
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    #[test]
    fn frame_single_call_compress_round_trip() {
        unsafe {
            assert_eq!(LZ4F_getVersion(), LZ4F_VERSION);
            assert_eq!(LZ4F_compressionLevel_max(), LZ4HC_CLEVEL_MAX);
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Linked,
                    content_checksum_flag: ContentChecksum::ChecksumEnabled,
                    frame_type: FrameType::Frame,
                    content_size: 0,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::BlockChecksumEnabled,
                },
                compression_level: 9,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let input = b"single call frame compression ".repeat(512);
            let bound = LZ4F_compressFrameBound(input.len(), &prefs);
            let mut encoded = vec![0u8; bound];
            let encoded_len = LZ4F_compressFrame(
                encoded.as_mut_ptr() as *mut c_void,
                encoded.len(),
                input.as_ptr() as *const c_void,
                input.len(),
                &prefs,
            );
            assert_eq!(LZ4F_isError(encoded_len), 0);
            encoded.truncate(encoded_len);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut output = vec![0u8; input.len()];
            let mut src_offset = 0usize;
            let mut dst_offset = 0usize;
            loop {
                let mut src_size = encoded.len() - src_offset;
                let mut dst_size = output.len() - dst_offset;
                let code = LZ4F_decompress(
                    dctx,
                    output[dst_offset..].as_mut_ptr(),
                    &mut dst_size,
                    encoded.as_ptr().add(src_offset),
                    &mut src_size,
                    ptr::null(),
                );
                assert_eq!(LZ4F_isError(code), 0);
                src_offset += src_size;
                dst_offset += dst_size;
                if code == 0 {
                    break;
                }
            }
            assert_eq!(dst_offset, output.len());
            assert_eq!(output, input);
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    #[test]
    fn frame_header_size_reports_expected_lengths() {
        unsafe {
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::ChecksumEnabled,
                    frame_type: FrameType::Frame,
                    content_size: 123,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let mut encoded = vec![0u8; 32];
            let header_len = LZ4F_compressBegin(cctx, encoded.as_mut_ptr(), encoded.len(), &prefs);
            assert_eq!(
                LZ4F_headerSize(encoded.as_ptr() as *const c_void, 5),
                header_len
            );
            assert_eq!(
                LZ4F_headerSize(encoded.as_ptr() as *const c_void, 4),
                ERROR_BAD_HEADER
            );
            assert_eq!(LZ4F_headerSize(ptr::null(), 5), ERROR_SRC_PTR_WRONG);
            let bad_magic = [0u8; 5];
            assert_eq!(
                LZ4F_headerSize(bad_magic.as_ptr() as *const c_void, bad_magic.len()),
                ERROR_FRAME_TYPE_UNKNOWN
            );
            LZ4F_freeCompressionContext(cctx);

            let dict_prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: 0,
                    dict_id: 0x11,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let header_len =
                LZ4F_compressBegin(cctx, encoded.as_mut_ptr(), encoded.len(), &dict_prefs);
            assert_eq!(header_len, 11);
            assert_eq!(
                LZ4F_headerSize(encoded.as_ptr() as *const c_void, 5),
                header_len
            );
            LZ4F_freeCompressionContext(cctx);

            let full_prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max4MB,
                    block_mode: BlockMode::Linked,
                    content_checksum_flag: ContentChecksum::ChecksumEnabled,
                    frame_type: FrameType::Frame,
                    content_size: 123,
                    dict_id: 0x22,
                    block_checksum_flag: BlockChecksum::BlockChecksumEnabled,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let header_len =
                LZ4F_compressBegin(cctx, encoded.as_mut_ptr(), encoded.len(), &full_prefs);
            assert_eq!(header_len, 19);
            assert_eq!(
                LZ4F_headerSize(encoded.as_ptr() as *const c_void, 5),
                header_len
            );
            LZ4F_freeCompressionContext(cctx);

            let mut skippable = Vec::new();
            skippable.extend_from_slice(&LZ4F_SKIPPABLE_MAGIC_MIN.to_le_bytes());
            skippable.extend_from_slice(&0u32.to_le_bytes());
            assert_eq!(
                LZ4F_headerSize(skippable.as_ptr() as *const c_void, skippable.len()),
                8
            );
        }
    }

    #[test]
    fn frame_header_preserves_dict_id_and_rejects_reserved_bits() {
        unsafe {
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max256KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: 0,
                    dict_id: 0x1234_abcd,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let mut encoded = vec![0u8; 32];
            let header_len = LZ4F_compressBegin(cctx, encoded.as_mut_ptr(), encoded.len(), &prefs);
            assert_eq!(header_len, 11);
            assert_eq!(encoded[4] & 0x01, 0x01);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut info = LZ4FFrameInfo {
                block_size_id: BlockSize::Default,
                block_mode: BlockMode::Linked,
                content_checksum_flag: ContentChecksum::ChecksumEnabled,
                frame_type: FrameType::SkippableFrame,
                content_size: 1,
                dict_id: 0,
                block_checksum_flag: BlockChecksum::BlockChecksumEnabled,
            };
            let mut src_size = header_len;
            assert_eq!(
                LZ4F_getFrameInfo(dctx, &mut info, encoded.as_ptr(), &mut src_size),
                LZ4F_BH_SIZE
            );
            assert_eq!(src_size, header_len);
            assert_eq!(info.dict_id, 0x1234_abcd);
            assert!(matches!(info.block_size_id, BlockSize::Max256KB));
            LZ4F_freeDecompressionContext(dctx);

            let mut bad_flg = encoded[..header_len].to_vec();
            bad_flg[4] |= 0x02;
            let hc = (xxhash32(&bad_flg[4..header_len - 1], 0) >> 8) as u8;
            bad_flg[header_len - 1] = hc;
            let mut bad_size = bad_flg.len();
            assert_eq!(
                LZ4F_getFrameInfo(
                    LZ4FDecompressionContext(ptr::null_mut()),
                    ptr::null_mut(),
                    ptr::null(),
                    ptr::null_mut(),
                ),
                ERROR_PARAMETER_NULL
            );
            let mut dctx_bad = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(
                LZ4F_createDecompressionContext(&mut dctx_bad, LZ4F_VERSION),
                0
            );
            assert_eq!(
                LZ4F_getFrameInfo(dctx_bad, &mut info, bad_flg.as_ptr(), &mut bad_size),
                ERROR_RESERVED_FLAG_SET
            );

            let mut bad_bd = encoded[..header_len].to_vec();
            bad_bd[5] |= 0x01;
            let hc = (xxhash32(&bad_bd[4..header_len - 1], 0) >> 8) as u8;
            bad_bd[header_len - 1] = hc;
            bad_size = bad_bd.len();
            assert_eq!(
                LZ4F_getFrameInfo(dctx_bad, &mut info, bad_bd.as_ptr(), &mut bad_size),
                ERROR_RESERVED_FLAG_SET
            );

            let mut bad_version = encoded[..header_len].to_vec();
            bad_version[4] = (bad_version[4] & !0xC0) | 0x80;
            let hc = (xxhash32(&bad_version[4..header_len - 1], 0) >> 8) as u8;
            bad_version[header_len - 1] = hc;
            bad_size = bad_version.len();
            assert_eq!(
                LZ4F_getFrameInfo(dctx_bad, &mut info, bad_version.as_ptr(), &mut bad_size),
                ERROR_HEADER_VERSION_WRONG
            );
            let mut dst = [0u8; 1];
            let mut dst_size = dst.len();
            let mut src_size = bad_version.len();
            assert_eq!(
                LZ4F_decompress(
                    dctx_bad,
                    dst.as_mut_ptr(),
                    &mut dst_size,
                    bad_version.as_ptr(),
                    &mut src_size,
                    ptr::null(),
                ),
                ERROR_HEADER_VERSION_WRONG
            );

            LZ4F_resetDecompressionContext(dctx_bad);
            let mut bad_block_size = encoded[..header_len].to_vec();
            bad_block_size[5] = (bad_block_size[5] & 0x0f) | (3 << 4);
            let hc = (xxhash32(&bad_block_size[4..header_len - 1], 0) >> 8) as u8;
            bad_block_size[header_len - 1] = hc;
            bad_size = bad_block_size.len();
            assert_eq!(
                LZ4F_getFrameInfo(dctx_bad, &mut info, bad_block_size.as_ptr(), &mut bad_size),
                ERROR_MAX_BLOCK_SIZE_INVALID
            );
            let mut dst_size = dst.len();
            let mut src_size = bad_block_size.len();
            assert_eq!(
                LZ4F_decompress(
                    dctx_bad,
                    dst.as_mut_ptr(),
                    &mut dst_size,
                    bad_block_size.as_ptr(),
                    &mut src_size,
                    ptr::null(),
                ),
                ERROR_MAX_BLOCK_SIZE_INVALID
            );

            LZ4F_resetDecompressionContext(dctx_bad);
            let mut bad_magic = encoded[..header_len].to_vec();
            bad_magic[..4].copy_from_slice(b"bad!");
            bad_size = bad_magic.len();
            assert_eq!(
                LZ4F_getFrameInfo(dctx_bad, &mut info, bad_magic.as_ptr(), &mut bad_size),
                ERROR_FRAME_TYPE_UNKNOWN
            );
            assert_eq!(bad_size, 0);
            let mut dst_size = dst.len();
            let mut src_size = bad_magic.len();
            assert_eq!(
                LZ4F_decompress(
                    dctx_bad,
                    dst.as_mut_ptr(),
                    &mut dst_size,
                    bad_magic.as_ptr(),
                    &mut src_size,
                    ptr::null(),
                ),
                ERROR_FRAME_TYPE_UNKNOWN
            );
            LZ4F_freeDecompressionContext(dctx_bad);
            LZ4F_freeCompressionContext(cctx);
        }
    }

    #[test]
    fn frame_info_errors_zero_consumed_and_preserve_context() {
        unsafe {
            let input = b"context survives bad frame info";
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: input.len() as u64,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let mut encoded = vec![0u8; LZ4F_compressBound(input.len(), &prefs) + 32];
            let encoded_len = LZ4F_compressFrame(
                encoded.as_mut_ptr() as *mut c_void,
                encoded.len(),
                input.as_ptr() as *const c_void,
                input.len(),
                &prefs,
            );
            assert_eq!(LZ4F_isError(encoded_len), 0);
            encoded.truncate(encoded_len);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut info = LZ4FFrameInfo {
                block_size_id: BlockSize::Default,
                block_mode: BlockMode::Linked,
                content_checksum_flag: ContentChecksum::ChecksumEnabled,
                frame_type: FrameType::SkippableFrame,
                content_size: 99,
                dict_id: 99,
                block_checksum_flag: BlockChecksum::BlockChecksumEnabled,
            };
            let mut short_size = 6usize;
            assert_eq!(
                LZ4F_getFrameInfo(dctx, &mut info, encoded.as_ptr(), &mut short_size),
                ERROR_BAD_HEADER
            );
            assert_eq!(short_size, 0);
            assert!(matches!(info.frame_type, FrameType::SkippableFrame));

            let mut consumed = encoded.len();
            assert_eq!(
                LZ4F_getFrameInfo(dctx, &mut info, encoded.as_ptr(), &mut consumed),
                LZ4F_BH_SIZE
            );
            assert_eq!(consumed, 15);

            let mut output = vec![0u8; input.len()];
            let mut src_size = encoded.len() - consumed;
            let mut dst_size = output.len();
            let code = LZ4F_decompress(
                dctx,
                output.as_mut_ptr(),
                &mut dst_size,
                encoded.as_ptr().add(consumed),
                &mut src_size,
                ptr::null(),
            );
            assert_eq!(LZ4F_isError(code), 0);
            assert_eq!(output, input);
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    #[test]
    fn frame_info_rejects_context_after_partial_header_decode_started() {
        unsafe {
            let input = b"partial header get frame info";
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: input.len() as u64,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let mut encoded = vec![0u8; LZ4F_compressBound(input.len(), &prefs) + 32];
            let encoded_len = LZ4F_compressFrame(
                encoded.as_mut_ptr() as *mut c_void,
                encoded.len(),
                input.as_ptr() as *const c_void,
                input.len(),
                &prefs,
            );
            assert_eq!(LZ4F_isError(encoded_len), 0);
            encoded.truncate(encoded_len);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut output = [0u8; 1];
            let mut src_size = 5usize;
            let mut dst_size = output.len();
            let hint = LZ4F_decompress(
                dctx,
                output.as_mut_ptr(),
                &mut dst_size,
                encoded.as_ptr(),
                &mut src_size,
                ptr::null(),
            );
            assert_eq!(LZ4F_isError(hint), 0);
            assert_eq!(src_size, 5);
            assert_eq!(dst_size, 0);

            let mut info = LZ4FFrameInfo {
                block_size_id: BlockSize::Default,
                block_mode: BlockMode::Linked,
                content_checksum_flag: ContentChecksum::ChecksumEnabled,
                frame_type: FrameType::SkippableFrame,
                content_size: 99,
                dict_id: 99,
                block_checksum_flag: BlockChecksum::BlockChecksumEnabled,
            };
            let mut consumed = encoded.len();
            assert_eq!(
                LZ4F_getFrameInfo(dctx, &mut info, encoded.as_ptr(), &mut consumed),
                ERROR_FRAME_DECODING_ALREADY_STARTED
            );
            assert_eq!(consumed, 0);
            assert!(matches!(info.frame_type, FrameType::SkippableFrame));
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    #[test]
    fn frame_using_dict_round_trip_first_independent_block() {
        unsafe {
            let dict = b"abcdefghijklmnop";
            let input = b"abcdefghijklmnop";
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: input.len() as u64,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 9,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };

            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let mut encoded = vec![0u8; 256];
            let mut pos = LZ4F_compressBegin_usingDict(
                cctx,
                encoded.as_mut_ptr() as *mut c_void,
                encoded.len(),
                dict.as_ptr() as *const c_void,
                dict.len(),
                &prefs,
            );
            assert_eq!(LZ4F_isError(pos), 0);
            let update_len = LZ4F_compressUpdate(
                cctx,
                encoded.as_mut_ptr().add(pos),
                encoded.len() - pos,
                input.as_ptr(),
                input.len(),
                ptr::null(),
            );
            assert_eq!(LZ4F_isError(update_len), 0);
            let block_header = u32::from_le_bytes(encoded[pos..pos + 4].try_into().unwrap());
            assert_eq!(block_header & 0x8000_0000, 0);
            assert!((block_header as usize) < input.len());
            pos += update_len;
            pos += LZ4F_compressEnd(
                cctx,
                encoded.as_mut_ptr().add(pos),
                encoded.len() - pos,
                ptr::null(),
            );
            encoded.truncate(pos);
            LZ4F_freeCompressionContext(cctx);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut output = vec![0u8; input.len()];
            let mut dst_size = output.len();
            let mut src_size = encoded.len();
            let code = LZ4F_decompress_usingDict(
                dctx,
                output.as_mut_ptr() as *mut c_void,
                &mut dst_size,
                encoded.as_ptr() as *const c_void,
                &mut src_size,
                dict.as_ptr() as *const c_void,
                dict.len(),
                ptr::null(),
            );
            assert_eq!(LZ4F_isError(code), 0);
            assert_eq!(dst_size, input.len());
            assert_eq!(output, input);
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    #[test]
    fn frame_cdict_round_trip() {
        unsafe {
            let dict = b"abcdefghijklmnop";
            let input = b"abcdefghijklmnop";
            let cdict = LZ4F_createCDict(dict.as_ptr() as *const c_void, dict.len());
            assert!(!cdict.is_null());
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: input.len() as u64,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 9,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };

            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let mut encoded = vec![0u8; 256];
            let encoded_len = LZ4F_compressFrame_usingCDict(
                cctx,
                encoded.as_mut_ptr() as *mut c_void,
                encoded.len(),
                input.as_ptr() as *const c_void,
                input.len(),
                cdict,
                &prefs,
            );
            assert_eq!(LZ4F_isError(encoded_len), 0);
            encoded.truncate(encoded_len);
            LZ4F_freeCompressionContext(cctx);
            LZ4F_freeCDict(cdict);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut output = vec![0u8; input.len()];
            let mut dst_size = output.len();
            let mut src_size = encoded.len();
            let code = LZ4F_decompress_usingDict(
                dctx,
                output.as_mut_ptr() as *mut c_void,
                &mut dst_size,
                encoded.as_ptr() as *const c_void,
                &mut src_size,
                dict.as_ptr() as *const c_void,
                dict.len(),
                ptr::null(),
            );
            assert_eq!(LZ4F_isError(code), 0);
            assert_eq!(dst_size, input.len());
            assert_eq!(output, input);
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    #[test]
    fn frame_skippable_frame_is_skipped() {
        unsafe {
            let mut skippable = Vec::new();
            skippable.extend_from_slice(&LZ4F_SKIPPABLE_MAGIC_MIN.to_le_bytes());
            skippable.extend_from_slice(&5u32.to_le_bytes());
            skippable.extend_from_slice(b"abcde");

            let mut dctx_info = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(
                LZ4F_createDecompressionContext(&mut dctx_info, LZ4F_VERSION),
                0
            );
            let mut info = LZ4FFrameInfo {
                block_size_id: BlockSize::Default,
                block_mode: BlockMode::Independent,
                content_checksum_flag: ContentChecksum::NoChecksum,
                frame_type: FrameType::Frame,
                content_size: 0,
                dict_id: 0,
                block_checksum_flag: BlockChecksum::NoBlockChecksum,
            };
            let mut info_src_size = skippable.len();
            assert_eq!(
                LZ4F_getFrameInfo(dctx_info, &mut info, skippable.as_ptr(), &mut info_src_size),
                LZ4F_BH_SIZE
            );
            assert!(matches!(info.frame_type, FrameType::SkippableFrame));
            assert_eq!(info_src_size, 4);
            LZ4F_freeDecompressionContext(dctx_info);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut output = [0u8; 1];
            let mut dst_size = output.len();
            let mut src_size = skippable.len();
            let code = LZ4F_decompress(
                dctx,
                output.as_mut_ptr(),
                &mut dst_size,
                skippable.as_ptr(),
                &mut src_size,
                ptr::null(),
            );
            assert_eq!(code, 0);
            assert_eq!(dst_size, 0);
            assert_eq!(src_size, skippable.len());
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    #[test]
    fn frame_info_consumes_header_for_subsequent_decompress() {
        unsafe {
            let input = patterned_hc_input(96 * 1024);
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::ChecksumEnabled,
                    frame_type: FrameType::Frame,
                    content_size: input.len() as u64,
                    dict_id: 0xfeed_beef,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let mut encoded = vec![0u8; LZ4F_compressBound(input.len(), &prefs) + 32];
            let encoded_len = LZ4F_compressFrame(
                encoded.as_mut_ptr() as *mut c_void,
                encoded.len(),
                input.as_ptr() as *const c_void,
                input.len(),
                &prefs,
            );
            assert_eq!(LZ4F_isError(encoded_len), 0);
            encoded.truncate(encoded_len);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut info = LZ4FFrameInfo {
                block_size_id: BlockSize::Default,
                block_mode: BlockMode::Linked,
                content_checksum_flag: ContentChecksum::NoChecksum,
                frame_type: FrameType::SkippableFrame,
                content_size: 1,
                dict_id: 123,
                block_checksum_flag: BlockChecksum::BlockChecksumEnabled,
            };
            let mut consumed = encoded.len();
            assert_eq!(
                LZ4F_getFrameInfo(dctx, &mut info, encoded.as_ptr(), &mut consumed),
                LZ4F_BH_SIZE
            );
            assert_eq!(consumed, 19);
            assert!(matches!(info.frame_type, FrameType::Frame));
            assert!(matches!(info.block_size_id, BlockSize::Max64KB));
            assert_eq!(info.content_size, input.len() as u64);
            assert_eq!(info.dict_id, 0xfeed_beef);

            let mut second_consumed = 123usize;
            let second_hint = LZ4F_getFrameInfo(dctx, &mut info, ptr::null(), &mut second_consumed);
            assert_eq!(LZ4F_isError(second_hint), 0);
            assert_eq!(second_consumed, 0);
            assert_eq!(second_hint, 4);
            assert_eq!(info.content_size, input.len() as u64);
            assert_eq!(info.dict_id, 0xfeed_beef);

            let mut output = vec![0u8; input.len()];
            let mut src_offset = consumed;
            let mut dst_offset = 0usize;
            loop {
                let mut src_size = encoded.len() - src_offset;
                let mut dst_size = output.len() - dst_offset;
                let code = LZ4F_decompress(
                    dctx,
                    output[dst_offset..].as_mut_ptr(),
                    &mut dst_size,
                    encoded.as_ptr().add(src_offset),
                    &mut src_size,
                    ptr::null(),
                );
                assert_eq!(LZ4F_isError(code), 0);
                src_offset += src_size;
                dst_offset += dst_size;
                if code == 0 {
                    break;
                }
            }
            assert_eq!(src_offset, encoded.len());
            assert_eq!(output, input);
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    #[test]
    fn frame_info_reports_state_after_partial_decode_and_reset() {
        unsafe {
            let input = patterned_hc_input(80 * 1024);
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Linked,
                    content_checksum_flag: ContentChecksum::ChecksumEnabled,
                    frame_type: FrameType::Frame,
                    content_size: input.len() as u64,
                    dict_id: 0x0102_0304,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let mut encoded = vec![0u8; LZ4F_compressBound(input.len(), &prefs) + 32];
            let encoded_len = LZ4F_compressFrame(
                encoded.as_mut_ptr() as *mut c_void,
                encoded.len(),
                input.as_ptr() as *const c_void,
                input.len(),
                &prefs,
            );
            assert_eq!(LZ4F_isError(encoded_len), 0);
            encoded.truncate(encoded_len);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut info = LZ4FFrameInfo {
                block_size_id: BlockSize::Default,
                block_mode: BlockMode::Independent,
                content_checksum_flag: ContentChecksum::NoChecksum,
                frame_type: FrameType::SkippableFrame,
                content_size: 0,
                dict_id: 0,
                block_checksum_flag: BlockChecksum::NoBlockChecksum,
            };
            let mut consumed = encoded.len();
            assert_eq!(
                LZ4F_getFrameInfo(dctx, &mut info, encoded.as_ptr(), &mut consumed),
                LZ4F_BH_SIZE
            );
            assert_eq!(consumed, 19);
            assert!(matches!(info.block_mode, BlockMode::Linked));
            assert_eq!(info.content_size, input.len() as u64);
            assert_eq!(info.dict_id, 0x0102_0304);

            let options = LZ4FDecompressOptions {
                stable_dst: 1,
                skipChecksums: 0,
                reserved: [0; 2],
            };
            let mut output = [0u8; 37];
            let mut src_size = encoded.len() - consumed;
            let mut dst_size = output.len();
            let hint = LZ4F_decompress(
                dctx,
                output.as_mut_ptr(),
                &mut dst_size,
                encoded.as_ptr().add(consumed),
                &mut src_size,
                &options,
            );
            assert_eq!(LZ4F_isError(hint), 0);
            assert_eq!(dst_size, output.len());

            let mut second_consumed = usize::MAX;
            let second_hint = LZ4F_getFrameInfo(dctx, &mut info, ptr::null(), &mut second_consumed);
            assert_eq!(LZ4F_isError(second_hint), 0);
            assert_eq!(second_consumed, 0);
            assert!(matches!(info.block_mode, BlockMode::Linked));
            assert_eq!(info.content_size, input.len() as u64);
            assert_eq!(info.dict_id, 0x0102_0304);

            LZ4F_resetDecompressionContext(dctx);
            second_consumed = usize::MAX;
            assert_eq!(
                LZ4F_getFrameInfo(dctx, &mut info, ptr::null(), &mut second_consumed),
                ERROR_SRC_PTR_WRONG
            );
            assert_eq!(second_consumed, 0);
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    #[test]
    fn frame_dict_id_decodes_from_upstream_generated_fixture() {
        unsafe {
            let encoded = decode_hex(
                "04224d186d401b00000000000000adfbcadeba1b0000806672616d65207769746820757073747265616d206469637420696400000000af334300",
            );
            let expected = b"frame with upstream dict id";
            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut info = LZ4FFrameInfo {
                block_size_id: BlockSize::Default,
                block_mode: BlockMode::Linked,
                content_checksum_flag: ContentChecksum::NoChecksum,
                frame_type: FrameType::SkippableFrame,
                content_size: 0,
                dict_id: 0,
                block_checksum_flag: BlockChecksum::BlockChecksumEnabled,
            };
            let mut consumed = encoded.len();
            assert_eq!(
                LZ4F_getFrameInfo(dctx, &mut info, encoded.as_ptr(), &mut consumed),
                LZ4F_BH_SIZE
            );
            assert_eq!(consumed, 19);
            assert!(matches!(info.block_size_id, BlockSize::Max64KB));
            assert!(matches!(info.block_mode, BlockMode::Independent));
            assert!(matches!(
                info.content_checksum_flag,
                ContentChecksum::ChecksumEnabled
            ));
            assert_eq!(info.content_size, expected.len() as u64);
            assert_eq!(info.dict_id, 0xdecafbad);

            let mut output = vec![0u8; expected.len()];
            let mut src_offset = consumed;
            let mut dst_offset = 0usize;
            loop {
                let mut src_size = encoded.len() - src_offset;
                let mut dst_size = output.len() - dst_offset;
                let code = LZ4F_decompress(
                    dctx,
                    output[dst_offset..].as_mut_ptr(),
                    &mut dst_size,
                    encoded.as_ptr().add(src_offset),
                    &mut src_size,
                    ptr::null(),
                );
                assert_eq!(LZ4F_isError(code), 0);
                src_offset += src_size;
                dst_offset += dst_size;
                if code == 0 {
                    break;
                }
            }
            assert_eq!(src_offset, encoded.len());
            assert_eq!(dst_offset, expected.len());
            assert_eq!(output, expected);
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    #[test]
    fn frame_decompress_resets_context_after_complete_frame() {
        unsafe {
            let first = b"first complete frame";
            let second = b"second complete frame";
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: 0,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let mut first_frame = vec![0u8; LZ4F_compressBound(first.len(), &prefs) + 32];
            let first_len = LZ4F_compressFrame(
                first_frame.as_mut_ptr() as *mut c_void,
                first_frame.len(),
                first.as_ptr() as *const c_void,
                first.len(),
                &prefs,
            );
            assert_eq!(LZ4F_isError(first_len), 0);
            first_frame.truncate(first_len);

            let mut second_frame = vec![0u8; LZ4F_compressBound(second.len(), &prefs) + 32];
            let second_len = LZ4F_compressFrame(
                second_frame.as_mut_ptr() as *mut c_void,
                second_frame.len(),
                second.as_ptr() as *const c_void,
                second.len(),
                &prefs,
            );
            assert_eq!(LZ4F_isError(second_len), 0);
            second_frame.truncate(second_len);

            let mut concatenated = first_frame.clone();
            concatenated.extend_from_slice(&second_frame);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut output = vec![0u8; first.len()];
            let mut src_offset = 0usize;
            let mut dst_offset = 0usize;
            loop {
                let mut src_size = first_frame.len() - src_offset;
                let mut dst_size = output.len() - dst_offset;
                let code = LZ4F_decompress(
                    dctx,
                    output[dst_offset..].as_mut_ptr(),
                    &mut dst_size,
                    concatenated.as_ptr().add(src_offset),
                    &mut src_size,
                    ptr::null(),
                );
                assert_eq!(LZ4F_isError(code), 0);
                src_offset += src_size;
                dst_offset += dst_size;
                if code == 0 {
                    break;
                }
            }
            assert_eq!(src_offset, first_frame.len());
            assert_eq!(output, first);

            let mut info = LZ4FFrameInfo {
                block_size_id: BlockSize::Default,
                block_mode: BlockMode::Linked,
                content_checksum_flag: ContentChecksum::ChecksumEnabled,
                frame_type: FrameType::SkippableFrame,
                content_size: 1,
                dict_id: 1,
                block_checksum_flag: BlockChecksum::BlockChecksumEnabled,
            };
            let mut consumed = usize::MAX;
            assert_eq!(
                LZ4F_getFrameInfo(dctx, &mut info, ptr::null(), &mut consumed),
                ERROR_SRC_PTR_WRONG
            );
            assert_eq!(consumed, 0);

            let mut output = vec![0u8; second.len()];
            src_offset = first_frame.len();
            let mut dst_offset = 0usize;
            loop {
                let mut src_size = concatenated.len() - src_offset;
                let mut dst_size = output.len() - dst_offset;
                let code = LZ4F_decompress(
                    dctx,
                    output[dst_offset..].as_mut_ptr(),
                    &mut dst_size,
                    concatenated.as_ptr().add(src_offset),
                    &mut src_size,
                    ptr::null(),
                );
                assert_eq!(LZ4F_isError(code), 0);
                src_offset += src_size;
                dst_offset += dst_size;
                if code == 0 {
                    break;
                }
            }
            assert_eq!(src_offset, concatenated.len());
            assert_eq!(output, second);
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    #[test]
    fn frame_free_decompression_context_reports_incomplete_frame() {
        unsafe {
            let input = b"incomplete frame free status";
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: 0,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let mut frame = vec![0u8; LZ4F_compressBound(input.len(), &prefs)];
            let frame_len = LZ4F_compressFrame(
                frame.as_mut_ptr() as *mut c_void,
                frame.len(),
                input.as_ptr() as *const c_void,
                input.len(),
                &prefs,
            );
            assert_eq!(LZ4F_isError(frame_len), 0);
            frame.truncate(frame_len);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            assert_eq!(LZ4F_freeDecompressionContext(dctx), 0);

            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut info = LZ4FFrameInfo {
                block_size_id: BlockSize::Default,
                block_mode: BlockMode::Linked,
                content_checksum_flag: ContentChecksum::NoChecksum,
                frame_type: FrameType::Frame,
                content_size: 0,
                dict_id: 0,
                block_checksum_flag: BlockChecksum::NoBlockChecksum,
            };
            let mut consumed = frame.len();
            let info_code = LZ4F_getFrameInfo(dctx, &mut info, frame.as_ptr(), &mut consumed);
            assert_eq!(LZ4F_isError(info_code), 0);
            assert!(consumed > 0);
            assert_ne!(LZ4F_freeDecompressionContext(dctx), 0);

            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut output = vec![0u8; input.len()];
            let mut src_size = frame.len();
            let mut dst_size = output.len();
            let code = LZ4F_decompress(
                dctx,
                output.as_mut_ptr(),
                &mut dst_size,
                frame.as_ptr(),
                &mut src_size,
                ptr::null(),
            );
            assert_eq!(code, 0);
            assert_eq!(output, input);
            assert_eq!(LZ4F_freeDecompressionContext(dctx), 0);
        }
    }

    #[test]
    fn frame_update_compresses_blocks_when_level_is_set() {
        unsafe {
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: 0,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 9,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let input = vec![b'a'; 16 * 1024];
            let mut encoded = vec![0u8; LZ4F_compressBound(input.len(), &prefs) + 32];
            let header_len = LZ4F_compressBegin(cctx, encoded.as_mut_ptr(), encoded.len(), &prefs);
            assert!(!LZ4F_isError(header_len).eq(&1));
            let update_len = LZ4F_compressUpdate(
                cctx,
                encoded.as_mut_ptr().add(header_len),
                encoded.len() - header_len,
                input.as_ptr(),
                input.len(),
                ptr::null(),
            );
            assert!(!LZ4F_isError(update_len).eq(&1));
            let block_header =
                u32::from_le_bytes(encoded[header_len..header_len + 4].try_into().unwrap());
            assert_eq!(block_header & 0x8000_0000, 0);
            assert!((block_header as usize) < input.len());

            let end_len = LZ4F_compressEnd(
                cctx,
                encoded.as_mut_ptr().add(header_len + update_len),
                encoded.len() - header_len - update_len,
                ptr::null(),
            );
            assert!(!LZ4F_isError(end_len).eq(&1));
            encoded.truncate(header_len + update_len + end_len);
            LZ4F_freeCompressionContext(cctx);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut output = vec![0u8; input.len()];
            let mut src_size = encoded.len();
            let mut dst_size = output.len();
            let code = LZ4F_decompress(
                dctx,
                output.as_mut_ptr(),
                &mut dst_size,
                encoded.as_ptr(),
                &mut src_size,
                ptr::null(),
            );
            assert!(!LZ4F_isError(code).eq(&1));
            assert_eq!(dst_size, input.len());
            assert_eq!(output, input);
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    #[test]
    fn frame_update_multiblock_dst_too_small_returns_error() {
        unsafe {
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: 0,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let input = vec![0x5au8; 128 * 1024];
            let mut output = vec![0u8; 19];
            assert_eq!(
                LZ4F_compressBegin(cctx, output.as_mut_ptr(), output.len(), &prefs),
                7
            );
            let code = LZ4F_compressUpdate(
                cctx,
                output.as_mut_ptr(),
                output.len(),
                input.as_ptr(),
                input.len(),
                ptr::null(),
            );
            assert_eq!(code, ERROR_DST_TOO_SMALL);
            LZ4F_freeCompressionContext(cctx);
        }
    }

    #[test]
    fn frame_update_buffers_partial_block_until_flush_or_end() {
        unsafe {
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: 0,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let input = b"buffered partial frame block";
            let mut encoded = vec![0u8; LZ4F_compressBound(input.len(), &prefs) + 32];
            let mut pos = LZ4F_compressBegin(cctx, encoded.as_mut_ptr(), encoded.len(), &prefs);
            let update_len = LZ4F_compressUpdate(
                cctx,
                encoded.as_mut_ptr().add(pos),
                encoded.len() - pos,
                input.as_ptr(),
                input.len(),
                ptr::null(),
            );
            assert_eq!(update_len, 0);
            let flush_len = LZ4F_flush(
                cctx,
                encoded.as_mut_ptr().add(pos),
                encoded.len() - pos,
                ptr::null(),
            );
            assert_eq!(LZ4F_isError(flush_len), 0);
            assert!(flush_len > 4);
            pos += flush_len;
            let end_len = LZ4F_compressEnd(
                cctx,
                encoded.as_mut_ptr().add(pos),
                encoded.len() - pos,
                ptr::null(),
            );
            assert_eq!(end_len, 4);
            pos += end_len;
            encoded.truncate(pos);
            LZ4F_freeCompressionContext(cctx);

            let decoded = decode_frame_once(&encoded, input.len());
            assert_eq!(decoded, input);
        }
    }

    #[test]
    fn frame_compress_end_flushes_buffered_partial_block() {
        unsafe {
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: 0,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let input = b"finish flushes this tail";
            let mut encoded = vec![0u8; LZ4F_compressBound(input.len(), &prefs) + 32];
            let mut pos = LZ4F_compressBegin(cctx, encoded.as_mut_ptr(), encoded.len(), &prefs);
            assert_eq!(
                LZ4F_compressUpdate(
                    cctx,
                    encoded.as_mut_ptr().add(pos),
                    encoded.len() - pos,
                    input.as_ptr(),
                    input.len(),
                    ptr::null(),
                ),
                0
            );
            let end_len = LZ4F_compressEnd(
                cctx,
                encoded.as_mut_ptr().add(pos),
                encoded.len() - pos,
                ptr::null(),
            );
            assert_eq!(LZ4F_isError(end_len), 0);
            assert!(end_len > 4);
            pos += end_len;
            encoded.truncate(pos);
            LZ4F_freeCompressionContext(cctx);

            let decoded = decode_frame_once(&encoded, input.len());
            assert_eq!(decoded, input);
        }
    }

    #[test]
    fn frame_compress_end_rejects_declared_content_size_mismatch() {
        unsafe {
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let input = b"short";
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: input.len() as u64 + 1,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let mut output = vec![0u8; LZ4F_compressBound(input.len(), &prefs) + 32];
            let mut pos = LZ4F_compressBegin(cctx, output.as_mut_ptr(), output.len(), &prefs);
            assert_eq!(LZ4F_isError(pos), 0);
            let update_len = LZ4F_compressUpdate(
                cctx,
                output.as_mut_ptr().add(pos),
                output.len() - pos,
                input.as_ptr(),
                input.len(),
                ptr::null(),
            );
            assert_eq!(update_len, 0);
            pos += update_len;
            assert_eq!(
                LZ4F_compressEnd(
                    cctx,
                    output.as_mut_ptr().add(pos),
                    output.len() - pos,
                    ptr::null(),
                ),
                ERROR_FRAME_SIZE_WRONG
            );
            LZ4F_freeCompressionContext(cctx);
        }
    }

    #[test]
    fn frame_compress_frame_corrects_nonzero_declared_content_size() {
        unsafe {
            let input = b"actual content size";
            let mut prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: input.len() as u64 + 100,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let mut encoded = vec![0u8; LZ4F_compressFrameBound(input.len(), &prefs)];
            let encoded_len = LZ4F_compressFrame(
                encoded.as_mut_ptr() as *mut c_void,
                encoded.len(),
                input.as_ptr() as *const c_void,
                input.len(),
                &prefs,
            );
            assert_eq!(LZ4F_isError(encoded_len), 0);
            encoded.truncate(encoded_len);
            assert_eq!(decode_frame_once(&encoded, input.len()), input);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            prefs.frame_info.content_size = 0;
            let mut info = prefs.frame_info;
            let mut src_size = encoded.len();
            assert_eq!(
                LZ4F_getFrameInfo(dctx, &mut info, encoded.as_ptr(), &mut src_size),
                LZ4F_BH_SIZE
            );
            assert_eq!(info.content_size, input.len() as u64);
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    #[test]
    fn frame_linked_blocks_use_previous_block_history() {
        unsafe {
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Linked,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: 0,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 9,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let first = b"abcdefghijklmnop";
            let second = b"abcdefghijklmnop";
            let mut encoded = vec![0u8; 256];
            let mut pos = LZ4F_compressBegin(cctx, encoded.as_mut_ptr(), encoded.len(), &prefs);

            let mut dctx_info = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(
                LZ4F_createDecompressionContext(&mut dctx_info, LZ4F_VERSION),
                0
            );
            let mut info = LZ4FFrameInfo {
                block_size_id: BlockSize::Default,
                block_mode: BlockMode::Independent,
                content_checksum_flag: ContentChecksum::NoChecksum,
                frame_type: FrameType::Frame,
                content_size: 0,
                dict_id: 0,
                block_checksum_flag: BlockChecksum::NoBlockChecksum,
            };
            let mut header_size = pos;
            assert_eq!(
                LZ4F_getFrameInfo(dctx_info, &mut info, encoded.as_ptr(), &mut header_size),
                LZ4F_BH_SIZE
            );
            assert!(matches!(info.block_mode, BlockMode::Linked));
            LZ4F_freeDecompressionContext(dctx_info);

            pos += LZ4F_compressUpdate(
                cctx,
                encoded.as_mut_ptr().add(pos),
                encoded.len() - pos,
                first.as_ptr(),
                first.len(),
                ptr::null(),
            );
            let second_block_at = pos;
            let second_len = LZ4F_compressUpdate(
                cctx,
                encoded.as_mut_ptr().add(pos),
                encoded.len() - pos,
                second.as_ptr(),
                second.len(),
                ptr::null(),
            );
            pos += second_len;
            let second_header = u32::from_le_bytes(
                encoded[second_block_at..second_block_at + 4]
                    .try_into()
                    .unwrap(),
            );
            assert_eq!(second_header & 0x8000_0000, 0);
            assert!((second_header as usize) < second.len() + 1);
            pos += LZ4F_compressEnd(
                cctx,
                encoded.as_mut_ptr().add(pos),
                encoded.len() - pos,
                ptr::null(),
            );
            encoded.truncate(pos);
            LZ4F_freeCompressionContext(cctx);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut output = vec![0u8; first.len() + second.len()];
            let mut src_offset = 0usize;
            let mut dst_offset = 0usize;
            loop {
                let mut src_size = encoded.len() - src_offset;
                let mut dst_size = output.len() - dst_offset;
                let code = LZ4F_decompress(
                    dctx,
                    output[dst_offset..].as_mut_ptr(),
                    &mut dst_size,
                    encoded.as_ptr().add(src_offset),
                    &mut src_size,
                    ptr::null(),
                );
                assert_eq!(LZ4F_isError(code), 0);
                src_offset += src_size;
                dst_offset += dst_size;
                if code == 0 {
                    break;
                }
            }
            assert_eq!(dst_offset, output.len());
            assert_eq!(&output[..first.len()], first);
            assert_eq!(&output[first.len()..], second);
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    #[test]
    fn frame_decompress_rejects_bad_checksums() {
        unsafe {
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::ChecksumEnabled,
                    frame_type: FrameType::Frame,
                    content_size: 0,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::BlockChecksumEnabled,
                },
                compression_level: 9,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let input = b"checksum data ".repeat(1024);
            let mut encoded = vec![0u8; LZ4F_compressBound(input.len(), &prefs) + 32];
            let header_len = LZ4F_compressBegin(cctx, encoded.as_mut_ptr(), encoded.len(), &prefs);
            let update_len = LZ4F_compressUpdate(
                cctx,
                encoded.as_mut_ptr().add(header_len),
                encoded.len() - header_len,
                input.as_ptr(),
                input.len(),
                ptr::null(),
            );
            let end_len = LZ4F_compressEnd(
                cctx,
                encoded.as_mut_ptr().add(header_len + update_len),
                encoded.len() - header_len - update_len,
                ptr::null(),
            );
            encoded.truncate(header_len + update_len + end_len);
            LZ4F_freeCompressionContext(cctx);

            let mut bad_block = encoded.clone();
            let block_len =
                (u32::from_le_bytes(bad_block[header_len..header_len + 4].try_into().unwrap())
                    & 0x7FFF_FFFF) as usize;
            bad_block[header_len + 4 + block_len] ^= 0x80;
            assert_corrupt_frame_fails("block checksum", &bad_block, input.len());
            // Upstream always verifies the checksum of a compressed block.
            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let options = LZ4FDecompressOptions {
                stable_dst: 0,
                skipChecksums: 1,
                reserved: [0; 2],
            };
            let mut output = vec![0; input.len()];
            assert_eq!(
                LZ4F_decompress(
                    dctx,
                    output.as_mut_ptr(),
                    &mut output.len(),
                    bad_block.as_ptr(),
                    &mut bad_block.len(),
                    &options
                ),
                ERROR_BLOCK_CHECKSUM_INVALID
            );
            LZ4F_freeDecompressionContext(dctx);

            let mut bad_content = encoded;
            let last = bad_content.len() - 1;
            bad_content[last] ^= 0x80;
            assert_corrupt_frame_fails("content checksum", &bad_content, input.len());
            assert_corrupt_frame_decodes_with_skip_checksums(
                "content checksum",
                &bad_content,
                &input,
            );
            assert_corrupt_frame_decodes_with_sticky_skip_checksums(
                "content checksum",
                &bad_content,
                &input,
                header_len,
            );
        }
    }

    #[test]
    fn frame_decompress_raw_block_consumes_only_output_capacity() {
        unsafe {
            let input = b"raw block incremental payload";
            let mut frame = frame_header_for_test(
                ContentChecksum::NoChecksum,
                BlockChecksum::NoBlockChecksum,
                0,
            );
            frame.extend_from_slice(&((input.len() as u32) | 0x8000_0000).to_le_bytes());
            frame.extend_from_slice(input);
            frame.extend_from_slice(&0u32.to_le_bytes());

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut info = LZ4FFrameInfo {
                block_size_id: BlockSize::Default,
                block_mode: BlockMode::Linked,
                content_checksum_flag: ContentChecksum::NoChecksum,
                frame_type: FrameType::Frame,
                content_size: 0,
                dict_id: 0,
                block_checksum_flag: BlockChecksum::NoBlockChecksum,
            };
            let mut header_size = frame.len();
            assert_eq!(
                LZ4F_getFrameInfo(dctx, &mut info, frame.as_ptr(), &mut header_size),
                LZ4F_BH_SIZE
            );

            let payload = &frame[header_size..];
            let mut first = [0u8; 5];
            let mut src_size = payload.len();
            let mut dst_size = first.len();
            let hint = LZ4F_decompress(
                dctx,
                first.as_mut_ptr(),
                &mut dst_size,
                payload.as_ptr(),
                &mut src_size,
                ptr::null(),
            );
            assert_eq!(LZ4F_isError(hint), 0);
            assert_eq!(dst_size, first.len());
            assert_eq!(src_size, 4 + first.len());
            assert_eq!(&first, &input[..first.len()]);

            let rest_payload = &payload[src_size..];
            let mut rest = vec![0u8; input.len() - first.len()];
            let mut rest_src_size = rest_payload.len();
            let mut rest_dst_size = rest.len();
            let code = LZ4F_decompress(
                dctx,
                rest.as_mut_ptr(),
                &mut rest_dst_size,
                rest_payload.as_ptr(),
                &mut rest_src_size,
                ptr::null(),
            );
            assert_eq!(code, 0);
            assert_eq!(rest_src_size, rest_payload.len());
            assert_eq!(rest_dst_size, rest.len());
            assert_eq!(&rest, &input[first.len()..]);
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    #[test]
    fn frame_decompress_rejects_bad_header_checksum() {
        unsafe {
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: 0,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let input = b"header checksum";
            let mut encoded = vec![0u8; 128];
            let mut pos = LZ4F_compressBegin(cctx, encoded.as_mut_ptr(), encoded.len(), &prefs);
            encoded[pos - 1] ^= 0x80;
            pos += LZ4F_compressUpdate(
                cctx,
                encoded.as_mut_ptr().add(pos),
                encoded.len() - pos,
                input.as_ptr(),
                input.len(),
                ptr::null(),
            );
            pos += LZ4F_compressEnd(
                cctx,
                encoded.as_mut_ptr().add(pos),
                encoded.len() - pos,
                ptr::null(),
            );
            encoded.truncate(pos);
            LZ4F_freeCompressionContext(cctx);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut output = vec![0u8; input.len()];
            let mut src_size = encoded.len();
            let mut dst_size = output.len();
            let code = LZ4F_decompress(
                dctx,
                output.as_mut_ptr(),
                &mut dst_size,
                encoded.as_ptr(),
                &mut src_size,
                ptr::null(),
            );
            assert_eq!(code, ERROR_HEADER_CHECKSUM_INVALID);
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    #[test]
    fn frame_decompress_rejects_malformed_compressed_block() {
        unsafe {
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: 0,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let mut encoded = vec![0u8; 32];
            let header_len = LZ4F_compressBegin(cctx, encoded.as_mut_ptr(), encoded.len(), &prefs);
            assert_eq!(LZ4F_isError(header_len), 0);
            encoded.truncate(header_len);
            LZ4F_freeCompressionContext(cctx);

            let cases = [
                ("offset past output", [0x00, 0x01, 0x00]),
                ("zero offset", [0x00, 0x00, 0x00]),
            ];
            for (case, payload) in cases {
                let mut frame = encoded.clone();
                frame.extend_from_slice(&(payload.len() as u32).to_le_bytes());
                frame.extend_from_slice(&payload);

                let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
                assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
                let mut output = vec![0u8; 64 * 1024];
                let mut src_size = frame.len();
                let mut dst_size = output.len();
                let code = LZ4F_decompress(
                    dctx,
                    output.as_mut_ptr(),
                    &mut dst_size,
                    frame.as_ptr(),
                    &mut src_size,
                    ptr::null(),
                );
                assert_eq!(code, ERROR_DECOMPRESSION_FAILED, "{case}");
                LZ4F_freeDecompressionContext(dctx);
            }
        }
    }

    #[test]
    fn frame_decompress_reports_hints_for_truncated_frame_parts() {
        unsafe {
            let no_checksum = frame_header_for_test(
                ContentChecksum::NoChecksum,
                BlockChecksum::NoBlockChecksum,
                0,
            );
            assert_incomplete_frame_hint(
                "partial block header",
                {
                    let mut frame = no_checksum.clone();
                    frame.extend_from_slice(&[0x05, 0x00]);
                    frame
                },
                2,
                0,
            );
            assert_incomplete_frame_hint(
                "partial raw block payload",
                {
                    let mut frame = no_checksum.clone();
                    frame.extend_from_slice(&(0x8000_0000u32 | 5).to_le_bytes());
                    frame.extend_from_slice(b"ab");
                    frame
                },
                7,
                2,
            );

            let with_block_checksum = frame_header_for_test(
                ContentChecksum::NoChecksum,
                BlockChecksum::BlockChecksumEnabled,
                0,
            );
            assert_incomplete_frame_hint(
                "missing block checksum",
                {
                    let mut frame = with_block_checksum;
                    frame.extend_from_slice(&(0x8000_0000u32 | 3).to_le_bytes());
                    frame.extend_from_slice(b"abc");
                    frame
                },
                1,
                3,
            );

            let with_content_checksum = frame_header_for_test(
                ContentChecksum::ChecksumEnabled,
                BlockChecksum::NoBlockChecksum,
                0,
            );
            assert_incomplete_frame_hint(
                "missing content checksum trailer",
                {
                    let mut frame = with_content_checksum;
                    frame.extend_from_slice(&(0x8000_0000u32 | 3).to_le_bytes());
                    frame.extend_from_slice(b"abc");
                    frame.extend_from_slice(&0u32.to_le_bytes());
                    frame
                },
                4,
                3,
            );
        }
    }

    #[test]
    fn frame_decompress_rejects_content_size_mismatch() {
        unsafe {
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let input = b"wrong content size";
            let prefs = LZ4FPreferences {
                frame_info: LZ4FFrameInfo {
                    block_size_id: BlockSize::Max64KB,
                    block_mode: BlockMode::Independent,
                    content_checksum_flag: ContentChecksum::NoChecksum,
                    frame_type: FrameType::Frame,
                    content_size: input.len() as u64 + 1,
                    dict_id: 0,
                    block_checksum_flag: BlockChecksum::NoBlockChecksum,
                },
                compression_level: 0,
                auto_flush: 0,
                favor_dec_speed: 0,
                reserved: [0; 3],
            };
            let mut encoded = vec![0u8; 128];
            let mut pos = LZ4F_compressBegin(cctx, encoded.as_mut_ptr(), encoded.len(), &prefs);
            assert_eq!(LZ4F_isError(pos), 0);
            encoded[pos..pos + 4]
                .copy_from_slice(&((input.len() as u32) | 0x8000_0000).to_le_bytes());
            pos += 4;
            encoded[pos..pos + input.len()].copy_from_slice(input);
            pos += input.len();
            encoded[pos..pos + 4].copy_from_slice(&0u32.to_le_bytes());
            pos += 4;
            encoded.truncate(pos);
            LZ4F_freeCompressionContext(cctx);

            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut output = vec![0u8; input.len()];
            let mut src_size = encoded.len();
            let mut dst_size = output.len();
            let code = LZ4F_decompress(
                dctx,
                output.as_mut_ptr(),
                &mut dst_size,
                encoded.as_ptr(),
                &mut src_size,
                ptr::null(),
            );
            assert_eq!(code, ERROR_FRAME_SIZE_WRONG);
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    fn assert_corrupt_frame_fails(kind: &str, encoded: &[u8], output_len: usize) {
        unsafe {
            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let mut output = vec![0u8; output_len];
            let mut offset = 0usize;
            for _ in 0..8 {
                let mut src_size = encoded.len() - offset;
                let src_ptr = if src_size == 0 {
                    ptr::null()
                } else {
                    encoded.as_ptr().add(offset)
                };
                let mut dst_size = output.len();
                let code = LZ4F_decompress(
                    dctx,
                    output.as_mut_ptr(),
                    &mut dst_size,
                    src_ptr,
                    &mut src_size,
                    ptr::null(),
                );
                if code == ERROR_BLOCK_CHECKSUM_INVALID || code == ERROR_CHECKSUM_INVALID {
                    LZ4F_freeDecompressionContext(dctx);
                    return;
                }
                assert_eq!(LZ4F_isError(code), 0);
                assert_ne!(code, 0, "{kind} corrupt frame decoded successfully");
                offset += src_size;
            }
            panic!("{kind} corrupt frame did not report checksum failure");
        }
    }

    fn assert_corrupt_frame_decodes_with_skip_checksums(kind: &str, encoded: &[u8], input: &[u8]) {
        unsafe {
            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let options = LZ4FDecompressOptions {
                stable_dst: 0,
                skipChecksums: 1,
                reserved: [0; 2],
            };
            let mut output = vec![0u8; input.len()];
            let mut src_size = encoded.len();
            let mut dst_size = output.len();
            let code = LZ4F_decompress(
                dctx,
                output.as_mut_ptr(),
                &mut dst_size,
                encoded.as_ptr(),
                &mut src_size,
                &options,
            );
            assert_eq!(code, 0, "{kind}");
            assert_eq!(src_size, encoded.len(), "{kind}");
            assert_eq!(dst_size, input.len(), "{kind}");
            assert_eq!(output, input, "{kind}");
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    fn assert_corrupt_frame_decodes_with_sticky_skip_checksums(
        kind: &str,
        encoded: &[u8],
        input: &[u8],
        header_len: usize,
    ) {
        unsafe {
            let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
            let options = LZ4FDecompressOptions {
                stable_dst: 0,
                skipChecksums: 1,
                reserved: [0; 2],
            };
            let mut src_size = header_len;
            let mut dst_size = 0usize;
            let code = LZ4F_decompress(
                dctx,
                ptr::null_mut(),
                &mut dst_size,
                encoded.as_ptr(),
                &mut src_size,
                &options,
            );
            assert_eq!(LZ4F_isError(code), 0, "{kind}");
            assert_eq!(src_size, header_len, "{kind}");
            assert_eq!(dst_size, 0, "{kind}");

            let mut output = vec![0u8; input.len()];
            src_size = encoded.len() - header_len;
            dst_size = output.len();
            let code = LZ4F_decompress(
                dctx,
                output.as_mut_ptr(),
                &mut dst_size,
                encoded.as_ptr().add(header_len),
                &mut src_size,
                ptr::null(),
            );
            assert_eq!(code, 0, "{kind}");
            assert_eq!(src_size, encoded.len() - header_len, "{kind}");
            assert_eq!(dst_size, input.len(), "{kind}");
            assert_eq!(output, input, "{kind}");
            LZ4F_freeDecompressionContext(dctx);
        }
    }

    unsafe fn frame_header_for_test(
        content_checksum: ContentChecksum,
        block_checksum: BlockChecksum,
        content_size: u64,
    ) -> Vec<u8> {
        let mut cctx = LZ4FCompressionContext(ptr::null_mut());
        assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
        let prefs = LZ4FPreferences {
            frame_info: LZ4FFrameInfo {
                block_size_id: BlockSize::Max64KB,
                block_mode: BlockMode::Independent,
                content_checksum_flag: content_checksum,
                frame_type: FrameType::Frame,
                content_size,
                dict_id: 0,
                block_checksum_flag: block_checksum,
            },
            compression_level: 0,
            auto_flush: 0,
            favor_dec_speed: 0,
            reserved: [0; 3],
        };
        let mut header = vec![0u8; 32];
        let header_len = LZ4F_compressBegin(cctx, header.as_mut_ptr(), header.len(), &prefs);
        assert_eq!(LZ4F_isError(header_len), 0);
        LZ4F_freeCompressionContext(cctx);
        header.truncate(header_len);
        header
    }

    unsafe fn assert_incomplete_frame_hint(
        case: &str,
        frame: Vec<u8>,
        expected_hint: usize,
        expected_output: usize,
    ) {
        let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
        assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
        let mut output = vec![0u8; 64 * 1024];
        let mut src_size = frame.len();
        let mut dst_size = output.len();
        let code = LZ4F_decompress(
            dctx,
            output.as_mut_ptr(),
            &mut dst_size,
            frame.as_ptr(),
            &mut src_size,
            ptr::null(),
        );
        assert_eq!(LZ4F_isError(code), 0, "{case}");
        assert_eq!(code, expected_hint, "{case}");
        assert_eq!(dst_size, expected_output, "{case}");
        assert_eq!(src_size, frame.len(), "{case}");
        LZ4F_freeDecompressionContext(dctx);
    }

    unsafe fn decode_frame_once(frame: &[u8], output_len: usize) -> Vec<u8> {
        let mut dctx = LZ4FDecompressionContext(ptr::null_mut());
        assert_eq!(LZ4F_createDecompressionContext(&mut dctx, LZ4F_VERSION), 0);
        let mut output = vec![0u8; output_len + 16];
        let mut src_offset = 0usize;
        let mut dst_offset = 0usize;
        loop {
            let mut src_size = frame.len() - src_offset;
            let mut dst_size = output.len() - dst_offset;
            let code = LZ4F_decompress(
                dctx,
                output.as_mut_ptr().add(dst_offset),
                &mut dst_size,
                frame.as_ptr().add(src_offset),
                &mut src_size,
                ptr::null(),
            );
            assert_eq!(LZ4F_isError(code), 0);
            src_offset += src_size;
            dst_offset += dst_size;
            if code == 0 {
                break;
            }
        }
        assert_eq!(src_offset, frame.len());
        output.truncate(dst_offset);
        LZ4F_freeDecompressionContext(dctx);
        output
    }

    #[test]
    fn hc_round_trip_and_improves_repetitive_block() {
        let mut input = Vec::new();
        for _ in 0..4096 {
            input.extend_from_slice(b"the quick brown fox jumps over the lazy dog. ");
        }

        let bound = unsafe { LZ4_compressBound(input.len() as c_int) } as usize;
        let mut fast = vec![0u8; bound];
        let fast_len = unsafe {
            LZ4_compress_default(
                input.as_ptr() as *const c_char,
                fast.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                fast.len() as c_int,
            )
        };
        assert!(fast_len > 0);

        let mut hc = vec![0u8; bound];
        let hc_len = unsafe {
            LZ4_compress_HC(
                input.as_ptr() as *const c_char,
                hc.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                hc.len() as c_int,
                9,
            )
        };
        assert!(hc_len > 0);
        assert!(hc_len <= fast_len);

        let mut output = vec![0u8; input.len()];
        let output_len = unsafe {
            LZ4_decompress_safe(
                hc.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                hc_len,
                output.len() as c_int,
            )
        };
        assert_eq!(output_len as usize, input.len());
        assert_eq!(output, input);
    }

    #[test]
    fn hc_levels_round_trip_varied_inputs() {
        let mut inputs = Vec::new();
        inputs.push((0..4096).map(|n| (n & 0xff) as u8).collect::<Vec<_>>());
        inputs.push(vec![b'a'; 128 * 1024]);
        let mut patterned = Vec::new();
        for n in 0..32 * 1024 {
            patterned.push(if n % 97 < 64 {
                b"ACGT"[(n / 3) % 4]
            } else {
                (n & 0xff) as u8
            });
        }
        inputs.push(patterned);

        for input in inputs {
            let bound = unsafe { LZ4_compressBound(input.len() as c_int) } as usize;
            for level in 1..=12 {
                let mut compressed = vec![0u8; bound];
                let compressed_len = unsafe {
                    LZ4_compress_HC(
                        input.as_ptr() as *const c_char,
                        compressed.as_mut_ptr() as *mut c_char,
                        input.len() as c_int,
                        compressed.len() as c_int,
                        level,
                    )
                };
                assert!(compressed_len > 0, "level {level}");

                let mut output = vec![0u8; input.len()];
                let output_len = unsafe {
                    LZ4_decompress_safe(
                        compressed.as_ptr() as *const c_char,
                        output.as_mut_ptr() as *mut c_char,
                        compressed_len,
                        output.len() as c_int,
                    )
                };
                assert_eq!(output_len as usize, input.len(), "level {level}");
                assert_eq!(output, input, "level {level}");
            }
        }
    }

    #[test]
    fn hc_matches_upstream_bytes_for_representative_levels() {
        let cases = [
            (
                1,
                patterned_hc_input(128),
                "ff144142434445464741426a6b6c6d6e6f70303132333435363738396162636465666768691a002b144762000d4e00503334353637",
            ),
            (
                2,
                patterned_hc_input(1024),
                "ff144142434445464741426a6b6c6d6e6f70303132333435363738396162636465666768691a002b144762000f4e00320f9c0000144662000d1a000fd00034144562000f4e00320f520100144462000d1a000f86013403e3012f43444e00320f86010003e3012d42431a000f860134144162000f4e00320f860100144762000d1a000f860134144662000f4e00320f86010003e3012d45461a000f86010450666768696a",
            ),
            (
                12,
                b"the quick brown fox jumps over the lazy dog. "
                    .iter()
                    .copied()
                    .cycle()
                    .take(4096)
                    .collect::<Vec<_>>(),
                "f01074686520717569636b2062726f776e20666f78206a756d7073206f766572201f00af6c617a7920646f672e202d00ffffffffffffffffffffffffffffffca506f672e2074",
            ),
            (
                9,
                patterned_hc_input(128),
                "ff144142434445464741426a6b6c6d6e6f70303132333435363738396162636465666768691a002b144762000d1a00503334353637",
            ),
            (
                10,
                patterned_hc_input(1024),
                "ff144142434445464741426a6b6c6d6e6f70303132333435363738396162636465666768691a002b144762000f4e00320f1a0000144662000fb60039081a00144562000f1e0140011a00144462000f1e0140011a00144362000f1e0140011a00144262000f1e0140011a0005a7020fa4024235333435a7020fa40242356d6e6fa7020fa4024235666768a7020f34001550666768696a",
            ),
        ];

        for (level, input, expected_hex) in cases {
            let expected = decode_hex(expected_hex);
            let mut compressed =
                vec![0u8; unsafe { LZ4_compressBound(input.len() as c_int) } as usize];
            let compressed_len = unsafe {
                LZ4_compress_HC(
                    input.as_ptr() as *const c_char,
                    compressed.as_mut_ptr() as *mut c_char,
                    input.len() as c_int,
                    compressed.len() as c_int,
                    level,
                )
            };
            assert_eq!(compressed_len as usize, expected.len(), "level {level}");
            assert_eq!(
                &compressed[..compressed_len as usize],
                &expected,
                "level {level}"
            );
        }
    }

    #[test]
    fn fast_matches_upstream_bytes_for_representative_blocks() {
        let cases = [
            (
                1,
                b"the quick brown fox jumps over the lazy dog. "
                    .iter()
                    .copied()
                    .cycle()
                    .take(4096)
                    .collect::<Vec<_>>(),
                "f01074686520717569636b2062726f776e20666f78206a756d7073206f766572201f00916c617a7920646f672e0e000f2d00ffffffffffffffffffffffffffffffc6506f672e2074",
            ),
            (
                1,
                patterned_hc_input(512),
                "ff144142434445464741426a6b6c6d6e6f70303132333435363738396162636465666768691a002b144762000f4e00320f9c000000bd0001c4000fb60039086800011f010062000f1e01400168000281013f4344456c012d014e000fba010000bd0001880109d401506e6f703031",
            ),
            (
                4,
                patterned_hc_input(512),
                "ff2e4142434445464741426a6b6c6d6e6f70303132333435363738396162636465666768696a6b6c6d6e6f7030313233343536373839616263646566676869340011144762000f3400180f68001a144662000fb60039088200144562000f1e0140016800144462000f6c012d014e000fa0010003e301294344d401506e6f703031",
            ),
        ];

        for (acceleration, input, expected_hex) in cases {
            let expected = decode_hex(expected_hex);
            let mut compressed =
                vec![0u8; unsafe { LZ4_compressBound(input.len() as c_int) } as usize];
            let compressed_len = unsafe {
                LZ4_compress_fast(
                    input.as_ptr() as *const c_char,
                    compressed.as_mut_ptr() as *mut c_char,
                    input.len() as c_int,
                    compressed.len() as c_int,
                    acceleration,
                )
            };
            assert_eq!(compressed_len as usize, expected.len(), "{acceleration}");
            assert_eq!(
                &compressed[..compressed_len as usize],
                &expected,
                "{acceleration}"
            );
        }
    }

    #[test]
    fn fast_continue_matches_upstream_bytes_with_dictionary() {
        unsafe {
            let dict = b"abcdefghijklmnop0123456789abcdefghijklmnop0123456789";
            let input = b"abcdefghijklmnop0123456789ZZabcdefghijklmnop0123456789";
            for acceleration in [1, 4] {
                let expected = decode_hex("0f1a00072f5a5a1c0002503536373839");
                let stream = LZ4_createStream();
                assert!(!stream.is_null());
                assert_eq!(
                    LZ4_loadDict(stream, dict.as_ptr() as *const c_char, dict.len() as c_int),
                    dict.len() as c_int
                );

                let mut compressed = vec![0u8; LZ4_compressBound(input.len() as c_int) as usize];
                let compressed_len = LZ4_compress_fast_continue(
                    stream,
                    input.as_ptr() as *const c_char,
                    compressed.as_mut_ptr() as *mut c_char,
                    input.len() as c_int,
                    compressed.len() as c_int,
                    acceleration,
                );
                LZ4_freeStream(stream);

                assert_eq!(compressed_len as usize, expected.len(), "{acceleration}");
                assert_eq!(
                    &compressed[..compressed_len as usize],
                    &expected,
                    "{acceleration}"
                );
            }
        }
    }

    #[test]
    fn fast_continue_matches_c_blosc2_lz4_dictionary_block() {
        unsafe {
            let dict = include_bytes!("../tests/fixtures/blosc2_rust_source_lz4_dict_case7.dict");
            let input = include_bytes!("../tests/fixtures/blosc2_rust_source_lz4_dict_case7.input");
            let expected =
                include_bytes!("../tests/fixtures/blosc2_rust_source_lz4_dict_case7.expected");

            let stream = LZ4_createStream();
            assert!(!stream.is_null());
            assert_eq!(
                LZ4_loadDict(stream, dict.as_ptr() as *const c_char, dict.len() as c_int),
                dict.len() as c_int
            );

            let mut compressed = vec![0u8; LZ4_compressBound(input.len() as c_int) as usize];
            let compressed_len = LZ4_compress_fast_continue(
                stream,
                input.as_ptr() as *const c_char,
                compressed.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                compressed.len() as c_int,
                1,
            );
            LZ4_freeStream(stream);

            assert_eq!(
                compressed_len as usize,
                expected.len(),
                "C-Blosc2 rust_source/7 LZ4 dictionary block length"
            );
            assert_eq!(
                &compressed[..compressed_len as usize],
                &expected[..],
                "C-Blosc2 rust_source/7 LZ4 dictionary block bytes"
            );
        }
    }

    // Byte-for-byte parity across *multiple* LZ4_compress_fast_continue() calls,
    // exercising the persistent hash table / currentOffset / dictSize state. The
    // fixtures are produced by upstream C compressing the 64 KiB blosc input in
    // two 32 KiB blocks, each in its own buffer (the `usingExtDict` path this
    // copy-based port mirrors — see tools/upstream_stream_fixtures.c), both
    // without a dictionary and after LZ4_loadDict.
    #[test]
    fn fast_continue_multiblock_matches_upstream_bytes() {
        unsafe {
            let input = include_bytes!("../tests/fixtures/blosc2_rust_source_lz4_dict_case7.input");
            let dict = include_bytes!("../tests/fixtures/blosc2_rust_source_lz4_dict_case7.dict");
            let half = input.len() / 2;
            let (b1, b2) = input.split_at(half);
            // The upstream fixture generator uses two separate allocations.
            let b1 = b1.to_vec();
            let b2 = b2.to_vec();

            let cases: [(&[u8], &[u8], &[u8]); 2] = [
                (
                    &[],
                    include_bytes!("../tests/fixtures/stream_nodict_2block.b1"),
                    include_bytes!("../tests/fixtures/stream_nodict_2block.b2"),
                ),
                (
                    dict,
                    include_bytes!("../tests/fixtures/stream_dict_2block.b1"),
                    include_bytes!("../tests/fixtures/stream_dict_2block.b2"),
                ),
            ];

            for (dict_bytes, exp1, exp2) in cases {
                let stream = LZ4_createStream();
                assert!(!stream.is_null());
                if !dict_bytes.is_empty() {
                    LZ4_loadDict(
                        stream,
                        dict_bytes.as_ptr() as *const c_char,
                        dict_bytes.len() as c_int,
                    );
                }

                let mut c1 = vec![0u8; LZ4_compressBound(b1.len() as c_int) as usize];
                let n1 = LZ4_compress_fast_continue(
                    stream,
                    b1.as_ptr() as *const c_char,
                    c1.as_mut_ptr() as *mut c_char,
                    b1.len() as c_int,
                    c1.len() as c_int,
                    1,
                );
                assert_eq!(n1 as usize, exp1.len(), "block1 length");
                assert_eq!(&c1[..n1 as usize], exp1, "block1 bytes");

                let mut c2 = vec![0u8; LZ4_compressBound(b2.len() as c_int) as usize];
                let n2 = LZ4_compress_fast_continue(
                    stream,
                    b2.as_ptr() as *const c_char,
                    c2.as_mut_ptr() as *mut c_char,
                    b2.len() as c_int,
                    c2.len() as c_int,
                    1,
                );
                assert_eq!(n2 as usize, exp2.len(), "block2 length");
                assert_eq!(&c2[..n2 as usize], exp2, "block2 bytes");

                LZ4_freeStream(stream);
            }
        }
    }

    #[test]
    fn hc_frame_matches_upstream_bytes_for_representative_input() {
        unsafe {
            let input = patterned_hc_input(1024);
            let cases = [
                (
                    9,
                    "04224d186440a78f000000ff144142434445464741426a6b6c6d6e6f70303132333435363738396162636465666768691a002b144762000e4e000f680033144662000eb6000f680033144562000f1e0140011a00144462002f6869860143144362002f61628601430445023f43333486014305a7022f6d6e86014305a7022f666786014305a7022f383986014305a7020f34001550666768696a00000000e112173a",
                ),
                (
                    10,
                    "04224d186440a796000000ff144142434445464741426a6b6c6d6e6f70303132333435363738396162636465666768691a002b144762000f4e00320f1a0000144662000fb60039081a00144562000f1e0140011a00144462000f1e0140011a00144362000f1e0140011a00144262000f1e0140011a0005a7020fa4024235333435a7020fa40242356d6e6fa7020fa4024235666768a7020f34001550666768696a00000000e112173a",
                ),
                (
                    12,
                    "04224d186440a78f000000ff144142434445464741426a6b6c6d6e6f70303132333435363738396162636465666768691a002b144762000e4e000f680033144662000fb60039081a00144562000f1e0140011a00144462002f6869860143144362002f6162860143144262002f333486014305a7022f6d6e86014305a7022f666786014305a7022f383986014305a7020f34001550666768696a00000000e112173a",
                ),
            ];

            for (level, expected_hex) in cases {
                let expected = decode_hex(expected_hex);
                let prefs = hc_frame_fixture_prefs(level);
                let bound = LZ4F_compressFrameBound(input.len(), &prefs);
                let mut encoded = vec![0u8; bound];
                let encoded_len = LZ4F_compressFrame(
                    encoded.as_mut_ptr() as *mut c_void,
                    encoded.len(),
                    input.as_ptr() as *const c_void,
                    input.len(),
                    &prefs,
                );

                assert_eq!(LZ4F_isError(encoded_len), 0, "level {level}");
                assert_eq!(encoded_len, expected.len(), "level {level}");
                assert_eq!(&encoded[..encoded_len], &expected, "level {level}");
            }
        }
    }

    #[test]
    fn frame_level_two_switches_to_mid_compression() {
        unsafe {
            let input = patterned_hc_input(32 * 1024);
            let mut expected = Vec::new();
            for level in [0, 1, 2] {
                let prefs = hc_frame_fixture_prefs(level);
                let mut encoded = vec![0u8; LZ4F_compressFrameBound(input.len(), &prefs)];
                let encoded_len = LZ4F_compressFrame(
                    encoded.as_mut_ptr() as *mut c_void,
                    encoded.len(),
                    input.as_ptr() as *const c_void,
                    input.len(),
                    &prefs,
                );
                assert_eq!(LZ4F_isError(encoded_len), 0, "level {level}");
                encoded.truncate(encoded_len);
                if level == 0 {
                    expected = encoded;
                } else if level == 2 {
                    assert_ne!(encoded, expected);
                } else {
                    assert_eq!(encoded, expected, "level {level}");
                }
            }
        }
    }

    #[test]
    fn hc_frame_cdict_matches_upstream_bytes() {
        unsafe {
            let dict = b"abcdefghijklmnop0123456789abcdefghijklmnop0123456789";
            let input = b"abcdefghijklmnop0123456789ZZabcdefghijklmnop0123456789";
            let expected = decode_hex(
                "04224d186440a7100000000f1a00072f5a5a1c000250353637383900000000af554433",
            );
            let prefs = hc_frame_fixture_prefs(9);
            let cdict = LZ4F_createCDict(dict.as_ptr() as *const c_void, dict.len());
            assert!(!cdict.is_null());
            let mut cctx = LZ4FCompressionContext(ptr::null_mut());
            assert_eq!(LZ4F_createCompressionContext(&mut cctx, LZ4F_VERSION), 0);
            let mut encoded = vec![0u8; LZ4F_compressFrameBound(input.len(), &prefs)];
            let encoded_len = LZ4F_compressFrame_usingCDict(
                cctx,
                encoded.as_mut_ptr() as *mut c_void,
                encoded.len(),
                input.as_ptr() as *const c_void,
                input.len(),
                cdict,
                &prefs,
            );
            LZ4F_freeCompressionContext(cctx);
            LZ4F_freeCDict(cdict);

            assert_eq!(LZ4F_isError(encoded_len), 0);
            assert_eq!(encoded_len, expected.len());
            assert_eq!(&encoded[..encoded_len], &expected);
        }
    }

    #[test]
    fn hc_multiblock_frame_matches_upstream_hashes() {
        unsafe {
            let input = patterned_hc_input(150_000);
            let cases = [
                (9, 4504usize, 0x859b_76b8u32),
                (12, 4504usize, 0x8eb7_3b33u32),
            ];

            for (level, expected_len, expected_hash) in cases {
                let prefs = hc_frame_fixture_prefs(level);
                let mut encoded = vec![0u8; LZ4F_compressFrameBound(input.len(), &prefs)];
                let encoded_len = LZ4F_compressFrame(
                    encoded.as_mut_ptr() as *mut c_void,
                    encoded.len(),
                    input.as_ptr() as *const c_void,
                    input.len(),
                    &prefs,
                );

                assert_eq!(LZ4F_isError(encoded_len), 0, "level {level}");
                assert_eq!(encoded_len, expected_len, "level {level}");
                assert_eq!(
                    xxhash32(&encoded[..encoded_len], 0),
                    expected_hash,
                    "level {level}"
                );
            }
        }
    }

    #[test]
    fn hc_large_frame_matches_upstream_hash() {
        unsafe {
            let input = patterned_hc_input(8 * 1024 * 1024);
            let prefs = hc_frame_fixture_prefs(9);
            let mut encoded = vec![0u8; LZ4F_compressFrameBound(input.len(), &prefs)];
            let encoded_len = LZ4F_compressFrame(
                encoded.as_mut_ptr() as *mut c_void,
                encoded.len(),
                input.as_ptr() as *const c_void,
                input.len(),
                &prefs,
            );

            assert_eq!(LZ4F_isError(encoded_len), 0);
            assert_eq!(encoded_len, 199_444);
            assert_eq!(xxhash32(&encoded[..encoded_len], 0), 0x6f9f_bc8e);
        }
    }

    #[test]
    fn hc_large_frame_with_cli_block_size_matches_upstream_hash() {
        unsafe {
            let input = patterned_hc_input(8 * 1024 * 1024);
            let mut prefs = hc_frame_fixture_prefs(9);
            prefs.frame_info.block_size_id = BlockSize::Max4MB;
            let mut encoded = vec![0u8; LZ4F_compressFrameBound(input.len(), &prefs)];
            let encoded_len = LZ4F_compressFrame(
                encoded.as_mut_ptr() as *mut c_void,
                encoded.len(),
                input.as_ptr() as *const c_void,
                input.len(),
                &prefs,
            );

            assert_eq!(LZ4F_isError(encoded_len), 0);
            assert_eq!(encoded_len, 35_508);
            assert_eq!(xxhash32(&encoded[..encoded_len], 0), 0x5af1_b15f);
        }
    }

    fn hc_frame_fixture_prefs(level: u32) -> LZ4FPreferences {
        LZ4FPreferences {
            frame_info: LZ4FFrameInfo {
                block_size_id: BlockSize::Max64KB,
                block_mode: BlockMode::Independent,
                content_checksum_flag: ContentChecksum::ChecksumEnabled,
                frame_type: FrameType::Frame,
                content_size: 0,
                dict_id: 0,
                block_checksum_flag: BlockChecksum::NoBlockChecksum,
            },
            compression_level: level,
            auto_flush: 0,
            favor_dec_speed: 0,
            reserved: [0; 3],
        }
    }

    fn patterned_hc_input(len: usize) -> Vec<u8> {
        let pattern = b"abcdefghijklmnop0123456789";
        let mut input = vec![0u8; len];
        for i in 0..len {
            input[i] = pattern[i % pattern.len()];
            if (i % 97) < 9 {
                input[i] = b'A' + (i % 7) as u8;
            }
        }
        input
    }

    fn decode_hex(hex: &str) -> Vec<u8> {
        assert_eq!(hex.len() % 2, 0);
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect()
    }

    fn block_has_offset_below(block: &[u8], threshold: usize) -> bool {
        let mut pos = 0usize;
        while pos < block.len() {
            let token = block[pos];
            pos += 1;
            let mut lit_len = (token >> 4) as usize;
            if lit_len == 15 {
                loop {
                    if pos >= block.len() {
                        return false;
                    }
                    let value = block[pos] as usize;
                    pos += 1;
                    lit_len += value;
                    if value != 255 {
                        break;
                    }
                }
            }
            pos += lit_len;
            if pos >= block.len() {
                return false;
            }
            if pos + 2 > block.len() {
                return false;
            }
            let offset = u16::from_le_bytes([block[pos], block[pos + 1]]) as usize;
            if offset < threshold {
                return true;
            }
            pos += 2;
            if token & 0x0f == 15 {
                loop {
                    if pos >= block.len() {
                        return false;
                    }
                    let value = block[pos] as usize;
                    pos += 1;
                    if value != 255 {
                        break;
                    }
                }
            }
        }
        false
    }

    #[test]
    fn hc_ext_state_dest_size_and_stream_wrappers_round_trip() {
        let input = b"abcdefabcdefabcdefabcdef-".repeat(4096);
        let bound = unsafe { LZ4_compressBound(input.len() as c_int) } as usize;

        let state_size = LZ4_sizeofStateHC();
        assert!(state_size > 0);
        let mut state = vec![0u8; state_size as usize];
        let mut compressed = vec![0u8; bound];
        let compressed_len = unsafe {
            LZ4_compress_HC_extStateHC(
                state.as_mut_ptr() as *mut c_void,
                input.as_ptr() as *const c_char,
                compressed.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                compressed.len() as c_int,
                9,
            )
        };
        assert!(compressed_len > 0);

        let mut output = vec![0u8; input.len()];
        let output_len = unsafe {
            LZ4_decompress_safe(
                compressed.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                compressed_len,
                output.len() as c_int,
            )
        };
        assert_eq!(output_len as usize, input.len());
        assert_eq!(output, input);

        let mut source_size = input.len() as c_int;
        let mut tiny = vec![0u8; compressed_len as usize / 2];
        let partial_len = unsafe {
            LZ4_compress_HC_destSize(
                state.as_mut_ptr() as *mut c_void,
                input.as_ptr() as *const c_char,
                tiny.as_mut_ptr() as *mut c_char,
                &mut source_size,
                tiny.len() as c_int,
                9,
            )
        };
        assert!(partial_len > 0);
        assert!(source_size > 0);
        assert!(source_size < input.len() as c_int);

        let stream = unsafe { LZ4_createStreamHC() };
        assert!(!stream.is_null());
        unsafe { LZ4_resetStreamHC_fast(stream, 9) };
        let mut streamed = vec![0u8; bound];
        let streamed_len = unsafe {
            LZ4_compress_HC_continue(
                stream,
                input.as_ptr() as *const c_char,
                streamed.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                streamed.len() as c_int,
            )
        };
        assert!(streamed_len > 0);
        unsafe { LZ4_freeStreamHC(stream) };

        output.fill(0);
        let output_len = unsafe {
            LZ4_decompress_safe(
                streamed.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                streamed_len,
                output.len() as c_int,
            )
        };
        assert_eq!(output_len as usize, input.len());
        assert_eq!(output, input);
    }

    #[test]
    fn hc_deprecated_state_wrappers_round_trip_and_reset() {
        let input = b"deprecated-state-hc-wrapper-".repeat(2048);
        let bound = unsafe { LZ4_compressBound(input.len() as c_int) } as usize;
        let state_size = LZ4_sizeofStreamStateHC();
        assert!(state_size > 0);
        let mut state = vec![0u8; state_size as usize];

        let reset = unsafe {
            LZ4_resetStreamStateHC(
                state.as_mut_ptr() as *mut c_void,
                input.as_ptr() as *mut c_char,
            )
        };
        assert_eq!(reset, 0);
        assert_eq!(
            unsafe { LZ4_resetStreamStateHC(ptr::null_mut(), ptr::null_mut()) },
            1
        );

        let mut compressed = vec![0u8; bound];
        let compressed_len = unsafe {
            LZ4_compressHC2_withStateHC(
                state.as_mut_ptr() as *mut c_void,
                input.as_ptr() as *const c_char,
                compressed.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                9,
            )
        };
        assert!(compressed_len > 0);

        let mut output = vec![0u8; input.len()];
        let output_len = unsafe {
            LZ4_decompress_safe(
                compressed.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                compressed_len,
                output.len() as c_int,
            )
        };
        assert_eq!(output_len as usize, input.len());
        assert_eq!(output, input);

        let mut limited = vec![0u8; compressed_len as usize];
        let limited_len = unsafe {
            LZ4_compressHC_limitedOutput_withStateHC(
                state.as_mut_ptr() as *mut c_void,
                input.as_ptr() as *const c_char,
                limited.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                limited.len() as c_int,
            )
        };
        assert!(limited_len > 0);

        output.fill(0);
        let output_len = unsafe {
            LZ4_decompress_safe(
                limited.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                limited_len,
                output.len() as c_int,
            )
        };
        assert_eq!(output_len as usize, input.len());
        assert_eq!(output, input);
    }

    #[test]
    fn hc_stream_compression_references_loaded_dictionary() {
        unsafe {
            let dict = b"abcdefghijklmnop".to_vec();
            let input = b"abcdefghijklmnop";
            let stream = LZ4_createStreamHC();
            assert!(!stream.is_null());
            assert_eq!(
                LZ4_loadDictHC(stream, dict.as_ptr() as *const c_char, dict.len() as c_int),
                dict.len() as c_int
            );

            let mut compressed = vec![0u8; LZ4_compressBound(input.len() as c_int) as usize];
            let compressed_len = LZ4_compress_HC_continue(
                stream,
                input.as_ptr() as *const c_char,
                compressed.as_mut_ptr() as *mut c_char,
                input.len() as c_int,
                compressed.len() as c_int,
            );
            assert!(compressed_len > 0);
            assert!((compressed_len as usize) < input.len() + 1);
            LZ4_freeStreamHC(stream);

            let mut output = vec![0u8; input.len()];
            let output_len = LZ4_decompress_safe_usingDict(
                compressed.as_ptr() as *const c_char,
                output.as_mut_ptr() as *mut c_char,
                compressed_len,
                output.len() as c_int,
                dict.as_ptr() as *const c_char,
                dict.len() as c_int,
            );
            assert_eq!(output_len as usize, input.len());
            assert_eq!(output, input);
        }
    }

    #[test]
    fn hc_mid_levels_continue_match_upstream_bytes_with_dictionary() {
        unsafe {
            let dict = b"abcdefghijklmnop0123456789abcdefghijklmnop0123456789";
            let input = b"abcdefghijklmnop0123456789ZZabcdefghijklmnop0123456789";
            let expected = decode_hex("0f1a00072f5a5a1c0002503536373839");

            for level in [1, 2] {
                let stream = LZ4_createStreamHC();
                assert!(!stream.is_null());
                LZ4_setCompressionLevel(stream, level);
                assert_eq!(
                    LZ4_loadDictHC(stream, dict.as_ptr() as *const c_char, dict.len() as c_int),
                    dict.len() as c_int
                );

                let mut compressed = vec![0u8; LZ4_compressBound(input.len() as c_int) as usize];
                let compressed_len = LZ4_compress_HC_continue(
                    stream,
                    input.as_ptr() as *const c_char,
                    compressed.as_mut_ptr() as *mut c_char,
                    input.len() as c_int,
                    compressed.len() as c_int,
                );
                LZ4_freeStreamHC(stream);

                assert_eq!(compressed_len as usize, expected.len(), "level {level}");
                assert_eq!(
                    &compressed[..compressed_len as usize],
                    &expected,
                    "level {level}"
                );
            }
        }
    }

    /// Targeted byte-level parity check for HC pattern-analysis across the
    /// dictionary/prefix boundary. The dictionary ends in a 200-byte run of
    /// `'A'`, and the input also contains a 200-byte run of `'A'` partway
    /// through, so the HC pattern-analysis branch can extend its pattern
    /// reverse-count into the dict area only as far as upstream allows.
    #[test]
    fn hc_pattern_analysis_across_dict_boundary_matches_upstream_bytes() {
        let mut dict = vec![b'A'; 200];
        for i in 0..56 {
            dict.push(b'a' + ((i % 26) as u8));
        }
        assert_eq!(dict.len(), 256);

        let mut input = Vec::with_capacity(512);
        for i in 0..64 {
            input.push(b'b' + ((i % 13) as u8));
        }
        input.extend(std::iter::repeat_n(b'A', 200));
        for i in 0..(512 - 264) {
            input.push(b'c' + ((i % 13) as u8));
        }
        assert_eq!(input.len(), 512);

        let cases: &[(c_int, &str)] = &[
            (3, "091d000f0d00201f410100b408e0001f6f0d00d3506c6d6e6f63"),
            (4, "091d000f0d00201f410100b40924010f0d00d3506c6d6e6f63"),
            (5, "091d000f0d00201f410100b40924010f0d00d3506c6d6e6f63"),
            (6, "091d000f0d00201f410100b40924010f0d00d3506c6d6e6f63"),
            (7, "091d000f0d00201f410100b40924010f0d00d3506c6d6e6f63"),
            (8, "091d000f0d00201f410100b40924010f0d00d3506c6d6e6f63"),
            (9, "091d000f0d00200f4001b50924010f0d00d3506c6d6e6f63"),
            (10, "091d000f0d00200f4001b50924010f0d00d3506c6d6e6f63"),
            (11, "091d000f0d00200f4001b50924010f0d00d3506c6d6e6f63"),
            (12, "091d000f0d00200f4001b50924010f0d00d3506c6d6e6f63"),
        ];

        for (level, expected_hex) in cases {
            let expected = decode_hex(expected_hex);
            unsafe {
                let stream = LZ4_createStreamHC();
                assert!(!stream.is_null());
                LZ4_resetStreamHC_fast(stream, *level);
                assert_eq!(
                    LZ4_loadDictHC(stream, dict.as_ptr() as *const c_char, dict.len() as c_int),
                    dict.len() as c_int
                );

                let mut compressed = vec![0u8; LZ4_compressBound(input.len() as c_int) as usize];
                let compressed_len = LZ4_compress_HC_continue(
                    stream,
                    input.as_ptr() as *const c_char,
                    compressed.as_mut_ptr() as *mut c_char,
                    input.len() as c_int,
                    compressed.len() as c_int,
                );
                LZ4_freeStreamHC(stream);

                assert_eq!(compressed_len as usize, expected.len(), "level {level}");
                assert_eq!(
                    &compressed[..compressed_len as usize],
                    &expected,
                    "level {level}"
                );
            }
        }
    }

    /// Byte-level parity check for `LZ4_compress_HC_continue()` on the
    /// optimal HC levels (10..=12) with a 256-byte loaded dictionary and a
    /// 1024-byte input. Mirrors the hash-chain version below but covers
    /// `compress_block_hc_optimal()` with a non-zero `base`.
    #[test]
    fn hc_optimal_levels_continue_match_upstream_bytes_with_dictionary() {
        let dict = patterned_hc_input(256);
        let mut input = patterned_hc_input(1024);
        for (i, byte) in input.iter_mut().enumerate() {
            *byte ^= ((i >> 7) & 1) as u8;
        }
        let cases: &[(c_int, &str)] = &[
            (10, "0f00016dff0b39386063626564676669686b6a6d6c6f6e7131303332353437361a00159e47464043424544474634000f4e00100fd00010144562010f1e014010339c00234544c4000e04010f1e012e011a00144262000e34000fd000330445021f434e001e0fd00014234043c4000f1e013d049c0005a7020fa40342356d6e6fa7030a1a000fd00037144409030f34001550676669686b"),
            (11, "0f00016dff0b39386063626564676669686b6a6d6c6f6e7131303332353437361a00159e47464043424544474634000f4e00100fd00010144562010f1e014010339c00234544c4000f0401260f1a000c144262000e34000fd000330445021f434e001e0fd00014234043c4000f1e013d049c0005a7020ea4030fee013305a7030a1a000fd00037144409030f34001550676669686b"),
            (12, "0f00016dff0b39386063626564676669686b6a6d6c6f6e7131303332353437361a00159f474640434245444746340018061a000fd00010144562010f1e014010339c00234544c4000f0401260f1a000c144262000e34000fd000330445021f434e001e0fd00014234043c4000f1e013d049c0005a7020fa40341001a0005a7030a1a000fd00037144409030f34001550676669686b"),
        ];

        for (level, expected_hex) in cases {
            let expected = decode_hex(expected_hex);
            unsafe {
                let stream = LZ4_createStreamHC();
                assert!(!stream.is_null());
                LZ4_resetStreamHC_fast(stream, *level);
                assert_eq!(
                    LZ4_loadDictHC(stream, dict.as_ptr() as *const c_char, dict.len() as c_int),
                    dict.len() as c_int
                );

                let mut compressed = vec![0u8; LZ4_compressBound(input.len() as c_int) as usize];
                let compressed_len = LZ4_compress_HC_continue(
                    stream,
                    input.as_ptr() as *const c_char,
                    compressed.as_mut_ptr() as *mut c_char,
                    input.len() as c_int,
                    compressed.len() as c_int,
                );
                LZ4_freeStreamHC(stream);

                assert_eq!(compressed_len as usize, expected.len(), "level {level}");
                assert_eq!(
                    &compressed[..compressed_len as usize],
                    &expected,
                    "level {level}"
                );
            }
        }
    }

    /// Byte-level parity check for `LZ4_compress_HC_continue()` across the
    /// hash-chain HC levels (3..=9) with a 256-byte loaded dictionary and a
    /// 1024-byte input. Fixtures were produced by the upstream C library
    /// using the same `patterned_hc_input()` helper the Rust tests use.
    #[test]
    fn hc_hashchain_levels_continue_match_upstream_bytes_with_dictionary() {
        let dict = patterned_hc_input(256);
        let mut input = patterned_hc_input(1024);
        for (i, byte) in input.iter_mut().enumerate() {
            *byte ^= ((i >> 7) & 1) as u8;
        }
        let cases: &[(c_int, &str)] = &[
            (3, "0f00016dff0b39386063626564676669686b6a6d6c6f6e7131303332353437361a00159e47464043424544474634000f4e00100fd00010144562010fea00070f1a0027009c00234544c4000fb600070f1a002b144262000e34000fd000330445021f434e001e0fd0001403e3012f40431e013d049c0005a7020fb600070f1a002b05a7030a1a000fd000370445021f4734001550676669686b"),
            (4, "0f00016dff0b39386063626564676669686b6a6d6c6f6e7131303332353437361a00159e47464043424544474634000f4e00100fd00010144562010f1e014010339c00234544c4000e04010f1e012e011a00144262000e34000fd000330445021f434e001e0fd0001403e3012f40431e013d049c0005a7020ed4010fee013305a7030a1a000fd000370445021f4734001550676669686b"),
            (5, "0f00016dff0b39386063626564676669686b6a6d6c6f6e7131303332353437361a00159e47464043424544474634000f4e00100fd00010144562010f1e014010339c00234544c4000e04010f1e012e011a00144262000e34000fd000330445021f434e001e0fd0001403e3012f40431e013d049c0005a7020ed4010f0c033305a7030a1a000fd000370445021f4734001550676669686b"),
            (6, "0f00016dff0b39386063626564676669686b6a6d6c6f6e7131303332353437361a00159e47464043424544474634000f4e00100fd00010144562010f1e014010339c00234544c4000e04010f1e012e011a00144262000e34000fd000330445021f434e001e0fd0001403e3012f40431e013d049c0005a7020fa40342356d6e6fa7030a1a000fd000370445021f4734001550676669686b"),
            (7, "0f00016dff0b39386063626564676669686b6a6d6c6f6e7131303332353437361a00159e47464043424544474634000f4e00100fd00010144562010f1e014010339c00234544c4000e04010f1e012e011a00144262000e34000fd000330445021f434e001e0fd0001403e3012f40431e013d049c0005a7020fa40342356d6e6fa7030a1a000fd000370445021f4734001550676669686b"),
            (8, "0f00016dff0b39386063626564676669686b6a6d6c6f6e7131303332353437361a00159e47464043424544474634000f4e00100fd00010144562010f1e014010339c00234544c4000e04010f1e012e011a00144262000e34000fd000330445021f434e001e0fd0001403e3012f40431e013d049c0005a7020fa40342356d6e6fa7030a1a000fd000370445021f4734001550676669686b"),
            (9, "0f00016dff0b39386063626564676669686b6a6d6c6f6e7131303332353437361a00159e47464043424544474634000f4e00100fd00010144562010f1e014010339c00234544c4000e04010f1e012e011a00144262000e34000fd000330445021f434e001e0fd0001403e3012f40431e013d049c0005a7020fa40342356d6e6fa7030a1a000fd000370445021f4734001550676669686b"),
        ];

        for (level, expected_hex) in cases {
            let expected = decode_hex(expected_hex);
            unsafe {
                let stream = LZ4_createStreamHC();
                assert!(!stream.is_null());
                LZ4_resetStreamHC_fast(stream, *level);
                assert_eq!(
                    LZ4_loadDictHC(stream, dict.as_ptr() as *const c_char, dict.len() as c_int),
                    dict.len() as c_int
                );

                let mut compressed = vec![0u8; LZ4_compressBound(input.len() as c_int) as usize];
                let compressed_len = LZ4_compress_HC_continue(
                    stream,
                    input.as_ptr() as *const c_char,
                    compressed.as_mut_ptr() as *mut c_char,
                    input.len() as c_int,
                    compressed.len() as c_int,
                );
                LZ4_freeStreamHC(stream);

                assert_eq!(compressed_len as usize, expected.len(), "level {level}");
                assert_eq!(
                    &compressed[..compressed_len as usize],
                    &expected,
                    "level {level}"
                );
            }
        }
    }
}
