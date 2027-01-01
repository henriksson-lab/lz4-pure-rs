# Deviations from LZ4

- Format: 1
- Upstream: LZ4 1.12.0, commit 36f36d0f3e59
- Audited: 2027-01-02, 1 round, afterwards, from the notes of the port and code differences
- Not covered: differences in the C functions of the block API were not searched for systematically; 32-bit and big-endian execution; differences from lz4-rs, whose Rust API this crate follows

### LZ4-D001: Streams and frame contexts own their history
- Reason: safety
- Output: none
- Upstream: keeps pointers to earlier input, output and dictionaries, which the caller must leave in place
- Here: copies up to 64 KB of history, so that these buffers can be released or changed

The states have another layout and size than in C. Callers that allocate them must use `LZ4_sizeofState()` and
`LZ4_sizeofStateHC()` of this crate. `stableDst` has no effect.

### LZ4-D002: Invalid arguments are errors
- Reason: safety
- Output: none
- Upstream: null pointers and some other invalid arguments are only checked by `assert`, or not at all
- Here: returns an error code, or 0 from the block compressors

### LZ4-D003: Overlapping input and output
- Reason: safety
- Output: none
- Upstream: compresses in place if the margin is large enough
- Here: copies the input first if it overlaps the output

### LZ4-D004: Version of a frame context is checked
- Reason: safety
- Output: none
- Upstream: stores the version number given to `LZ4F_createCompressionContext` and `LZ4F_createDecompressionContext`
- Here: any other value than `LZ4F_VERSION` is an error

### LZ4-D005: C symbols are not exported by default
- Reason: api
- Output: none
- Upstream: exports the `LZ4_*` and `LZ4F_*` functions
- Here: only with the feature `c-abi`, as they would replace those of a C library in the same process

### LZ4-D006: Parts that are not included
- Reason: unsupported
- Output: none
- Upstream: has `lz4file`, custom allocators, parallel decompression, and a command line program with legacy and mozlz4 files, `--list`, `--rm`, `-r`, benchmarking and other options
- Here: none of these

### LZ4-D007: Compression level is given as -l
- Reason: api
- Output: none
- Upstream: `-1` to `-12`, and negative levels with `--fast`; `-l` selects the legacy format
- Here: `-l N` or `--level N`, from 0 to 12

### LZ4-D008: Attributes of the source file are not copied
- Reason: unsupported
- Output: none
- Upstream: new files are private until complete, then get the owner, permissions and modification time of the source
- Here: new files get the default permissions of the user

The output from a private file can therefore be readable by others, depending on the umask.

### LZ4-D009: Decompressed files are not sparse
- Reason: unsupported
- Output: none
- Upstream: skips long runs of zeros, leaving holes in the file
- Here: writes all zeros, so that the file can take more space on disk

### LZ4-D010: Compression jobs without threads on WebAssembly
- Reason: portability
- Output: none
- Upstream: starts worker threads if built with them
- Here: runs the same jobs in the calling thread
