#!/usr/bin/env bash
# P30: empacota o tarball linux talune-<ver>-x86_64-linux.tar.gz
# (bin + .desktop + ícone + docs). Uso: BIN=target/release/talune ./scripts/build-tarball.sh
# (DIST_DIR=dir temporário para o check não tocar em dist/).
set -euo pipefail
cd "$(dirname "$0")/.."

BIN="${BIN:-target/debug/talune}"
VERSION="$(grep -m1 '^version' Cargo.toml | sed 's/.*"\(.*\)"/\1/')"
DIST="${DIST_DIR:-dist}"
STAGE="$DIST/stage/talune"
OUT="$DIST/talune-$VERSION-x86_64-linux.tar.gz"

[[ -x "$BIN" ]] || { echo "build-tarball: binário não encontrado: $BIN" >&2; exit 1; }

rm -rf "$STAGE"
mkdir -p "$STAGE"
cp "$BIN" "$STAGE/talune"
cp packaging/com.talune.client.desktop "$STAGE/"
cp packaging/com.talune.client.svg "$STAGE/"
cp THIRD-PARTY.md CHANGELOG.md "$STAGE/"

mkdir -p "$DIST"
tar -czf "$OUT" -C "$DIST/stage" talune
echo "tarball: $OUT"
tar -tzf "$OUT"
