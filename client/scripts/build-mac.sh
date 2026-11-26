#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

BUILD_TARGET=""
RUN_TESTS=1

usage() {
  cat <<'USAGE'
Uso: ./scripts/build-mac.sh [opções]

  --universal            gera .app/.dmg universal (arm64 + x86_64)
  --target <triple>      alvo explícito (aarch64-apple-darwin, x86_64-apple-darwin)
  --no-tests             pula npm run test
  -h, --help             mostra esta ajuda

Sem opções, compila para a arquitetura desta máquina.
USAGE
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --universal)
      BUILD_TARGET="universal-apple-darwin"
      shift
      ;;
    --target)
      [ "$#" -ge 2 ] || { echo "erro: --target exige um triple" >&2; exit 1; }
      BUILD_TARGET="$2"
      shift 2
      ;;
    --no-tests)
      RUN_TESTS=0
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "erro: opção desconhecida: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
done

fail() {
  echo "erro: $*" >&2
  exit 1
}

[ "$(uname -s)" = "Darwin" ] || fail "este script roda só no macOS; no Windows gere o instalador com o build Tauri para Windows (WiX/NSIS/MSIX)"

command -v xcode-select >/dev/null 2>&1 || fail "instale as Command Line Tools: xcode-select --install"
xcode-select -p >/dev/null 2>&1 || fail "instale as Command Line Tools: xcode-select --install"
command -v node >/dev/null 2>&1 || fail "instale Node 22.12+ (https://nodejs.org ou brew install node)"
command -v npm >/dev/null 2>&1 || fail "npm não encontrado"
command -v cargo >/dev/null 2>&1 || fail "instale Rust stable (https://rustup.rs)"
command -v rustup >/dev/null 2>&1 || fail "instale rustup (https://rustup.rs)"

NODE_MAJOR="$(node -p 'process.versions.node.split(".")[0]')"
[ "$NODE_MAJOR" -ge 22 ] || fail "Node 22+ obrigatório (encontrado $(node -v))"

for repo in talune-protocol talune-core talune-audio; do
  [ -f "$ROOT/../$repo/Cargo.toml" ] || fail "clone $repo em $(cd "$ROOT/.." && pwd)/$repo"
done

if [ -z "$BUILD_TARGET" ]; then
  case "$(uname -m)" in
    arm64) BUILD_TARGET="aarch64-apple-darwin" ;;
    x86_64) BUILD_TARGET="x86_64-apple-darwin" ;;
    *) fail "arquitetura não suportada: $(uname -m)" ;;
  esac
fi

if [ "$BUILD_TARGET" = "universal-apple-darwin" ]; then
  rustup target add aarch64-apple-darwin x86_64-apple-darwin
else
  rustup target add "$BUILD_TARGET"
fi

echo "== talune: build macOS ($BUILD_TARGET) =="

npm ci
npm run check
if [ "$RUN_TESTS" = 1 ]; then
  npm run test
fi

npx tauri build --target "$BUILD_TARGET"

TARGET_JSON="$(cargo metadata --format-version 1 --no-deps --manifest-path "$ROOT/src-tauri/Cargo.toml" 2>/dev/null || true)"
TARGET_DIR="$(printf '%s' "$TARGET_JSON" | node -e 'let s="";process.stdin.on("data",(d)=>{s+=d;}).on("end",()=>{try{process.stdout.write(JSON.parse(s).target_directory);}catch{}});')"
if [ -z "$TARGET_DIR" ]; then
  if [ -n "${CARGO_TARGET_DIR:-}" ]; then
    case "$CARGO_TARGET_DIR" in
      /*) TARGET_DIR="$CARGO_TARGET_DIR" ;;
      *) TARGET_DIR="$ROOT/src-tauri/$CARGO_TARGET_DIR" ;;
    esac
  else
    TARGET_DIR="$ROOT/src-tauri/target"
  fi
fi

BUNDLE_DIR="$TARGET_DIR/$BUILD_TARGET/release/bundle"
DMG="$(find "$BUNDLE_DIR/dmg" -maxdepth 1 -name '*.dmg' -print -quit 2>/dev/null || true)"
APP="$(find "$BUNDLE_DIR/macos" -maxdepth 1 -name '*.app' -print -quit 2>/dev/null || true)"

[ -n "$DMG" ] || fail "DMG não encontrado em $BUNDLE_DIR/dmg"
[ -n "$APP" ] || fail "app não encontrado em $BUNDLE_DIR/macos"

SHA="$(shasum -a 256 "$DMG" | awk '{print $1}')"
VERSION="$(node -p 'require("./src-tauri/tauri.conf.json").version')"

case "$BUILD_TARGET" in
  aarch64-apple-darwin) ARCH_LINE='  depends_on arch: :arm64' ;;
  x86_64-apple-darwin) ARCH_LINE='  depends_on arch: :x86_64' ;;
  *) ARCH_LINE="" ;;
esac

if [ -n "${TALUNE_DMG_URL:-}" ]; then
  DMG_URL="$TALUNE_DMG_URL"
else
  DMG_URL="file://$(printf '%s' "$DMG" | sed 's/ /%20/g')"
fi

CASK_DIR="$ROOT/dist/homebrew"
CASK="$CASK_DIR/talune.rb"
mkdir -p "$CASK_DIR"

{
  echo "cask \"talune\" do"
  echo "  version \"$VERSION\""
  echo "  sha256 \"$SHA\""
  echo ""
  echo "  url \"$DMG_URL\""
  echo "  name \"Talune\""
  echo "  desc \"Desktop client for Talune\""
  echo "  homepage \"https://github.com/Velora-Audio/talune-client\""
  echo ""
  echo "  depends_on macos: :sonoma"
  if [ -n "$ARCH_LINE" ]; then
    echo "$ARCH_LINE"
  fi
  echo ""
  echo "  app \"Talune.app\""
  echo ""
  echo "  postflight_steps do"
  echo "    run \"/usr/bin/xattr\","
  echo "        args: [\"-dr\", \"com.apple.quarantine\", \"{{appdir}}/Talune.app\"],"
  echo "        must_succeed: false"
  echo "  end"
  echo ""
  echo "  uninstall quit: \"com.talune.client\""
  echo ""
  echo "  zap trash: ["
  echo "    \"~/Library/Application Support/Talune\","
  echo "    \"~/Library/Caches/Talune\","
  echo "    \"~/Library/Application Support/com.talune.client\","
  echo "    \"~/Library/Caches/com.talune.client\","
  echo "    \"~/Library/HTTPStorages/com.talune.client\","
  echo "    \"~/Library/Preferences/com.talune.client.plist\","
  echo "    \"~/Library/Saved Application State/com.talune.client.savedState\","
  echo "    \"~/Library/WebKit/com.talune.client\","
  echo "  ]"
  echo "end"
} > "$CASK"

echo ""
echo "== pronto =="
echo "app:      $APP"
echo "dmg:      $DMG"
echo "sha256:   $SHA"
echo "cask:     $CASK"
echo ""
echo "instalar nesta máquina:"
echo "  brew install --cask \"$CASK\""
echo ""
echo "para um tap público, defina TALUNE_DMG_URL com a URL do release e rode de novo."
