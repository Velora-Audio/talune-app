# Spec — shell Tauri com pipe real 0.1

Data: 2026-11-05. Onda 3 do programa `PLANO-CLIENT-0.1`. Branch
`feat/TAURI-SVELTE-shell-real`, sem push, sem merge, sem tag.

## 1. Objetivo

Trocar os oito comandos Tauri do fake em memória para o named pipe real do
`taluned-win`. O fake continua atrás de `TALUNE_FAKE=1` para desenvolvimento
sem sidecar. Sessão 0 sem áudio: valida resolve sem erro; posição pode ficar
em 0 e prova audível é do dono.

## 2. Escopo

Dentro:

- `src-tauri/src/engine.rs`: conexão por comando ao pipe, hello, request com
  id 1, timeout, erro tipado e mapeamento de DTO.
- `src-tauri/src/commands/mod.rs`: os oito comandos chamando o pipe; fake só
  com `TALUNE_FAKE=1`.
- `src/lib/ipc/commands.ts` e `types.ts`: wrappers tipados dos oito comandos
  e `onQueueStatus` para `talune://queue-status`.
- dependências por caminho no `src-tauri/Cargo.toml`.

Fora:

- telas com conteúdo (fase 4);
- empacotamento via `externalBin` e `tauri build`;
- áudio nativo de mobile;
- qualquer mudança em `talune-core`, `talune-audio` ou `talune-protocol`.

## 3. Mapeamento comando → método

| Comando | Método do pipe | Params |
| --- | --- | --- |
| `client_info` | nenhum, local | versão do pacote e `plataforma` (`std::env::consts::OS`, desde 2026-11-06) |
| `auth_status` | `auth.status` | `{}` → `logged_in` vira `signedIn`, sem nome |
| `catalog_search` | `search` | `{query, limit: 20}` → faixas viram `TrackSummary`, `durationMs` 0 |
| `library_list` | `library.query` | `{kind: "tracks", limit: 50, offset: 0}` |
| `queue_status` | `status` | `{}` direto |
| `queue_play` | `play` com `trackId`, senão `resume` | `{tracks: [id], quality: "LOSSLESS"}` |
| `queue_pause` | `pause` | `{}` |
| `queue_next` | `next` | `{}` |

`queue_play`, `queue_pause` e `queue_next` pedem `status` depois de mutar e
emitem `talune://queue-status` com o retorno do pipe, nunca com o fake.
`queue_status` só retorna, sem emitir.

Busca com query vazia é rejeitada pelo dispatch (`invalid_request`) e o erro
sobe para a UI. O fake filtrava a lista local; a diferença é intencional e a
tela de busca deve guardar query vazia.

## 4. Erro tipado e timeout

`EngineError` tem `code`, `message` e `retryable` em camelCase. Códigos
próprios: `engine_unavailable` (pipe fechado ou sidecar ausente, com
tentativa de spawn e uma repetição), `engine_timeout` (hello 5 s, request
10 s), `engine_protocol` (hello ou resposta fora do formato). Erro do wire
preserva `code`, `message` e `retryable` do protocolo.

Nenhum segredo cruza para o WebView: DTOs não têm token, `device_code` ou
URL assinada. A CSP continua sem wildcard.

## 5. Decisão de dependência por caminho

`src-tauri` depende por caminho de `talune-protocol` (métodos, versão do
protocolo e `playback_states`) e de `talune-engine-pipe` (só Windows:
`PipeConnector` com nome de pipe por SID, retry de pipe ocupado e tentativa
de spawn do `taluned-win.exe` irmão). É a mesma dívida do `engine/`: o
cliente compila sozinho no CI sem os irmãos no disco, e a cópia quebra se a
wire mudar sem bump. Fora do Windows o pipe retorna `engine_unavailable`.

## 6. Gate

```text
npm ci                                     ok
npm run check                              ok, 0 errors and 0 warnings
npm run test                               ok, 3 files, 14 tests
npm run build                              ok, 135 modules, dist/ em 270 ms
cargo fmt --all --check                    ok
cargo clippy --all-targets -- -D warnings  ok
cargo test                                 ok, 9 passed, 1 ignored (live)
cargo test --lib -- --ignored live_engine  ok, 1 passed, play 14234195 sem erro
cargo check                                ok
```

O teste live é `#[ignore]` e roda com `cargo test --lib -- --ignored
live_engine`, só com o sidecar servindo. Ele silencia o volume, toca a
faixa, lê `status`, para e restaura o volume.

## 7. Critério de aceite

- Os oito comandos passam no gate da toolchain disponível.
- Com sidecar no ar e `TALUNE_FAKE` ausente, `status` volta sem erro.
- Com `TALUNE_FAKE=1` e sem sidecar, os comandos voltam ao fake.
- `boundary.test.ts` verde e CSP sem wildcard.
