# Spec — scaffold do shell do cliente 0.1

Data: 2026-11-04. Fase 3 do programa `TAURI-SVELTE`.

## 1. Objetivo

Criar o `talune-client` com shell Tauri 2, frontend Vite com Svelte 5 e sete
rotas vazias, com a fronteira de segredo verdadeira desde o primeiro commit.

## 2. Escopo

Dentro:

- repositório com `develop` como branch padrão e versão `0.1.0`;
- build SPA com Vite 8, Svelte 5 e TypeScript;
- roteamento por hash com `svelte-spa-router` 5.1.1;
- tabela de rotas e focus manager;
- consumo dos tokens do `talune-design` com lock;
- shell Tauri com CSP e capability por comando;
- testes de contrato de rota, lock de token e tripwire de segredo.

Fora:

- conexão com o core, ainda inexistente no cliente;
- qualquer dado de domínio, real ou simulado;
- telas com conteúdo, i18n, tema claro, atmosfera;
- áudio nativo de mobile;
- empacotamento e assinatura.

## 3. Rotas

| Rota | Componente | Papel |
| --- | --- | --- |
| `/` | `Home.svelte` | home |
| `/auth` | `Auth.svelte` | login |
| `/search` | `Search.svelte` | busca |
| `/library` | `Library.svelte` | biblioteca |
| `/detail/:id` | `Detail.svelte` | detalhe de entidade |
| `/queue` | `Queue.svelte` | fila e playback |
| `/settings` | `Settings.svelte` | configurações |

Rota vazia é placeholder honesto: título e aviso de que a tela não existe. Não
há mock de catálogo, sessão ou fila.

Toda rota é alcançável por `#/rota`. A rota de detalhe recebe `id` como
parâmetro de URL.

## 4. Focus manager

- Cada elemento focável carrega `data-focus-key` único na tela.
- `focusin` guarda a chave do último foco dentro de um `data-focus-key`.
- `onRouteLoaded` do roteador procura a chave lembrada e chama `focus` com
  `preventScroll`.
- Sem chave lembrada, o foco fica onde o navegador deixou. O roteador não reseta
  foco nem scroll por conta própria.

## 5. Tokens

O `talune-design` gera `generated/tokens.css` e `generated/fonts.css` de forma
determinística, sem timestamp. O cliente não gera token.

`scripts/sync-tokens.mjs` copia os dois arquivos para `src/styles/` e grava
`src/styles/tokens.lock` com o SHA-256 de cada um. A origem é
`TALUNE_DESIGN_DIR` ou o repositório irmão `../talune-design`.

`src/styles/tokens.test.ts` falha quando o hash local diverge do lock. Quando o
repositório de design está presente, também compara a cópia com a origem, o que
denuncia token alterado sem sincronização.

A cópia existe porque o cliente precisa compilar sozinho: o CI clona um
repositório por vez e não tem o irmão no disco. O lock é a prova de que a cópia
é byte a byte o artefato gerado.

## 6. Fronteira de segredo

- `src-tauri/commands.rs` é a lista fechada de comandos, aplicada por
  `src-tauri/build.rs` em `AppManifest::commands`.
- `src-tauri/capabilities/main.json` concede `allow-client-info` e nada mais.
- `client_info` devolve a versão do pacote e, desde 2026-11-06, também
  `plataforma` (`std::env::consts::OS`), sem segredo e sem rede. Ver
  `2026-11-06-janela-personalizada.md`.
- CSP: `default-src 'self'`, `script-src 'self'`, `connect-src ipc:
  http://ipc.localhost`, `object-src 'none'`, `frame-ancestors 'none'`,
  `form-action 'none'`.
- `src/lib/ipc/boundary.test.ts` varre `src/` atrás de `device_code`,
  `access_token`, `refresh_token`, `signed_url`, `client_secret` e `{@html}`.
- Nenhum comando recebe ou devolve segredo. Quando o fluxo real entrar, o
  `device_code` fica no Rust e o DTO devolve `user_code`, `verification_uri` e
  `expires_in`.

## 7. Gate

```text
npm ci
npm run check
npm run test
npm run build
cd src-tauri
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

`npm run build` é pré-requisito de `generate_context!`, que embute `dist/`.

## 8. Critério de aceite

- Os oito comandos passam na toolchain disponível.
- Nenhuma rota aponta para componente inexistente.
- O lock de token bate com a cópia e com a origem quando presente.
- A capability não concede comando que não existe e não existe comando fora
  dela.
- Nenhum segredo, real ou de exemplo, em código, doc ou teste.
