# AGENTS.md — Talune Client

Instruções para agentes de IA e humanos nesta área. Leia
[docs/route.md](docs/route.md) antes de qualquer tarefa.

## 1. Papel desta área

Esta área contém o cliente do Talune: shell Tauri 2, UI Svelte 5, o
composition root do engine e, no futuro, o áudio nativo de mobile (Media3 no
Android e `AVAudioSession` no iOS).

Regra de corte: se a mudança não é UI, shell, empacotamento, composition root ou
áudio nativo de mobile, ela pertence a outra área.

O composition root injeta o dispatch do engine e o áudio. Ele não mapeia método
do wire, não valida parâmetro de domínio e não implementa catálogo, auth, fila,
decode ou regra de negócio.

Não entram aqui:

- catálogo, auth, biblioteca, fila e decode, que vivem em `core`;
- normalização de `trackResult` e `lyricsResult`, que vive em `core`;
- cliente do named pipe, framing, handshake de sessão e supervisão do sidecar,
  que vivem em `core/crates/talune-engine-pipe`;
- sidecar WASAPI, servidor do pipe, DPAPI, armazenamento de segredo e CoreAudio,
  que vivem em `audio`;
- contrato e tipos do protocolo, que vivem em `protocol`;
- token, tipografia e assets canônicos, que vivem em `design`.

Repos irmãos:

| Repo | Conteúdo |
| --- | --- |
| `protocol` | contrato versionado, schema e fixtures |
| `core` | núcleo portátil, incluindo o transporte do engine |
| `audio` | áudio nativo de sistema operacional |
| `design` | tokens, tipografia e assets |

## 2. Stack

- Svelte 5 com runes, Vite como SPA e Tauri 2 como shell.
- Sem SvelteKit, sem SSR, sem Node no runtime e sem Chromium embutido. O WebView
  é sempre o do sistema: WebView2, WKWebView ou System WebView.
- Roteamento por hash com `svelte-spa-router`. A decisão está em
  [docs/adr/0001-shell-and-router.md](docs/adr/0001-shell-and-router.md).
- CSS puro com os tokens do `design`. Sem Tailwind e sem CSS-in-JS.
- TypeScript estrito no frontend; Rust no shell.

## 3. Mapa da área

| Caminho | Conteúdo |
| --- | --- |
| `src/routes/` | sete telas, hoje placeholders de rota |
| `src/lib/router/` | tabela de rotas e focus manager |
| `src/lib/ipc/` | DTOs e chamadas tipadas para o shell Rust |
| `src/styles/` | tokens sincronizados, tema derivado, reset e utilitários |
| `src-tauri/src/commands/` | comandos Tauri agrupados por intenção |
| `src-tauri/capabilities/` | permissões por janela e por comando |
| `scripts/` | sincronização de tokens |
| `docs/specs/` | specs vivas |
| `docs/adr/` | decisões estruturais |

## 4. Comandos

```bash
npm ci
npm run check
npm run test
npm run build
npm run lint:css

cargo fmt --all --check
cargo clippy -p talune-client --all-targets -- -D warnings
cargo test -p talune-client
cargo build --release -p talune-client --features custom-protocol
```

`npm run build` precede os comandos Cargo: `tauri::generate_context!` embute
`dist/` no binário e falha quando o diretório não existe. A ordem do gate é a
acima, não a ordem alfabética.

`cargo build --release` não é redundante: `clippy --all-targets` e `cargo test`
arrastam dev-dependencies, e a unificação de features pode esconder feature
faltando no build real.

Windows usa MSVC; Linux exige as libs Tauri e o root Linux é a fase 7. macOS usa
MacEngine e CoreAudio.

## 5. Invariantes

1. Token, JWT, `device_code`, URL assinada, `client_secret` e callback com
   código nunca cruzam para o WebView, para disco ou para log.
2. Comando Tauri é uma intenção do usuário, nunca o espelho de um campo.
3. Comando novo exige entrada em `src-tauri/build.rs` e permissão
   `allow-<comando>` na capability da janela. Sem isso o comando não é
   alcançável pela UI.
4. A CSP fica só no `tauri.conf.json`, sem wildcard em `script-src`,
   `connect-src` ou `frame-src`.
5. Nenhum `{@html}` com dado do engine. Letra e metadado entram como texto.
6. Nenhum segredo em commit, log, fixture ou doc.
7. Nenhum código GPL/AGPL no binário do produto.
8. Nenhum comentário novo em código. Código se explica por nomes.
9. A UI consome o contrato; nunca faz fork local de tipo do protocolo.
10. A UI não declara cor nem tamanho literal. Valor visual vem de token.
11. Commits atômicos e Conventional Commits.
12. Regra dura de camada (ADR 0005 da raiz,
    `docs/adr/0005-hard-layer-rule-client-vs-rust.md`), R1 a R8:
    - a UI não decide: envia intenção e exibe o que o core devolve;
    - a UI não infere campo nem guarda verdade; derivado vem tipado do core;
    - otimismo é só visual, com prazo, e nunca persiste;
    - comando Tauri é intenção 1:1 com método do wire, sem combinar chamadas;
    - campo ausente no contrato desabilita o controle, nunca se simula;
    - na dúvida, a regra vai para o Rust.

## 6. Fronteira de segredo

A fronteira é estrutural, não um aviso:

- `src-tauri/commands.rs` é a lista fechada de comandos, lida por `build.rs` e
  pela lib. O `tauri-build` gera `allow-<comando>` e `deny-<comando>`, com `_`
  trocado por `-`.
- `src-tauri/capabilities/main.json` concede apenas as permissões que a janela
  usa. Comando fora da lista não é chamável.
- O comando devolve DTO explícito. Nenhum DTO tem campo de token, código de
  dispositivo ou URL assinada.
- `src/lib/ipc/boundary.test.ts` varre `src/` atrás dos nomes proibidos e de
  `{@html}`. É tripwire, não prova; a revisão do DTO continua obrigatória.
- Device code flow: o Rust guarda o `device_code` e devolve só `user_code`,
  `verification_uri` e `expires_in` quando esse fluxo for implementado.
- URL assinada: o Rust resolve e abre o stream. A UI recebe `trackId`,
  `positionMs`, `durationMs` e `isPlaying`, nunca a URL.

## 7. Ordem de mudança entre áreas

1. `protocol`: contrato e fixtures.
2. `core`: domínio e transporte.
3. `audio`: áudio de sistema operacional.
4. `design`: token e asset.
5. `client`: shell e UI.

Nunca comece pelo cliente quando a mudança é de contrato, núcleo ou áudio.

## 8. Fluxo

1. Ler `docs/route.md`, `docs/status.md` e a spec do domínio.
2. Escrever ou ajustar a spec quando o comportamento muda.
3. Implementar em fatia pequena com teste.
4. Rodar o gate completo e, ao fim de qualquer `.svelte`, rodar `npm run lint:css`.
5. Atualizar status e rota.
6. Commitar. Todo PR que toca Svelte deve citar a saída do `lint:css` e do `stylelint` de `<style>`.

## 9. Condições de parada

Pare e pergunte antes de:

- adicionar comando que devolva segredo ou URL assinada;
- acrescentar dependência nova sem verificar licença;
- afrouxar a CSP ou conceder permissão ampla na capability;
- trocar o roteador, o framework de UI ou o shell;
- introduzir Tailwind, SSR, Node no runtime ou Chromium embutido;
- copiar token do `design` sem atualizar o lock;
- usar `unwrap()` ou `panic!` em caminho de produção;
- alterar `.gitignore` para permitir artefato de build.

## 10. Shell

Windows tem Coreutils for Windows (`winget install Microsoft.Coreutils`). Use os
comandos Unix nativos no PowerShell: `ls`, `cat`, `grep`, `find`, `xargs`,
`sort`, `tee`, `head`, `tail`, `wc`. Não traduza para `Get-ChildItem`,
`Select-String` ou cmdlets equivalentes.

Se um alias do PowerShell interceptar, chame `ls.exe`/`grep.exe` ou remova o
alias. `NUL` substitui `/dev/null`. O escape do PowerShell é crase, não `\`.

## Git e branches

- Trunk-based: `main` e branches curtas. `develop`, `staging` e `release/*`
  foram aposentados no ADR 0006.
- PR para `main`; um PR vira um commit por squash. Não commite nem faça push
  direto em `main`.
- CI em PR (Linux) e em push na `main` (Windows/macOS por filtro de caminho);
  os workflows ficam na raiz.
- Release é uma tag `vX.Y.Z` na `main`; não crie tag por área.
- Conventional Commits; não use `--no-verify`.

## Skills

As skills ficam só em `.agents/skills` na raiz, com um único
`skills-lock.json`. Esta área não mantém cópia nem lock próprio.
Invoque a skill relevante antes de tarefa grande: spec, implementação, review,
debug ou release.

## Modelos e custo

Teto por 1M de tokens: input **$1,50** e output **$2,50**. Modelo acima do teto não entra em agente, default ou fallback.

| Contexto | Modelo |
|---|---|
| Leitura e análise em massa | `opencode/deepseek-v4.1-flash-free` |
| Código geral | `opencode-go/deepseek-v4.1-flash` |
| Patch pequeno/médio | `opencode-go/qwen3.8-flash` |
| Terminal/DevOps | `opencode-go/glm-5.3-flash` |
| Contexto >200K, PDF ou imagem | `antigravity-shim/gemini-4-argon-high` |
| Tarefa difícil | `opencode-go/deepseek-v4.1-flash#xhigh` |

- Nunca use `opencode-go/gemini-4-argon`. Custa $2/$10 por 1M.
- Rota de assinatura (`claude-agent`, `claude-luciana`, `antigravity-shim`) consome cota. Não é `$0`.
- Nomeie o modelo no prompt do subagente. O modelo é fixo no frontmatter.
- `max` só com pedido explícito.
