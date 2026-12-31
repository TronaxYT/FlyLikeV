#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="$ROOT/dist/fly-like-v"

cd "$ROOT"
cargo build --release

rm -rf "$OUT"
mkdir -p "$OUT"
cp "$ROOT/mod.toml" "$ROOT/icon.svg" "$ROOT/logo.png" "$ROOT/README.md" "$ROOT/LICENSE" "$OUT/"
cp "$ROOT/target/release/libfly_like_v.so" "$OUT/libfly_like_v.so"

echo "Packaged PengVIn mod at: $OUT"
ls -lh "$OUT"
