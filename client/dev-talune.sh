#!/usr/bin/env bash
# Talune Dev (macOS) - motor + app (com -v / --verbose opcional)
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

# [0/3] Encerrando app anterior
if pgrep -f "target/debug/talune-client" >/dev/null 2>&1 || pgrep -x "talune-client" >/dev/null 2>&1; then
  echo "[0/3] Encerrando app anterior..."
  pkill -f "target/debug/talune-client" 2>/dev/null || true
  pkill -x "talune-client" 2>/dev/null || true
  sleep 1
fi

# [1/3] Garantir binário sidecar (exigido pelo tauri-build)
SIDECAR_DIR="$RAIZ/src-tauri/binaries"
SIDECAR_BIN=$(find "$SIDECAR_DIR" -name "taluned-win-*" 2>/dev/null | head -n 1 || true)

PRECISA_BUILD=false
if [ -z "$SIDECAR_BIN" ] || [ ! -f "$SIDECAR_BIN" ]; then
  PRECISA_BUILD=true
else
  MAIS_NOVA=$(find "$RAIZ/engine/src" "$RAIZ/engine/Cargo.toml" -type f -newer "$SIDECAR_BIN" 2>/dev/null | head -n 1 || true)
  if [ -n "$MAIS_NOVA" ]; then
    PRECISA_BUILD=true
  fi
fi

if [ "$PRECISA_BUILD" = true ]; then
  echo "[1/3] Compilando sidecar..."
  node scripts/build-sidecar.mjs
else
  echo "[1/3] Sidecar atualizado."
fi

# [2/3] Status do Motor no macOS (In-process)
echo "[2/3] Motor macOS é in-process (MacEngine via CoreAudio). Não requer daemon."

# Liberar porta 1420 se houver processo Vite anterior preso
if lsof -ti:1420 >/dev/null 2>&1; then
  echo "[2/3] Liberando porta 1420 (processo Vite anterior)..."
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

# [3/3] Subindo app
echo "[3/3] Subindo app... (log: $LOG_APP)"

if [ "$VERBOSE" = true ]; then
  npx tauri dev 2>&1 | tee "$LOG_APP"
else
  npx tauri dev
fi
