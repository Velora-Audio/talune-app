# Referências (uso permitido pelo autor)

## Crates do projeto (gits individuais, tratar como crates deste workspace)

| Repo | Papel |
|---|---|
| `Velora Audio/talune-core` | API TIDAL, engine dispatch/pipe, library, playback, player |
| `Velora Audio/talune-audio` | Saída de áudio por plataforma (Linux ALSA, Windows, Apple) |
| `Velora Audio/talune-protocol` | Protocolo `talune-protocol` |
| `Velora Audio/talune-design` | Tokens e design system (fonte do CSS) |
| `Velora Audio/talune-app` | Cliente Svelte atual: referência visual 1:1 (CSS + `.svelte`) |

## Labs locais

- `TidalGPUI/labs/{GPUI-KIT,TidalFast,tidal-rs}` e `TidalGPUI/source/docs/` — molde GPUI provado (F0–F8).
- `TidalGPUI/sdd-arquivo/sdd/` — arquivo SDD.
- `Velora Audio/labs/{gpui,sonora}` — GPUI 0.3.0 (docs em `gpui/docs/src`, exemplos em `gpui/crates/gpui/examples`) e player GPUI multi-fonte.

## Clonados em `Velora Audio/labs/refs-tidal/` (2026-12-11, `--depth 1`)

sone, TidalSwift, tdl, tidal-app, riptide, slidal, tidal-wave, tidalrs,
mare-player, sonora-tui, wavelength, tuidal, tidalfast (duplicata de
referência), nowplaying-for-tidal, OxiTide, tidal-webos-native (TV!),
tidash, tide-tidal-rust, oxytide, hifi-api.

Uso: leitura de referência (API TIDAL, áudio bit-perfect, lyrics, gapless,
TV/webOS). Licença de cada um manda no reuso de código — padrão é reescrever;
cópia substancial exige crédito em `THIRD-PARTY.md`.
