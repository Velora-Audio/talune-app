#!/usr/bin/env bash
# P30: valida a matriz de distribuição (homebrew, tar, flatpak, Windows, mac, musl).
# Sem rede de release: só artefatos/manifestos locais. Falha (exit 1) se algo
# obrigatório estiver ausente ou inválido; pula (SKIP) só o que exige
# artefato opcional ainda não construído (binário musl estático, zip, dmg).
set -euo pipefail
cd "$(dirname "$0")/.."

PASS=0
FAIL=0
SKIP=0

pass() { PASS=$((PASS + 1)); echo "PASS: $1"; }
fail() { FAIL=$((FAIL + 1)); echo "FAIL: $1"; }
skip() { SKIP=$((SKIP + 1)); echo "SKIP: $1"; }

# --- (1) homebrew: fórmula do tap interno -------------------------------------
FORMULA="packaging/homebrew/talune.rb"
if [[ -f "$FORMULA" ]]; then
  if command -v ruby >/dev/null 2>&1; then
    if ruby -c "$FORMULA" >/dev/null 2>&1; then
      pass "formula ruby -c OK ($FORMULA)"
    else
      fail "formula com erro de sintaxe ($FORMULA)"
    fi
  else
    # Sem ruby neste ambiente: checagem estrutural mínima (campos exigidos).
    missing=""
    for field in "class Talune < Formula" "url " "sha256" "version"; do
      grep -q "$field" "$FORMULA" || missing="$missing [$field]"
    done
    if [[ -z "$missing" ]]; then
      pass "formula campos obrigatórios presentes, sem ruby para -c ($FORMULA)"
    else
      fail "formula sem campos:$missing ($FORMULA)"
    fi
  fi
else
  fail "fórmula homebrew ausente ($FORMULA)"
fi

CASK="packaging/homebrew/Casks/talune.rb"
if [[ -f "$CASK" ]]; then
  if grep -q "cask \"talune\"" "$CASK" && grep -q "Talune.app" "$CASK"; then
    pass "cask talune com .app ad-hoc ($CASK)"
  else
    fail "cask sem bloco esperado ($CASK)"
  fi
else
  fail "cask homebrew ausente ($CASK)"
fi

# --- (2) flatpak: manifesto ----------------------------------------------------
MANIFEST="packaging/flatpak/com.talune.client.json"
if [[ -f "$MANIFEST" ]]; then
  if python3 - "$MANIFEST" <<'EOF'
import json, sys
m = json.load(open(sys.argv[1]))
assert m.get("app-id") == "com.talune.client", "app-id"
rt = m.get("runtime", "")
assert rt.startswith("org.freedesktop.Platform"), "runtime freedesktop, veio: %r" % rt
ver = str(m.get("runtime-version", ""))
major = int(ver.split(".")[0])
assert major >= 23, "runtime-version >= 23.08, veio: %r" % ver
assert m.get("sdk", "").startswith("org.freedesktop.Sdk"), "sdk"
mods = m.get("modules", [])
assert isinstance(mods, list) and len(mods) >= 1, "modules"
names = " ".join(json.dumps(x) for x in mods).lower()
assert "rust" in names, "modulo toolchain rust"
EOF
  then
    pass "manifesto flatpak válido ($MANIFEST)"
  else
    fail "manifesto flatpak inválido ($MANIFEST)"
  fi
else
  fail "manifesto flatpak ausente ($MANIFEST)"
fi

# --- (3) macOS: Info.plist do bundle -------------------------------------------
PLIST="packaging/macos/Info.plist"
if [[ -f "$PLIST" ]]; then
  if python3 - "$PLIST" <<'EOF'
import plistlib, sys
p = plistlib.load(open(sys.argv[1], "rb"))
assert p.get("CFBundleIdentifier") == "com.talune.client", "CFBundleIdentifier"
assert p.get("CFBundleExecutable") == "talune", "CFBundleExecutable"
assert "CFBundleVersion" in p, "CFBundleVersion"
EOF
  then
    pass "Info.plist válido ($PLIST)"
  else
    fail "Info.plist inválido ($PLIST)"
  fi
else
  fail "Info.plist ausente ($PLIST)"
fi

if [[ -f "packaging/macos/QUARANTINE.md" ]]; then
  pass "nota de quarentena macOS presente"
else
  fail "nota de quarentena macOS ausente (packaging/macos/QUARANTINE.md)"
fi

# --- (4) tarball linux ----------------------------------------------------------
if [[ -x "scripts/build-tarball.sh" ]]; then
  pass "script do tarball presente e executável"
  BIN="${BIN:-target/debug/talune}"
  if [[ -x "$BIN" ]]; then
    # Staging temporário: nunca tocar em dist/ (binário musl, zips, dmgs alheios ao teste).
    STAGE_ROOT="$(mktemp -d)"
    if BIN="$BIN" DIST_DIR="$STAGE_ROOT" scripts/build-tarball.sh >/dev/null 2>&1; then
      TARBALL="$(ls "$STAGE_ROOT"/talune-*-x86_64-linux.tar.gz 2>/dev/null || true)"
      if [[ -n "$TARBALL" ]]; then
        listing="$(tar -tzf "$TARBALL")"
        ok=1
        for entry in "talune" "com.talune.client.desktop" "com.talune.client.svg" "THIRD-PARTY.md" "CHANGELOG.md"; do
          echo "$listing" | grep -q "$entry" || { ok=0; echo "  ausente no tar: $entry"; }
        done
        if [[ "$ok" == "1" ]]; then
          pass "tarball com bin + .desktop + ícone + docs ($TARBALL)"
        else
          fail "tarball com conteúdo incompleto ($TARBALL)"
        fi
      else
        fail "build-tarball.sh não gerou talune-*-x86_64-linux.tar.gz em DIST_DIR"
      fi
    else
      fail "build-tarball.sh falhou com BIN=$BIN"
    fi
    rm -rf "$STAGE_ROOT"
  else
    fail "binário ausente para o tarball ($BIN; rode cargo build primeiro)"
  fi
else
  fail "scripts/build-tarball.sh ausente ou sem +x"
fi

# --- (5) Windows: zip portable ---------------------------------------------------
if [[ -f "packaging/windows/README.md" && -x "scripts/build-windows.sh" ]]; then
  pass "packaging Windows documentado + script presente"
else
  fail "packaging Windows incompleto (README.md e/ou scripts/build-windows.sh)"
fi

# --- (6) musl: notas + file no binário -------------------------------------------
if [[ -f "packaging/musl/README.md" ]]; then
  if grep -q "x86_64-unknown-linux-musl" packaging/musl/README.md; then
    pass "notas musl presentes com target"
  else
    fail "packaging/musl/README.md sem o target x86_64-unknown-linux-musl"
  fi
else
  fail "packaging/musl/README.md ausente"
fi

MUSL_BIN="${MUSL_BIN:-dist/talune-x86_64-musl}"
if [[ -f "$MUSL_BIN" ]]; then
  if file "$MUSL_BIN" | grep -q "statically linked"; then
    pass "binário musl estático ($MUSL_BIN)"
  else
    fail "binário musl não é estático ($MUSL_BIN: $(file "$MUSL_BIN"))"
  fi
else
  skip "binário musl ainda não construído ($MUSL_BIN; estático onde viável)"
fi

# --- (7) flake: outputs por sistema + apps ----------------------------------------
if grep -q "apps" flake.nix && grep -q "eachDefaultSystem\|eachSystem" flake.nix; then
  pass "flake.nix com packages por sistema + apps"
else
  fail "flake.nix sem outputs por sistema + apps"
fi

echo "---"
echo "matrix: $PASS passed, $FAIL failed, $SKIP skipped"
[[ "$FAIL" == "0" ]]
