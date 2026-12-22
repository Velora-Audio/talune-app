#!/usr/bin/env bash
# P30: bundle Talune.app + .dmg ad-hoc (roda no macOS; no Linux só valida o
# Info.plist via scripts/check-matrix.sh). Ícone: .icns gerado do
# packaging/com.talune.client.svg (rsvg-convert + iconutil no mac).
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="$(grep -m1 '^version' Cargo.toml | sed 's/.*"\(.*\)"/\1/')"
BIN="${BIN:-target/release/talune}"
APP="dist/Talune.app"
DMG="dist/Talune-$VERSION-aarch64.dmg"

[[ "$(uname)" == "Darwin" ]] || { echo "build-macos-app: exige macOS (uname: $(uname))" >&2; exit 1; }
[[ -x "$BIN" ]] || { echo "build-macos-app: binário não encontrado: $BIN" >&2; exit 1; }

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/talune"
cp packaging/macos/Info.plist "$APP/Contents/"

if command -v rsvg-convert >/dev/null 2>&1; then
  mkdir -p dist/icon.iconset
  for s in 16 32 128 256 512; do
    rsvg-convert -w "$s" -h "$s" packaging/com.talune.client.svg -o "dist/icon.iconset/icon_${s}x${s}.png"
  done
  iconutil -c icns dist/icon.iconset -o "$APP/Contents/Resources/Talune.icns"
else
  echo "build-macos-app: rsvg-convert ausente, app sem ícone" >&2
fi

codesign --force --deep --sign - "$APP"
rm -f "$DMG"
hdiutil create -volname "Talune $VERSION" -srcfolder "$APP" -ov -format UDZO "$DMG"
echo "dmg: $DMG"
