# Matriz tidal → Talune e decisão DTO (Task 1 do plano de incorporação)

Data: 2026-12-06. Fontes: TIDALGPUI `da10202`, talune-core `0f6139c` (v1.2.0),
talune-protocol `335ce18` (v1.25.1), talune-audio `04fa5e4` (v1.2.0),
talune-app `6dd9352`.

## Estado das branches (remoto, verificado via API)

Nos 11 repos, `main` = `develop` = `staging`:
app `6dd9352`, core `0f6139c`, audio `04fa5e4`, client `7c2a2aa`,
design `ae08ec5`, protocol `335ce18`, TIDALGPUI `da10202`,
velora-audio `b50b715`, apple `3ab1f72`, windows `f3f8f3d`, android `4115694`.
(Clones locais desatualizados podem mostrar divergência; vale o remoto.)

## Decisão DTO

Inspecionado `TIDALGPUI/crates/model` (1.422 linhas): são **view-models de UI**
(`Track`, `Album`, `Playlist`, `Shelf`, `ActivityMonth`, `User`…), já
normalizados para apresentação, sem parsing de JSON do TIDAL (isso vive em
`crates/tidal/src/dto/`).

Decisão:

1. **DTOs do TIDAL (JSON HTTP) vivem no `talune-api`** (talune-core), como
   tipos internos de parsing por módulo — o `talune-api` já faz isso de forma
   ad hoc com `serde_json::Value` (`catalog.rs`, `search.rs`); cada porte
   tipifica o seu módulo.
2. **Payloads de fio vivem no `talune-protocol`**, no estilo dos payloads
   existentes (`CatalogItem`/`CatalogPage`), simples e serde — nunca os
   view-models do `tidalgpui-model`, que carregam campos de apresentação.
3. `tidalgpui-model` serve só de **checklist de completude de campos** ao
   portar cada módulo.

## Matriz método a método (tidal → destino)

| Módulo tidal | Destino | Estado |
|---|---|---|
| auth (device/pkce/grant/refresh) | talune-api/auth | Incorporado (core v1.2.0) |
| tokens | talune-api StoredTokens | Incorporado por redesign |
| playback (info/manifest) | talune-api v1 + playback/player | Núcleo incorporado; vídeo parcial |
| catalog | talune-api/catalog+v1 | Parcial (faltam shelves/bio tipados) |
| search | talune-api/search+v1/v2 | Parcial (topHits/uploads v2) |
| pages (shelves genéricas) | talune-api/catalog | Parcial (sem `page_shelves`) |
| lyrics | talune-api/lyrics (novo) | Parcial (`Value` cru; falta `parse_lrc` + LRCLIB) |
| collection (favoritos) | talune-api/v1 + protocol `favorites.*` | Parcial (sem fio favorites/folders) |
| collection (folders/block) | talune-api/collection (novo) | Ausente |
| playlist_edit | talune-api/playlist (novo) + protocol `playlist.*` | Ausente |
| save_later | dispatch (fio já existe no protocol) | Stub `unsupported_reason` no dispatch |
| feed | talune-api/catalog feed | Parcial (sem mark_seen/unseen) |
| activity | talune-api/activity (novo) | Ausente |
| account | talune-api/account (novo) | Ausente (só sessão OAuth) |
| upload | talune-api/upload (novo) + protocol `uploads.*` | Ausente (rejeitado hoje) |
| download | talune-playback + talune-library | Ausente (só cache de streaming) |
| events (play-report) | talune-api/events (novo) | Ausente (Last.fm é domínio distinto) |
| dto | talune-api (interno, por módulo) | Parcial via `Value` |
| engine (fila/DSP/buffer) | talune-playback + talune-player | Parcial (fila rica, crossfade, EQ, adaptive faltam) |
| audio-out | talune-audio | Incorporado/superado (exclusive 3 plataformas) |
| library (SQLite) | talune-library | Parcial (stats/jobs de download/upload faltam) |
| desktop-platform | talune-app (Tauri) | Não é core; referência apenas |
| app GPUI (shell/pages) | Svelte no talune-app | Não portar código; refazer UI |

## Ordem (do plano)

Task 2 protocol v1.26 → Task 3 playlist/folders/save-later (core v1.3.0) →
Task 4 account/activity/lyrics/pages (v1.3.1) → Task 5 upload/download/
eventos/engine (v1.4.0) → Task 6 pins no app → Task 7 UI sem crate →
Task 8 UI com crate + smoke → Task 9 limpeza (TIDALGPUI fora: projeto
independente, skin TIDAL).
