# Referências (uso permitido pelo autor)

## Crates do projeto (gits individuais, tratar como crates deste workspace)

| Repo | Papel |
|---|---|
| `Velora Audio/source/talune-core` | API TIDAL, engine dispatch/pipe, library, playback, player |
| `Velora Audio/source/talune-audio` | Saída de áudio por plataforma (Linux ALSA, Windows, Apple) |
| `Velora Audio/source/talune-protocol` | Protocolo `talune-protocol` |
| `Velora Audio/source/talune-design` | Tokens e design system (fonte do CSS) |
| `Velora Audio/source/talune-app` | Cliente Svelte atual: referência visual 1:1 (CSS + `.svelte`) |

Arquitetura alvo (ruling 2026-12-11): **tudo é crate separado, reutilizável
por qualquer projeto terceiro.** O Talune-GPUI é só a casca GPUI que consome
esses crates (path dep por repo, cada um no seu git); nada de copiar código
deles para dentro deste repo. As cópias internas atuais
(`crates/{model,tidal,engine,audio-out,library,platform}`, portadas do
TidalGPUI) são transitórias até a troca pelas fontes canônicas:

- `talune-core/crates/{talune-api,talune-player,talune-playback,talune-library,talune-engine-dispatch,talune-engine-pipe}` — API, player, playback, biblioteca.
- `talune-protocol` — payloads de fio versionados.
- `talune-audio/{interface,linux,session,...}` — saída de áudio por plataforma.
- `talune-design` — tokens (fonte do CSS).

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
