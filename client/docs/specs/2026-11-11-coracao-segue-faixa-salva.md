# Coração segue a faixa salva

Data: 2026-11-11. Decisão do dono: ao tocar música vinda da biblioteca, o ♥
(pill e barra) vem marcado, porque a faixa já está salva. Gap registrado em
`tasks/plano-itens-1-10.md` ("♥ inicial sem `saved`").

Contrato: wire 1.23 (`saved?` em `track.started` e no `status`, spec
`talune-protocol/docs/specs/2026-11-11-v1-23.md`). Core: despacho preenche do
espelho local (`talune-core/docs/specs/2026-11-11-faixa-salva-no-status.md`).

## 1. Comportamento

- O `Tocador` guarda `salvaFaixa: boolean | null` a partir do `QueueStatus`
  (`saved` do wire). Faixa nova: assume o valor do status (`null` quando o
  core não sabe). Mesma faixa: só atualiza quando o status traz booleano.
- O `BotaoSalvarFaixa` (usado na pill e na barra compacta) passa `salvaFaixa`
  como base para `salvos.estado`/`salvos.alternar`. A resposta do
  `library.save`/`library.remove` continua vencendo a base nas chamadas
  seguintes; o toggle segue 1:1 com o core, sem estado local além da resposta.
- Engine antiga (sem `saved` no wire): `saved` chega `None`, a base fica
  `null` e o botão mantém o comportamento atual (vazio até a resposta do
  toggle). Nenhum campo é inferido (R2) nem simulado (R8).

## 2. Fiação

- Shell (`src-tauri/src/engine.rs`): `QueueStatus.saved?` lido do
  `status`/`track.started`; `track.started` substitui (ausente vira
  desconhecido, sem herdar da faixa anterior), `playback.state` e `position`
  preservam; `merge_event` sem status lembrado só aceita `track.started`.
- Ponte macOS: `dispatcher.wire_event` em vez de `event.to_event` (o despacho
  enriquece com o SQLite). Ponte Windows (`engine/src/root.rs`): mesma troca
  no `spawn_bridge`.
- DTO TS (`QueueStatus.saved?`) e `Tocador.aplicar` acompanham; fake do shell
  segue sem `saved` (desconhecido).

## 3. Testes

- Shell: `status_reads_saved_and_defaults_to_unknown`,
  `track_started_replaces_saved_and_other_events_keep_it`.
- UI: `Tocador.test.ts` (faixa nova com `saved: true` preenche; faixa
  seguinte sem campo volta a `null`); `BotaoSalvarFaixa.test.ts` (base do core
  marca sem alternar; clique continua 1:1 com o core).
- Gate: `npm run check`, `npm run test`, `npm run lint:css`, `npm run build`,
  `cargo fmt --check`, `clippy -D warnings`, `cargo test` e
  `cargo build --release` no `src-tauri`. `engine/src/root.rs` (Windows) não
  compila neste Mac; validar no Windows com `cargo check`.

## 4. Limite conhecido

Salvar a faixa em outra tela (ex.: tabela de Músicas) enquanto ela toca não
atualiza o ♥ do player até o próximo `status`/`track.started`: não há evento
`library.savedChanged` no wire. Fora do escopo: exigiria método/evento novo.
