#!/usr/bin/env bash
# Run each C driver against both the reference snapshot and the Rust ABI.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
reference=upstream/lz4
if [[ -d upstream/lz4-1.12.0/lib ]]; then
    reference=upstream/lz4-1.12.0
fi
lib="${LZ4_REFERENCE_DIR:-$reference}/lib"
cc -O2 -fPIC -shared -pthread -DLZ4F_MULTITHREAD=1 -I"$lib" "$lib"/{lz4,lz4hc,lz4frame,xxhash}.c -o "$work/reference.so"
cargo rustc --release --lib --features c-abi --crate-type staticlib
for suite in frame stream progressive; do
    driver="tools/upstream_${suite}_compress_audit.c"
    if [[ $suite == progressive ]]; then driver=tools/upstream_progressive_audit.c; fi
    cc -O2 -I"$lib" "$driver" "$work/reference.so" -o "$work/reference"
    cc -O2 -I"$lib" "$driver" "${CARGO_TARGET_DIR:-target}/release/liblz4.a" -ldl -lpthread -lm -o "$work/rust"
    "$work/reference" > "$work/expected"
    "$work/rust" > "$work/actual"
    diff -u "$work/expected" "$work/actual"
    printf 'Matched %s %s cases.\n' "$(wc -l < "$work/expected")" "$suite"
done
