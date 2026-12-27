# Matriz de distribuição (P30)

O tarball Linux é publicado na GitHub Release pela pipeline
(`.github/workflows/release.yml`, em tag `v*`); os demais artefatos são
locais. Validação: `scripts/check-matrix.sh` + `nix flake check`.

| Alvo | Artefato | Como gerar |
|---|---|---|
| Linux tarball | `dist/talune-<ver>-x86_64-linux.tar.gz` (bin + `.desktop` + ícone + docs) | CI em tag `v*` (publica na Release) ou local: `BIN=target/release/talune scripts/build-tarball.sh` |
| Homebrew | `packaging/homebrew/talune.rb` (tap interno) + `Casks/talune.rb` | release publica o tarball + sha256 na fórmula |
| Flatpak | `packaging/flatpak/com.talune.client.json` (runtime Freedesktop 23.08) | `flatpak-builder` no CI (build com rede: o cargo baixa as deps no build; CI valida) |
| Windows portable | `dist/talune-<ver>-x86_64-windows-portable.zip` (exe MSVC + docs, sem instalador) | CI em tag `v*` (zip na Release) ou local: `scripts/build-windows.sh` cross gnu (detalhes em `packaging/windows/README.md`; NSIS documentado como passo futuro) |
| macOS | `Talune.app` + `.dmg` ad-hoc + tarball da fórmula | CI em tag `v*` (`.dmg` + tarball na Release) ou local: `scripts/build-macos-app.sh` no mac (quarentena em `packaging/macos/QUARANTINE.md`) |
| musl estático | `dist/talune-x86_64-musl` (onde viável) | `cargo check --target x86_64-unknown-linux-musl`; limites em `packaging/musl/README.md` |
| Nix | `packages`/`apps` no `x86_64-linux` via `fetchurl` do tarball (sem compilar) + `devShells` nos 4 sistemas | `nix flake check` / `nix build` |

`flake.nix` usa `eachSystem` (`x86_64-linux`, `aarch64-linux`,
`aarch64-darwin`) com `devShells.default` em todos e `packages`/`apps` só no
`x86_64-linux` (único com tarball publicado). Sem `x86_64-darwin`: o nixpkgs
26.11 removeu o suporte.

## Como lançar uma versão

1. Suba a versão (`version` no `Cargo.toml` do workspace) e o `CHANGELOG.md`;
   envie pelo fluxo `develop>staging>main`.
2. Crie e envie a tag: `git tag v<ver> main && git push talune-app v<ver>`
   (a CI compila, empacota e publica o tarball na Release).
3. Automático: o job `nix-bump` da CI (só em tag) baixa o tarball da
   Release, atualiza `version` + `hash` do `fetchurl` no `flake.nix`, faz
   commit em `develop` e avança `staging`/`main` por fast-forward (se um
   deles tiver divergido, a CI avisa e só `develop` recebe o bump).
