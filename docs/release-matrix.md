# Matriz de distribuição (P30)

Artefatos locais, sem rede de release (sem upload). Validação:
`scripts/check-matrix.sh` + `nix flake check`.

| Alvo | Artefato | Como gerar |
|---|---|---|
| Linux tarball | `dist/talune-<ver>-x86_64-linux.tar.gz` (bin + `.desktop` + ícone + docs) | `BIN=target/release/talune scripts/build-tarball.sh` |
| Homebrew | `packaging/homebrew/talune.rb` (tap interno) + `Casks/talune.rb` | release publica o tarball + sha256 na fórmula |
| Flatpak | `packaging/flatpak/com.talune.client.json` (runtime Freedesktop 23.08) | `flatpak-builder` no CI (build com rede: o cargo baixa as deps no build; CI valida) |
| Windows portable | `dist/talune-<ver>-x86_64-windows-portable.zip` | `scripts/build-windows.sh` (detalhes em `packaging/windows/README.md`; NSIS documentado como passo futuro) |
| macOS | `Talune.app` + `.dmg` ad-hoc | `scripts/build-macos-app.sh` no mac (quarentena em `packaging/macos/QUARANTINE.md`) |
| musl estático | `dist/talune-x86_64-musl` (onde viável) | `cargo check --target x86_64-unknown-linux-musl`; limites em `packaging/musl/README.md` |
| Nix | `packages` por sistema + `apps.default` (`nix run`) | `nix flake check` / `nix build` |

`flake.nix` usa `eachDefaultSystem` (`x86_64-linux`, `aarch64-linux`,
`x86_64-darwin`, `aarch64-darwin`) com `packages.default` + `apps.default`.
