#!/usr/bin/env bash
# Talune Dev (macOS) - app (com -v / --verbose opcional)
# Uso: ./dev-talune.sh [-v|--verbose]

set -eo pipefail

VERBOSE=false
for arg in "$@"; do
  case "$arg" in
    -v|--verbose|-Verbose)
      VERBOSE=true
      shift
      ;;
  esac
done

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ -f "$SCRIPT_DIR/package.json" ]; then
  RAIZ="$SCRIPT_DIR"
elif [ -f "$SCRIPT_DIR/talune-client/package.json" ]; then
  RAIZ="$SCRIPT_DIR/talune-client"
elif [ -f "$SCRIPT_DIR/../package.json" ]; then
  RAIZ="$(cd "$SCRIPT_DIR/.." && pwd)"
else
  RAIZ="$(pwd)"
fi

LOGS="/tmp/tleng/logs"
LOG_APP="$LOGS/tauri-dev.log"
mkdir -p "$LOGS"

cd "$RAIZ"

# [0/2] Encerrando app anterior
if pgrep -f "target/debug/talune-client" >/dev/null 2>&1 || pgrep -x "talune-client" >/dev/null 2>&1; then
  echo "[0/2] Encerrando app anterior..."
  pkill -f "target/debug/talune-client" 2>/dev/null || true
  pkill -x "talune-client" 2>/dev/null || true
  sleep 1
fi

# [1/2] Motor macOS in-process
echo "[1/2] Motor macOS é in-process (MacEngine via CoreAudio). Não requer daemon."

# [2/2] Liberar porta 1420 se houver processo Vite anterior preso
if lsof -ti:1420 >/dev/null 2>&1; then
  echo "[2/2] Liberando porta 1420 (processo Vite anterior)..."
  lsof -ti:1420 | xargs kill -9 2>/dev/null || true
  sleep 1
fi

for _ in $(seq 1 10); do
  if ! lsof -ti:1420 >/dev/null 2>&1; then
    break
  fi
  sleep 1
done

if lsof -ti:1420 >/dev/null 2>&1; then
  echo "ERRO: porta 1420 ocupada após 10s (vite anterior?). Libere e rode de novo."
  exit 1
fi

echo "[2/2] Subindo app... (log: $LOG_APP)"

if [ "$VERBOSE" = true ]; then
  npx tauri dev 2>&1 | tee "$LOG_APP"
else
  npx tauri dev
fi
