#!/usr/bin/env bash
# Linux host, stable Rust Windows GNU target, GNU binutils and MinGW dlltool.
set -euo pipefail
cd "$(dirname "$0")/../tests/consumer"
target=x86_64-pc-windows-gnu
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT

compile_client() {
    local name=$1
    shift
    local flags=(--locked --target "$target" --no-default-features "$@")
    cargo tree "${flags[@]}" --edges normal,build --prefix none --format '{p} | {f}' > "$out/$name.tree"
    if grep -E '^(proptest |windows-creusot-test |windows-creusot .*\| .*codegen)' "$out/$name.tree"; then
        echo "Test-only dependency in consumer" >&2
        exit 1
    fi
    cargo rustc "${flags[@]}" --release --lib -- --emit=obj="$out/$name.o"
    # COFF metadata can change between builds. Compare all code bytes,
    # destinations, relocations and section sizes without the object path.
    objdump -drh "$out/$name.o" | sed '1,2d' > "$out/$name.dump"
    grep -q '<consumer_identity>:' "$out/$name.dump"
    grep -Eq 'IMAGE_REL_AMD64_.*MulDiv' "$out/$name.dump"
}

compile_client plain
compile_client annotated --features verify
if grep -E '^(windows-creusot |creusot-std )' "$out/plain.tree"; then
    echo "Unexpected proof dependency in baseline" >&2
    exit 1
fi
grep -q '^windows-creusot ' "$out/annotated.tree"
diff -u "$out/plain.dump" "$out/annotated.dump"
cat "$out/annotated.dump"
echo "MulDiv consumer has identical release code and relocations on $target"

# Same application code with proof features enabled versus none.
compile_client surface --features surface
compile_client complete --features complete
if grep -E '^(windows-creusot |creusot-std )' "$out/surface.tree"; then
    echo "Unexpected proof dependency in extended baseline" >&2
    exit 1
fi
grep -q '^windows-creusot ' "$out/complete.tree"
for f in flags status utf8 locale short long sid_bytes ascii_round_trip processor drives hour status_code conversion; do
    grep -q "<consumer_${f}>:" "$out/complete.dump"
done
for api in htons ntohs htonl ntohl MultiByteToWideChar LCIDToLocaleName GetSidLengthRequired u_tolower u_toupper GetCurrentProcessorNumber GetLogicalDrives GetSystemTime RtlNtStatusToDosError VarI2FromI4; do
    grep -Eq "IMAGE_REL_AMD64_.*$api" "$out/complete.dump"
done
diff -u "$out/surface.dump" "$out/complete.dump"
echo "Fifteen representative native APIs, a status method and a flag method have identical release code and relocations"
