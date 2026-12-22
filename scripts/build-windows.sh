#!/usr/bin/env bash
# P30: cross para Windows (x86_64-pc-windows-gnu) + zip portable.
# Exige o target instalado: rustup target add x86_64-pc-windows-gnu
# (mingw-w64 no PATH para linkar). Sem rede/release aqui: só artefato local.
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="$(grep -m1 '^version' Cargo.toml | sed 's/.*"\(.*\)"/\1/')"
DIST="dist"
OUT="$DIST/talune-$VERSION-x86_64-windows-portable.zip"

cargo build --release --target x86_64-pc-windows-gnu
mkdir -p "$DIST"
rm -f "$OUT"
zip -j "$OUT" "target/x86_64-pc-windows-gnu/release/talune.exe" THIRD-PARTY.md CHANGELOG.md
echo "zip: $OUT"
