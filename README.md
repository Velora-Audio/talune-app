# Velora Audio

Cliente TIDAL third-party com UI Svelte 5 sobre Tauri 2, núcleo Rust portátil e
áudio nativo por plataforma. Este repo é o canal de distribuição: releases
`vX.Y.Z`, instaladores, Flatpak, Casks do Homebrew, `flake.nix` e updater. O
frontend canônico vive em `client/` (Svelte 5 + Tauri 2 + `engine/`); o
`talune-client` standalone foi arquivado.

> Repositório público: https://github.com/Velora-Audio/talune-app

## Layout

| Caminho | Papel |
| --- | --- |
| `client/` | frontend canônico: UI Svelte (`src/`), shell Tauri (`src-tauri/`) e composition root (`engine/`, binário `taluned-win`) |
| `client/scripts/` | `sync-tokens.mjs`, `build-sidecar`, builds Windows/MSIX |
| `packaging/flatpak` | Flatpak (`com.talune.client.*`) |
| `Casks/` | Cask do Homebrew (`talune.rb`) |
| `docs/` | ADRs e specs do app |
| `scripts/` | ferramentas (`check-layers.py`, ...) |
| `Cargo.toml` / `Cargo.lock` | workspace: `client/engine` + `client/src-tauri` |
| `flake.nix` | shell e pacotes Nix (`nix develop`, `nix build .#talune`) |

## Modelo

```
talune-core v1.4.5 ─────────────────┐
talune-protocol v1.27.0 (wire 1.27) ─┼─▶ engine/ (taluned-win) ◀──▶ client/ (Svelte 5 + Tauri 2)
talune-audio v1.2.0 ────────────────┘               ▲
talune-design generated/ ──sync-tokens.mjs──▶ client/src/styles
```

O app consome os repos privados só por `{ git, tag, version }`, sem `path`
entre repos (pins em `Cargo.toml`, `client/engine/Cargo.toml` e
`client/src-tauri/Cargo.toml`). O único `path` é o interno
`taluned-win = { path = "../engine" }` no `src-tauri`.

O composition root (`engine/`) injeta dispatch e áudio. O core não conhece UI,
janela, device ou ciclo de vida de app; o áudio não depende de UI; o cliente
não implementa regra de domínio. Tokens do design entram como cópia
vendorizada (`client/src/styles`), não como dependência.

## Começo

Leia [AGENTS.md](AGENTS.md) e [CONTRIBUTING.md](CONTRIBUTING.md).

As deps privadas (`talune-core`, `talune-protocol`, `talune-audio`) exigem
credencial git (`TALUNE_REPOS_TOKEN`, ver `.github/workflows/ci.yml`).

```bash
# frontend (em `client/`)
npm ci
npm run check
npm run test
npm run build
npm run lint:css
npm run sync:tokens  # exige o talune-design em ../design (ou TALUNE_DESIGN_DIR)

# rust (na raiz)
cargo fmt --all --check
cargo clippy -p taluned-win --all-targets -- -D warnings
cargo clippy -p talune-client --all-targets -- -D warnings
cargo test -p taluned-win
cargo test -p talune-client
```

Com nix (flakes): `nix develop` (shell com rust + node 22 + libs do Tauri),
`nix build .#talune` (app Linux) — detalhes em [docs/nix.md](docs/nix.md).

## Estado

- `client/engine` (`taluned-win`): composition root sobre `talune-core`
  `v1.4.5`, `talune-protocol` `v1.27.0` (wire 1.27) e `talune-audio` `v1.2.0`;
  Windows (WASAPI/DPAPI/pipe), macOS (CoreAudio) e Linux (ALSA/Secret
  Service/Unix socket).
- `client/src-tauri` (`talune-client` `1.1.1`): shell Tauri 2, UI Svelte 5 e
  updater (`latest.json` do release); Conta, Letras, Envios, Minha Atividade,
  renomear/apagar playlist.
- Distribuição: releases por tag `vX.Y.Z` (pipeline `release.yml`), Flatpak em
  `packaging/flatpak`, Cask em `Casks/talune.rb`.
- `talune-client` standalone: arquivado (somente leitura); não editar.

## Documentação

- [AGENTS.md](AGENTS.md): regras do monorepo e das camadas.
- [CONTRIBUTING.md](CONTRIBUTING.md): fluxo trunk-based e gate.
- [ADR 0005](docs/adr/0005-hard-layer-rule-client-vs-rust.md): regra dura de
  camada (R1–R8).
- [ADR 0006](docs/adr/0006-monorepo-um-repositorio-uma-tag.md): fusão,
  versão única e CI.
- [Spec da fusão](docs/specs/2026-11-26-fusao-monorepo.md).
- [project-map.json](project-map.json): mapa de funções e camadas.
- [client/docs/status.md](client/docs/status.md): estado real do cliente.
- [talune-core/docs/status.md](https://github.com/Velora-Audio/talune-core/blob/main/docs/status.md): estado real do core.
- [talune-design/docs](https://github.com/Velora-Audio/talune-design/blob/main/docs/README.md): tokens e kit.

## Licença

Licenciada sob a Functional Source License, Version 1.1, ALv2 Future License
(FSL-1.1-ALv2). Ver [LICENSE](LICENSE) e [NOTICE](NOTICE). Código
source-available: cada versão se converte em Apache License, Version 2.0 no
segundo aniversário da sua disponibilização. As fontes Geist carregam a SIL
OFL 1.1 em `design/assets/fonts/` (licença própria, ver NOTICE).

## Marca

O código é FSL-1.1-ALv2 (source-available, converte para Apache-2.0 após
2 anos); a marca, não. "Talune", "Velora Audio", logos e ícones (`marca/`,
`*.svg` de ícone, assets de marca em `design/`) não são licenciados para uso
como marca — a FSL reserva marcas ao titular. Não use o nome, os logos ou os
ícones para sugerir endosso ou origem oficial sem permissão escrita.

---

## Instalação (binários — conteúdo do talune-app)


Casa pública dos instaladores do Talune (cliente TIDAL para macOS e Windows). Hospeda o cask Homebrew e os binários de cada release — nenhum código do produto vive aqui.

## Instalar (macOS)

Fora do padrão `homebrew-*`, o tap usa URL explícita:

```sh
brew tap velora-audio/talune-app https://github.com/Velora-Audio/talune-app
brew install --cask talune
```

Sem token e sem login: repo e release são públicos.

Requisitos: Apple Silicon, macOS Sonoma ou mais novo.

## Gatekeeper

O build é ad-hoc, sem assinatura Apple. O cask remove a quarentena na instalação (`xattr -dr com.apple.quarantine` no `postflight`). Se o macOS ainda barrar no primeiro start, abra com botão direito > Abrir, ou libere em Ajustes > Privacidade e Segurança.

## Atualizar e desinstalar

```sh
brew upgrade --cask talune
brew uninstall --cask talune        # mantém os dados
brew uninstall --cask --zap talune  # apaga os dados do app (não os itens do Keychain)
```

## Versões

| Versão | Assets | Requisito |
| --- | --- | --- |
| 1.2.0 | `Talune_1.2.0_universal.dmg` | macOS arm64, Sonoma+ |
| 1.2.0 | `Talune_1.2.0_x64-setup.exe`, `Talune_1.2.0_x64_en-US.msi` | Windows 10/11 x64 |
| 1.1.0 | `Talune_1.1.0_universal.dmg` | macOS arm64, Sonoma+ |
| 1.1.0 | `Talune_1.1.0_x64-setup.exe`, `Talune_1.1.0_x64_en-US.msi` | Windows 10/11 x64 |
| 1.0.0 | `Talune_1.0.0_aarch64.dmg` | macOS arm64, Sonoma+ |
| 1.0.0 | `Talune_1.0.0_x64-setup.exe`, `Talune_1.0.0_x64_en-US.msi` | Windows 10/11 x64 |

## SHA-256 (instaladores 1.2.0)

| Asset | SHA-256 |
| --- | --- |
| `Talune_1.2.0_universal.dmg` | `add27e28ad79d2637121a8b5f74054b0a06fe38afb9c04997fe2c7c69e0bb5e1` |
| `Talune_1.2.0_x64-setup.exe` | `592720d2bc439e2cc557d891647b50a267bcb7ead0881ad849fedf48a97bb8ad` |
| `Talune_1.2.0_x64_en-US.msi` | `ff5ce0f1c8ba68f4dcd44d9cef45884fb85853b9f4cc4290cc9439fc4c37c1bb` |

## SHA-256 (instaladores 1.1.0 corrigidos)

| Asset | SHA-256 |
| --- | --- |
| `Talune_1.1.0_x64-setup.exe` | `4bab301cfe1a9bae0543eb08899d823709b59af1d655b0f343ea283a6441f049` |
| `Talune_1.1.0_x64_en-US.msi` | `1fdf5186e6857b1fafd576e1bcfe5d8ecc2fa4f02b83fd583f73666dae107706` |

## Publicar versão nova (dono)

1. Gerar os instaladores (`scripts/build-mac.sh` no `talune-client`; `build-windows.ps1`/`build-msix.ps1` no Windows) e anotar os SHA-256.
2. Atualizar `version`, `sha256` e `url` em `Casks/talune.rb` (nomes de asset exatamente os gerados; o DMG 1.1.0 é universal: `Talune_#{version}_universal.dmg`).
3. `git tag vX.Y.Z main && git push origin vX.Y.Z` no `talune-client` (só o dono cria tag).
4. Anexar os instaladores ao release deste repo:

```sh
gh release create vX.Y.Z Talune_X.Y.Z_aarch64.dmg Talune_X.Y.Z_x64.msi \
  --repo Velora-Audio/talune-app \
  --title "Talune X.Y.Z" \
  --notes "..."
```

5. Validar numa máquina limpa: tap pela URL acima e `brew install --cask talune`.
