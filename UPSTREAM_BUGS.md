# Bugs in upstream LZ4

- Format: 1
- Upstream: LZ4 1.12.0, commit 36f36d0f3e59
- Audited: 2027-01-02, 1 round, afterwards, from the notes of the port, code differences and later upstream fixes
- Not covered: the block decoder and the fast and HC compressors were not read line by line; lz4file, custom allocators, parallel decompression, legacy and mozlz4 input, `--list`, benchmarking, option parsing, `-r`, Windows code, `examples/`, `contrib/`, big-endian and 32-bit execution; the Rust wrapper lz4-rs, whose API this crate follows

Collected on 2027-01-02, after the port had been updated to 1.12.0, by comparing the C code with the port and its history, and by
checking in 1.12.0 what upstream fixed in its `dev` branch up to 9ee3b8ac1043 (2026-12-28). The frame code (`lz4frame.c`) and
the compression and decompression paths of `lz4io.c` were read. The list was compiled by an AI model and has not been checked by
a person. Faults that upstream fixed in 1.11.0 to 1.12.0 are in its
[NEWS](https://github.com/lz4/lz4/blob/v1.12.0/NEWS) and are not repeated here.

B003 to B005 only concern 32-bit programs with a buffer near the top of the address space. None was seen on 64-bit systems.

### LZ4-B001: Declared content size of 0 is not enforced
- Type: validation (CWE-354)
- Effect: false-success
- Trigger: malformed-file
- Input: user
- Severity: medium
- Security: no
- Evidence: read
- Location: lz4frame.c:3050, LZ4F_decodeHeader; lz4frame.c:3345, LZ4F_decodeBlock; lz4frame.c:3559 and 3793, LZ4F_decompress
- Upstream: found in 36f36d0f3e59; latest checked: 9ee3b8ac1043 (2027-01-02); reported: https://github.com/lz4/lz4/pull/2372; fixed in: dev, commit 83b465d21f7b, not released
- Port: fixed

The value 0 also stands for "no content size in the header", and all checks are skipped for it. A frame whose header has the field
with the value 0, but which contains data, is therefore decoded without an error. Every other wrong size gives
`frameSize_wrong`. LZ4 itself does not write such a field. Suggested fix, as upstream did: remember whether the field was present.

The port remembers whether the field was present (`has_content_size` in `DecompressionCtx`, `src/sys.rs`), and returns
`frameSize_wrong` for such a frame.

### LZ4-B002: Decompression to a named pipe or device skips zeros as if the output were a regular file
- Type: logic
- Effect: rejects-valid
- Trigger: option
- Input: user
- Severity: medium
- Security: no
- Evidence: reproduced
- Location: lz4io.c:2005, LZ4IO_fwriteSparse; lz4io.c:3159, LZ4IO_decompressSrcFile
- Upstream: found in 36f36d0f3e59; latest checked: 9ee3b8ac1043 (2027-01-02); reported: no
- Port: fixed

Sparse output is on by default for everything except `stdout`; it is not checked that the output is a regular file. Segments of
32 KB of zeros are then skipped with `fseek`. Reproduced with 300,008 bytes, mostly zeros, and `lz4 -d -f z.lz4 fifo`: it stops with
`Error 72 : Sparse skip error(29): Illegal seek` and the reader gets only the first 32 KB. With `--no-sparse` it works.

From reading only: on a block device the seek succeeds, so the old contents of the device would remain where zeros belong, without
an error. Expected: use sparse output only for regular files. The port never writes sparse output.

### LZ4-B003: Capacity check of the frame input buffer can wrap around on 32-bit systems
- Type: integer (CWE-190)
- Effect: memory-write
- Trigger: environment
- Input: user
- Severity: medium
- Security: possible
- Evidence: read
- Location: lz4frame.c:2540, 2548, 2578 and 2626, LZ4F_st_update
- Upstream: found in 36f36d0f3e59; latest checked: 9ee3b8ac1043 (2027-01-02); reported: https://github.com/lz4/lz4/pull/2344; fixed in: dev, commit 18ef410b0437, not released
- Port: fixed

The checks compare `tmpIn + needed` with the end of `tmpBuff`. If the buffer is near the end of a 32-bit address space, the sum wraps
around, the buffer is not enlarged or moved, and the `memcpy` that follows writes beyond it. Needs single-threaded frame
compression with buffered input. The port compares offsets in the buffer, and its copies are bounds-checked.

### LZ4-B004: Limit of a dictionary match can wrap around in HC compression on 32-bit systems
- Type: integer (CWE-190)
- Effect: memory-read
- Trigger: environment
- Input: user
- Severity: medium
- Security: possible
- Evidence: read
- Location: lz4hc.c:518, LZ4HC_searchExtDict; lz4hc.c:1142 and 1241, LZ4HC_InsertAndGetWiderMatch
- Upstream: found in 36f36d0f3e59; latest checked: 9ee3b8ac1043 (2027-01-02); reported: https://github.com/lz4/lz4/pull/2345; fixed in: dev, commit 179009608110, not released
- Port: fixed

The rest of the dictionary is added to the input pointer before the result is limited to the end of the input. With input near the
end of the address space the sum wraps around, is not limited, and the match can be counted beyond the input. Needs an external or
attached dictionary, which includes linked blocks. The port works with positions in slices.

### LZ4-B005: Search step of HC level 2 can wrap around on 32-bit systems
- Type: integer (CWE-190)
- Effect: memory-read
- Trigger: environment
- Input: user
- Severity: medium
- Security: possible
- Evidence: read
- Location: lz4hc.c:816, LZ4MID_compress
- Upstream: found in 36f36d0f3e59; latest checked: 9ee3b8ac1043 (2027-01-02); reported: https://github.com/lz4/lz4/pull/2357; fixed in: dev, commit 6d68936eaeed, not released
- Port: fixed

Over incompressible data the step grows by one for each 512 bytes. With several MB of such input, ending near the end of the address
space, the step can wrap around to an address below the end of the search range. The loop then goes on and reads near address 0. The
fast compressor guards against this (lz4.c:1142), the HC one does not. In the port the position is an offset into the input.

### LZ4-B006: Copied HC stream state uses memory behind the copy
- Type: docs
- Effect: memory-write
- Trigger: api
- Input: option
- Severity: medium
- Security: no
- Evidence: read
- Location: lz4hc.c:2357, LZ4HC_compress_optimal; lz4hc.c:1722, LZ4_createStreamHC; lz4hc.h:214 and 289
- Upstream: found in 36f36d0f3e59; latest checked: 9ee3b8ac1043 (2027-01-02); reported: https://github.com/lz4/lz4/pull/2366; fixed in: dev, commit de5014030ec3, not released
- Port: fixed

`LZ4_createStreamHC` allocates a state followed by about 64 KB of work space, and marks this inside the state. If a program copies
the state into another `LZ4_streamHC_t`, the mark is copied too, and levels 10 to 12 then write behind the copy. The header does not
forbid copying; it even mentions copying a state with a loaded dictionary as an alternative to `LZ4_attach_HC_dictionary`. Upstream
chose to document that states must not be copied. The HC state of the port has no memory behind it and no pointers.

### LZ4-B007: Pointers outside of the buffers are computed before the range check
- Type: portability (CWE-823)
- Effect: none
- Trigger: default
- Input: user
- Severity: low
- Security: no
- Evidence: read
- Location: lz4.c:2422, 2578 and 2638, LZ4_decompress_generic; lz4.c:1154, 1377 and 1379, LZ4_compress_generic_validated; lz4.c:1272 and 1448
- Upstream: found in 36f36d0f3e59; latest checked: 9ee3b8ac1043 (2027-01-02); reported: https://github.com/lz4/lz4/pull/2364; fixed in: dev, commits af87ef700141, 364d0b18341a and f993da165d2b, not released
- Port: fixed

`op - offset`, `match + LZ4_DISTANCE_MAX` and `op + length` are computed first and compared with the limits afterwards. This is
formally undefined, also if the pointer is not used. Invalid offsets are still rejected. In 32-bit programs with input near the
end of the address space, the second expression can wrap around, and usable matches are then missed; the output is valid but may
be larger. The port compares offsets.
