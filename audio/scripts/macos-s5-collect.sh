#!/usr/bin/env bash
# Coletor de logs da validacao S5 CoreAudio (Task 10).
# Uso:
#   ./scripts/macos-s5-collect.sh [LOGDIR]                 # gate completo do workspace apple/
#   ./scripts/macos-s5-collect.sh [LOGDIR] -- <cmd...>    # envolve comando arbitrario com cabecalho + tee
# Requer macOS 13+ para as fases de audio; o gate compila em qualquer macOS com SDK.
set -euo pipefail

LOGDIR="${1:-$HOME/talune-s5-logs}"
if [[ "${2:-}" == "--" ]]; then
  shift 2
  WRAP=("$@")
else
  WRAP=()
fi

STAMP="$(date +%Y%m%d-%H%M%S)"
OUT="$LOGDIR/$STAMP"
mkdir -p "$OUT"

header() {
  {
    echo "== talune-audio S5 collect $STAMP =="
    date
    sw_vers || true
    uname -m
    sysctl hw.model || true
    rustc -V || true
    cargo -V || true
    git rev-parse HEAD || true
    git status --short --branch || true
  } > "$OUT/header.txt" 2>&1
  cat "$OUT/header.txt"
}

if [[ ${#WRAP[@]} -gt 0 ]]; then
  REPO="$(cd "$(dirname "$0")/../.." && pwd)"
  header
  echo "wrap: ${WRAP[*]} (repo: $REPO)" | tee -a "$OUT/header.txt"
  "${WRAP[@]}" 2>&1 | tee "$OUT/wrap.log"
  echo "log: $OUT/wrap.log"
  exit 0
fi

REPO="$(cd "$(dirname "$0")/../.." && pwd)"
header
system_profiler SPAudioDataType > "$OUT/audio-devices.txt" 2>&1 || true

cd "$REPO/apple"
cargo fmt --all --check 2>&1 | tee "$OUT/fmt.log"
cargo build --release 2>&1 | tee "$OUT/build.log"
cargo test 2>&1 | tee "$OUT/test.log"
cargo clippy --all-targets -- -D warnings 2>&1 | tee "$OUT/clippy.log"

echo "logs em: $OUT"
