# Modo navegador de desenvolvimento

Data: 2026-11-09.

## Contexto

`npm run dev` sobe apenas o Vite. Sem o shell Tauri não existe
`window.__TAURI_INTERNALS__`, então toda chamada `invoke` falha e a UI não passa
do carregamento. Abrir `http://localhost:1420` num navegador comum serve para
inspecionar layout, estados e eventos com o DevTools do Chrome, sem depender do
WebView do sistema.

## Decisão

- `src/main.ts` chama `ativarModoNavegador()` antes de `plataforma.carregar()` e
  de montar o App.
- `src/lib/ipc/navegador/ativar.ts` ativa só quando `import.meta.env.DEV` é true
  e `window.__TAURI_INTERNALS__` não existe. `@tauri-apps/api/mocks` e os dados
  entram por `import()` dentro dessa guarda: o build de produção remove o bloco
  e não gera chunk (`grep mockIPC dist/` vazio).
- `mockIPC` recebe `shouldMockEvents: true`, então `listen`/`emit` dos eventos
  `talune://queue-status`, `talune://queue-changed` e `talune://link` funcionam.
- `respostas.ts` mapeia 1:1 os comandos de `src/lib/ipc/commands.ts` e devolve
  os DTOs de `types.ts` em camelCase, a partir das fixtures de
  `talune-protocol/fixtures/responses/` e das formas `fake_*` de
  `src-tauri/src/engine.rs`. Comando desconhecido lança `{code, message,
  retryable}` (`comando_desconhecido`, `retryable: false`), o mesmo formato de
  erro do shell.
- `fila.ts` guarda o estado simulado da fila para `queue_*`, `player_*` e
  `mute_set` responderem de forma coerente; `dados.ts` concentra catálogo,
  biblioteca, recentes, estatísticas e capas.
- Auth devolve sessão logada para Home e Coleção aparecerem. Nenhum token, JWT,
  e-mail ou URL assinada nos dados; as capas usam o esquema `talune-cover://`,
  que o navegador não resolve e cai no placeholder existente.

## Fora de escopo

- Servir imagens de capa reais no navegador.
- Emitir eventos sozinho: o mock só viabiliza `listen`/`emit`; não há loop de
  status periódico.
- Simular paginação por cursor em `catalog_more`, TTL de cache e erros de rede.
- Reproduzir áudio, cofre ou regra de negócio; o mock só entrega dados prontos
  no formato do contrato (ADR 0005).

## Testes

- `ativar.test.ts`: guarda de DEV antes do import dinâmico; ativa sem internals;
  não ativa com shell presente nem sem `window`; comando desconhecido rejeita
  com `{code, message, retryable}`.
- `respostas.test.ts`: `library_recents` no formato `LibraryRecentDay` e
  consumível por `itemDoUltimoOuvido`; `catalog_home` com seções, itens e
  `images` que a Home usa; paginação de `library_query`; `queue_status` e
  `queue_track` coerentes.
- Gate: `npm run check`, `npm run test`, `npm run lint:css`, `npm run build` e
  ausência de `mockIPC` em `dist/`.
