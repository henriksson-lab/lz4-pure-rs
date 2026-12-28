# lz4-pure-rs

Pure Rust LZ4 library with the same public API as `lz4-rs`.

Translated from upstream LZ4 v1.11.1. Compressed blocks and frames match this
version on the tested inputs. Compared with v1.10.0, they differ for the fast mode,
for HC levels 2 and 10 to 12, and in rare cases for streams at other levels. All versions can decode them.

* 2026-12-28: Translation of LZ4 v1.11.1 (before: commit `9da37b2eebf082bfab6e57c49be71cc41119a40d`, between v1.10.0 and v1.11.0)
* 2026-08-01: Added CI
* 2026-06-14: one difference in output fixed
* 2026-05-26: new audit. minor semantic drift fixed. performance improved, about on par. RSS is higher and need a future audit
* 2026-05-16: docstrings added
* 2026-04-25: On par with speed of original LZ4 on the generated benchmark corpus. Passes a broad fixture suite and matches upstream output on the tested corpus/API paths. More testing should however be done

## This is an LLM-mediated faithful translation, not the original code

* You can [see how we approach translations here](https://github.com/henriksson-lab/rustification)
* In short, we mostly agree with [this manifesto](https://rewrites.bio/)
* **Check the original GitHub pages for information about the package**. This README is kept sparse on purpose. It is not meant to be the primary source of information.
* Translations are not endorsed by the original authors unless otherwise noted. **Do not send bug
  reports to the original developers**. Use the Rust translation GitHub issues page instead.
* If this is scientific code and you use it for your research:
  * Please cite the original authors
  * Behavior is not guaranteed to be the same as the original version. Be sure to specify the git commit hash of the Rust translation
  * If you like our translations, feel free to also cite [our preprint](https://doi.org/10.48550/arXiv.2608.13029)

## API

The crate currently implements the `lz4-rs` safe block, encoder, and decoder
APIs on top of a pure Rust translation. It also exposes the C-shaped `sys`
surface used by those APIs, including block compression/decompression, streaming
state APIs, frame APIs, and LZ4HC entry points.

The Rust streaming compressors own copies of their history. Callers providing
state buffers must use this build's `LZ4_sizeofState()` or `LZ4_sizeofStateHC()`
and 8-byte alignment. The sizes differ from the C structs in upstream headers.

Frames with `nb_workers` set are cut into jobs as in the C library, with the same
output, but they are compressed in the calling thread. Not translated: `lz4file`
and the functions which take custom memory allocators.

## CLI

The optional `cli` feature builds a single `lz4` binary using `clap`:

```sh
cargo run --features cli --bin lz4 -- -f input output.lz4
cargo run --features cli --bin lz4 -- -d output.lz4 restored
```

## Testing

Frame and block output is format-compatible with upstream LZ4 on the tested
paths. The test suite includes byte fixtures generated from upstream C for fast
compression, dictionary compression, frame compression, and HC compression, plus
negative frame tests for malformed headers, checksums, content-size mismatches,
oversized block headers, linked blocks, and skippable frames.

With the upstream v1.11.1 sources in `upstream/lz4-1.11.1`, run
`tools/check_frame_compression.sh` on Linux to compare frame lengths, output
hashes, bounds, errors, and streaming block bytes from the C and Rust implementations.
Set `LZ4_REFERENCE_DIR` to select another checkout. The script falls back to
`upstream/lz4` if the versioned directory is absent. Older versions can produce
different bytes.

`tools/lz4_perf_check.sh` compares the release CLI against the installed system
`lz4` on generated random, zero-filled, source-like, JSON/log-like, FASTA-like,
dictionary-heavy, binary-artifact, tar/many-small-file, and already-compressed
samples. The default check byte-compares Rust and system compressed frames for
default compression across every corpus input and for HC9-HC12 on
`source-repeat`, then validates both implementations can decode each other's
output. Set
`LZ4_PURE_PARITY_SWEEP=1` to additionally byte-compare default plus levels 1
through 12 across the full corpus (Rust `-l N`, system `-N`). As of April 25,
2026, that sweep matched system `lz4 1.9.4` for every tested corpus input and
level.

### Speed vs original `lz4 1.9.4` (3-run median)

Original benchmark baseline: this translation comes from upstream commit
`9da37b2eebf082bfab6e57c49be71cc41119a40d`, and the benchmark target was the
installed original `lz4 1.9.4` CLI.

Latest rustification roll-up rerun: 2026-07-14 at Rust repo commit
`b21ba7267b188b48a79080f3e0a448da05d11a59`, against
`/home/mahogny/miniconda3/bin/lz4` reporting original `lz4 1.9.4`. The rerun
used the generated corpus from `tools/lz4_perf_check.sh`, three runs per row,
with byte-identical compressed output for compression/HC rows and matching
decoded bytes for decompression rows. The aggregate excludes one tiny row where
the system wall time rounded to zero and reports mean system/Rust speedup 1.10x
and mean Rust/system RSS ratio 1.39 across 21 comparable nonzero paired rows.
The raw rows are tracked in `pres_rustification/benchmarks/lz4-pure-rs.tsv`.

Wall-clock from `LZ4_PURE_PERF_RUNS=3 tools/lz4_perf_check.sh`, run on
June 14, 2026, after the persistent fast-stream state work. The comparison
target is the installed original C implementation, `lz4 1.9.4`. Compressed
sizes are byte-identical to system at every level shown. The speed column is
`system time / Rust time`: values above `1.00x` mean Rust was faster, values
below `1.00x` mean Rust was slower. Several entries are short enough that one
scheduler tick changes the result, so treat single-digit differences as parity.

The numbers below are from before the translation of LZ4 v1.11.1. The compressed
sizes at fast levels and at levels 2, 10, 11 and 12 are now those of v1.11.1, so
the byte comparison needs a system `lz4` of that version.

**Compression:**

| Input | Size | Rust | System | Rust speed vs system |
|---|---:|---:|---:|---:|
| random64 | 64 MiB | 0.24 s | 0.26 s | 1.08x faster |
| zeros64 | 64 MiB | 0.04 s | 0.05 s | 1.25x faster |
| source-repeat | 110 MiB | 0.41 s | 0.40 s | 0.98x, 1.03x slower |
| loglike | 22 MiB | 0.04 s | 0.03 s | 0.75x, 1.33x slower |
| fasta-like | 43 MiB | 0.05 s | 0.05 s | 1.00x |
| dictionary-heavy | 43 MiB | 0.05 s | 0.06 s | 1.20x faster |
| binary-artifact | 1.7 MiB | 0.02 s | 0.02 s | 1.00x |
| many-small.tar | 2.0 MiB | 0.01 s | 0.01 s | 1.00x |
| already-compressed | 31 MiB | 0.15 s | 0.15 s | 1.00x |
| HC level 9 | 110 MiB | 4.01 s | 4.30 s | 1.07x faster |
| HC level 10 | 110 MiB | 5.46 s | 5.54 s | 1.01x faster |
| HC level 11 | 110 MiB | 12.17 s | 11.65 s | 0.96x, 1.04x slower |
| HC level 12 | 110 MiB | 11.06 s | 10.71 s | 0.97x, 1.03x slower |

**Decompression** (decoding a system-generated `.lz4`):

| Input | Rust | System | Rust speed vs system |
|---|---:|---:|---:|
| random64 | 0.08 s | 0.08 s | 1.00x |
| zeros64 | 0.07 s | 0.09 s | 1.29x faster |
| source-repeat | 0.17 s | 0.17 s | 1.00x |
| loglike | 0.04 s | 0.04 s | 1.00x |
| fasta-like | 0.05 s | 0.06 s | 1.20x faster |
| dictionary-heavy | 0.06 s | 0.06 s | 1.00x |
| binary-artifact | 0.01 s | 0.01 s | 1.00x |
| many-small.tar | 0.01 s | 0.01 s | 1.00x |
| already-compressed | 0.05 s | 0.05 s | 1.00x |

### Peak RSS vs original `lz4 1.9.4`

Peak resident set size from `/usr/bin/time -f %M` on the same generated files.
RSS is reported in MiB. This measures CLI process memory, not library-only
allocator pressure, and is more sensitive to libc/kernel behavior than the
timing table. Rows marked `*` were remeasured after the decoder staging-buffer
and encoder allocation changes as the max of three runs on July 7, 2026; other
rows are the earlier single-run snapshot.

**Compression RSS:**

| Input | Rust | System | Δ |
|---|---:|---:|---:|
| random64* | 10.6 MiB | 9.7 MiB | +10% |
| zeros64* | 6.6 MiB | 5.6 MiB | +17% |
| source-repeat* | 9.7 MiB | 6.6 MiB | +44% |
| loglike | 8.8 MiB | 5.9 MiB | +47% |
| fasta-like | 10.0 MiB | 5.6 MiB | +78% |
| dictionary-heavy | 9.7 MiB | 5.9 MiB | +63% |
| binary-artifact | 6.9 MiB | 4.1 MiB | +70% |
| many-small.tar | 6.5 MiB | 3.4 MiB | +90% |
| already-compressed* | 13.1 MiB | 9.7 MiB | +35% |
| HC level 9 | 9.4 MiB | 6.6 MiB | +43% |
| HC level 10 | 9.4 MiB | 6.6 MiB | +43% |
| HC level 11 | 9.1 MiB | 6.6 MiB | +38% |
| HC level 12 | 9.4 MiB | 6.6 MiB | +43% |

**Decompression RSS** (decoding a system-generated `.lz4`):

| Input | Rust | System | Δ |
|---|---:|---:|---:|
| random64* | 2.8 MiB | 1.6 MiB | +80% |
| zeros64* | 6.6 MiB | 5.6 MiB | +17% |
| source-repeat* | 7.5 MiB | 6.9 MiB | +9% |
| loglike | 7.2 MiB | 6.2 MiB | +15% |
| fasta-like | 6.6 MiB | 5.6 MiB | +17% |
| dictionary-heavy | 7.5 MiB | 5.9 MiB | +26% |
| binary-artifact | 6.2 MiB | 4.4 MiB | +43% |
| many-small.tar | 4.7 MiB | 3.8 MiB | +25% |
| already-compressed* | 2.8 MiB | 1.6 MiB | +80% |

In short: Rust is at parity or faster than original `lz4 1.9.4` on most speed
checks in this corpus. The largest measured Rust wins are 1.29x faster
decompression on `zeros64`, 1.25x faster compression on `zeros64`, 1.20x faster
compression on `dictionary-heavy`, 1.20x faster decompression on `fasta-like`,
and 1.07x faster HC9 compression. The few sub-parity cases (`loglike`
compression at 1.33x slower, HC11/HC12 at ~1.03-1.04x slower) are within
single-tick measurement noise. The main cost is memory: the Rust CLI currently
uses a few more MiB of RSS than the original C CLI. The post-change decoder
staging-buffer work reduced the raw/incompressible decompression cases from
about 10.3 MiB to about 2.8 MiB, while compression RSS remains above system on
some large-block inputs.

## License

License is the same as the LZ4 library, i.e. it is provided as open-source software using BSD 2-Clause license.

## Citing

If you use our translation, we recommend that you also cite the precise version you use. If you link to [crates.io](http://crates.io), you can cite the version number;
but if you link to our Git repository, for reproducibility, it is better that you provide the URL to the repository and the git hash (Github lists it high up on the page as 7 letters, under the Code button, e.g. '21751cd')

In addition, we appreciate if you cite the paper below describing the translation approach:

> Johan Henriksson. Static analysis-guided agentic AI translation enables Rust as a full stack bioinformatics language. arXiv:2608.13029, 2026. https://doi.org/10.48550/arXiv.2608.13029
