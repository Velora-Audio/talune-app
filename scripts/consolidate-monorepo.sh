#!/usr/bin/env bash
# Fusão dos cinco repos de produto no monorepo velora-audio (ADR 0006).
# Uso: bash scripts/consolidate-monorepo.sh [--dry-run]
# Ferramenta de migração pré-fusão: espera os cinco repos irmãos em $ROOT e a
# meta em $ROOT/labs/velora-audio. A fusão parte de develop (origem padrão dos
# cinco repos), preserva o histórico e as tags, e nunca faz push. O resultado
# fica em labs/monorepo-candidate.

set -euo pipefail

DRY_RUN=0
if [ "${1:-}" = "--dry-run" ]; then
  DRY_RUN=1
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
META="$ROOT/labs/velora-audio"
WORK="$ROOT/labs/monorepo-candidate"
REPOS="protocol core audio client design"
BASE_BRANCH="develop"

fail() {
  echo "ERRO: $*" >&2
  exit 1
}

echo "== raiz: $ROOT"
[ -d "$META/.git" ] || fail "meta-raiz não encontrada em $META"
command -v git-filter-repo >/dev/null || fail "git-filter-repo não está no PATH"

declare -A SOURCE_COUNTS
declare -A IMPORTED_COUNTS

for repo in $REPOS; do
  src="$ROOT/talune-$repo"
  [ -d "$src/.git" ] || fail "repo $src não encontrado"
  [ -z "$(git -C "$src" status --porcelain)" ] || fail "árvore suja em $src; commit, stash ou remova antes"
  git -C "$src" fetch origin --tags --quiet 2>/dev/null || echo "aviso: fetch falhou em $repo (offline?); usando refs locais"
  git -C "$src" show-ref --verify --quiet "refs/heads/$BASE_BRANCH" || fail "branch $BASE_BRANCH ausente em $src"
  if git -C "$src" show-ref --verify --quiet "refs/remotes/origin/$BASE_BRANCH"; then
    git -C "$src" merge-base --is-ancestor "origin/$BASE_BRANCH" "$BASE_BRANCH" \
      || fail "$BASE_BRANCH local está atrás ou divergiu de origin/$BASE_BRANCH em $src; alinhe antes"
  fi
  SOURCE_COUNTS[$repo]=$(git -C "$src" rev-list --count "$BASE_BRANCH")
  echo "  ok: talune-$repo em $BASE_BRANCH ($(git -C "$src" rev-parse --short "$BASE_BRANCH"), ${SOURCE_COUNTS[$repo]} commits)"
done

rm -rf "$WORK"
mkdir -p "$WORK/src"
git clone --quiet "$META" "$WORK/talune"
git -C "$WORK/talune" checkout -b feat/monorepo

# A fase 0 ainda vive na árvore de trabalho da meta enquanto o ADR está
# proposto. Copia os artefatos para o candidato sem tocar na main da meta.
echo "== registrando ADR/spec/script da fase 0"
for f in \
  docs/adr/0006-monorepo-um-repositorio-uma-tag.md \
  docs/specs/2026-11-26-fusao-monorepo.md \
  scripts/consolidate-monorepo.sh \
  CHANGELOG.md; do
  if [ -f "$META/$f" ]; then
    mkdir -p "$WORK/talune/$(dirname "$f")"
    cp "$META/$f" "$WORK/talune/$f"
  fi
done
git -C "$WORK/talune" add -A
if ! git -C "$WORK/talune" diff --cached --quiet; then
  git -C "$WORK/talune" commit --quiet -m "docs(monorepo): registra ADR 0006 e spec da fusão"
fi

for repo in $REPOS; do
  echo "== importando talune-$repo ($BASE_BRANCH) como $repo/"
  git clone --quiet --no-local "$ROOT/talune-$repo" "$WORK/src/$repo"
  [ "$(git -C "$WORK/src/$repo" symbolic-ref --short HEAD)" = "$BASE_BRANCH" ] \
    || fail "clone de $repo não está em $BASE_BRANCH"
  git -C "$WORK/src/$repo" filter-repo --quiet --to-subdirectory-filter "$repo" --tag-rename "":"$repo-"
  git -C "$WORK/talune" remote add "$repo" "$WORK/src/$repo"
  git -C "$WORK/talune" fetch --quiet "$repo" "+refs/heads/$BASE_BRANCH:refs/remotes/$repo/$BASE_BRANCH" --tags
  IMPORTED_COUNTS[$repo]=$(git -C "$WORK/talune" rev-list --count "refs/remotes/$repo/$BASE_BRANCH")
  [ "${IMPORTED_COUNTS[$repo]}" = "${SOURCE_COUNTS[$repo]}" ] \
    || fail "commits perdidos em $repo: ${SOURCE_COUNTS[$repo]} -> ${IMPORTED_COUNTS[$repo]}"
  git -C "$WORK/talune" merge --quiet --allow-unrelated-histories --no-edit \
    -m "chore(monorepo): importa talune-$repo como $repo/" "refs/remotes/$repo/$BASE_BRANCH"
  git -C "$WORK/talune" remote remove "$repo"
done

for repo in $REPOS; do
  src_tags=$(git -C "$ROOT/talune-$repo" tag | wc -l | tr -d ' ')
  imported_tags=$(git -C "$WORK/talune" tag -l "$repo-*" | wc -l | tr -d ' ')
  [ "$src_tags" = "$imported_tags" ] \
    || fail "tags perdidas em $repo: $src_tags -> $imported_tags"
done

echo "== remapeando paths entre subdiretórios"
sed -i 's|path = "../talune-protocol"|path = "../protocol"|' "$WORK/talune/core/Cargo.toml"
sed -i 's|../../talune-protocol|../../protocol|g; s|../../talune-core/crates/|../../core/crates/|g' "$WORK/talune/client/src-tauri/Cargo.toml" "$WORK/talune/client/engine/Cargo.toml"
sed -i 's|../../talune-audio/|../../audio/|g' "$WORK/talune/client/engine/Cargo.toml"
sed -i 's|\.\./talune-design|../design|g' "$WORK/talune/client/scripts/sync-tokens.mjs"
sed -i 's|\.\./\.\./\.\./talune-protocol/|../../../protocol/|g' "$WORK/talune/client/src-tauri/src/engine.rs"
sed -i 's|\.\./\.\./\.\./\.\./talune-protocol/|../../../../protocol/|g' "$WORK/talune/core/crates/talune-player/tests/player.rs" "$WORK/talune/core/crates/talune-player/tests/payload.rs"

echo "== formatando o código remapeado"
if command -v cargo >/dev/null 2>&1; then
  for manifest in core/Cargo.toml client/src-tauri/Cargo.toml client/engine/Cargo.toml; do
    cargo fmt --manifest-path "$WORK/talune/$manifest" --all \
      || echo "aviso: cargo fmt falhou em $manifest"
  done
else
  echo "aviso: cargo ausente; cargo fmt não foi executado"
fi

echo "== reescrevendo project-map.json"
if command -v python3 >/dev/null 2>&1; then
  python3 - "$WORK/talune/project-map.json" <<'PY'
import datetime
import json
import sys

path = sys.argv[1]
with open(path, encoding="utf-8") as fh:
    data = json.load(fh)

repo = {
    "talune-protocol": "protocol",
    "talune-core": "core",
    "talune-audio": "audio",
    "talune-client": "client",
    "talune-design": "design",
}
path_keys = {"path", "owner", "composition_root", "audio", "dispatch", "not_in"}


def rewrite_path(value):
    for old, new in repo.items():
        value = value.replace(old + "/", new + "/")
    return value


def transform(value):
    if isinstance(value, dict):
        for key, item in value.items():
            if key in path_keys:
                if isinstance(item, str):
                    value[key] = repo.get(item, rewrite_path(item))
                elif isinstance(item, list):
                    value[key] = [
                        repo.get(entry, rewrite_path(entry))
                        if isinstance(entry, str)
                        else entry
                        for entry in item
                    ]
                else:
                    transform(item)
            elif key in ("name", "cargo"):
                continue
            elif isinstance(item, str):
                value[key] = rewrite_path(item)
            else:
                transform(item)
    elif isinstance(value, list):
        for index, item in enumerate(value):
            if isinstance(item, str):
                value[index] = rewrite_path(item)
            else:
                transform(item)


transform(data)
data["generated_at"] = datetime.datetime.now(
    datetime.timezone.utc
).replace(microsecond=0).isoformat()
with open(path, "w", encoding="utf-8") as fh:
    json.dump(data, fh, ensure_ascii=False, indent=2)
    fh.write("\n")
PY
else
  echo "aviso: python3 ausente; project-map.json não foi reescrito"
fi

git -C "$WORK/talune" add -A
git -C "$WORK/talune" commit --quiet -m "chore(monorepo): remapeia paths entre subdiretórios"

# Guarda-corpo: paths para irmãos antigos não podem sobrar no código.
if old_paths=$(git -C "$WORK/talune" grep -n -E '\.\./(\.\./)*talune-(protocol|core|audio|design)/' -- '*.rs' '*.toml' '*.mjs' '*.sh' ':(exclude)scripts/consolidate-monorepo.sh'); then
  printf '%s\n' "$old_paths" >&2
  fail "ainda há paths para repos irmãos no código"
fi

echo ""
echo "== fusão concluída em $WORK/talune (branch feat/monorepo)"
echo "commits por repo (develop):"
for repo in $REPOS; do
  echo "  $repo: ${IMPORTED_COUNTS[$repo]} commits"
done
echo "tags prefixadas:"
git -C "$WORK/talune" tag | sort | head -30
echo ""
if [ "$DRY_RUN" = "1" ]; then
  echo "dry-run: nada foi enviado a remoto. Candidato local em $WORK/talune."
  echo "Valide com:"
  echo "  cargo test --manifest-path $WORK/talune/core/Cargo.toml"
  echo "  cargo test --manifest-path $WORK/talune/protocol/Cargo.toml"
  echo "  cargo check --manifest-path $WORK/talune/client/src-tauri/Cargo.toml  # Linux, com libs Tauri"
  echo "  cargo check --manifest-path $WORK/talune/audio/Cargo.toml -p talune-audio-interface"
  echo "  # engine root: Windows/macOS até a fase 7; no Linux o compile_error é esperado"
else
  echo "candidato local; nenhum push foi feito. O origin do candidato aponta"
  echo "para a meta local. Para publicar, o dono aponta o remote para o GitHub:"
  echo "  git -C $WORK/talune remote set-url origin git@github.com:Velora-Audio/velora-audio.git"
  echo "  git -C $WORK/talune push origin feat/monorepo"
fi
