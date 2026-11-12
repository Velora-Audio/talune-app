# AGENTS.md — Talune Client

Instruções para agentes de IA e humanos neste repositório. Leia
[docs/route.md](docs/route.md) antes de qualquer tarefa.

## 1. Papel deste repo

Este repositório contém o cliente do Talune: shell Tauri 2, UI Svelte 5, o
composition root do engine e, no futuro, o áudio nativo de mobile (Media3 no
Android e `AVAudioSession` no iOS).

Regra de corte: se a mudança não é UI, shell, empacotamento, composition root ou
áudio nativo de mobile, ela pertence a outro repositório.

O composition root injeta o dispatch do engine e o áudio. Ele não mapeia método
do wire, não valida parâmetro de domínio e não implementa catálogo, auth, fila,
decode ou regra de negócio.

Não entram aqui:

- catálogo, auth, biblioteca, fila e decode, que vivem em `talune-core`;
- normalização de `trackResult` e `lyricsResult`, que vive em `talune-core`;
- cliente do named pipe, framing, handshake de sessão e supervisão do sidecar,
  que vivem em `talune-core/crates/talune-engine-pipe`;
- sidecar WASAPI, servidor do pipe, DPAPI, armazenamento de segredo e CoreAudio,
  que vivem em `talune-audio`;
- contrato e tipos do protocolo, que vivem em `talune-protocol`;
- token, tipografia e assets canônicos, que vivem em `talune-design`.

Repos irmãos:

| Repo | Conteúdo |
| --- | --- |
| `talune-protocol` | contrato versionado, schema e fixtures |
| `talune-core` | núcleo portátil, incluindo o transporte do engine |
| `talune-audio` | áudio nativo de sistema operacional |
| `talune-design` | tokens, tipografia e assets |

## 2. Stack

- Svelte 5 com runes, Vite como SPA e Tauri 2 como shell.
- Sem SvelteKit, sem SSR, sem Node no runtime e sem Chromium embutido. O WebView
  é sempre o do sistema: WebView2, WKWebView ou System WebView.
- Roteamento por hash com `svelte-spa-router`. A decisão está em
  [docs/adr/0001-shell-and-router.md](docs/adr/0001-shell-and-router.md).
- CSS puro com os tokens do `talune-design`. Sem Tailwind e sem CSS-in-JS.
- TypeScript estrito no frontend; Rust no shell.

## 3. Mapa do repositório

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

```powershell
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

`npm run build` precede os comandos Cargo: `tauri::generate_context!` embute
`dist/` no binário e falha quando o diretório não existe. A ordem do gate é a
acima, não a ordem alfabética.

`cargo build --release` não é redundante: `clippy --all-targets` e `cargo test`
arrastam dev-dependencies, e a unificação de features pode esconder feature
faltando no build real.

Windows usa `stable-x86_64-pc-windows-gnu`. O build de release precisa de
`dlltool` do MinGW no `PATH`.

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

## 7. Ordem de mudança entre repos

1. `talune-protocol`: contrato e fixtures.
2. `talune-core`: domínio e transporte.
3. `talune-audio`: áudio de sistema operacional.
4. `talune-design`: token e asset.
5. `talune-client`: shell e UI.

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
- copiar token do `talune-design` sem atualizar o lock;
- usar `unwrap()` ou `panic!` em caminho de produção;
- alterar `.gitignore` para permitir artefato de build.

## 10. Shell

Windows tem Coreutils for Windows (`winget install Microsoft.Coreutils`). Use os
comandos Unix nativos no PowerShell: `ls`, `cat`, `grep`, `find`, `xargs`,
`sort`, `tee`, `head`, `tail`, `wc`. Não traduza para `Get-ChildItem`,
`Select-String` ou cmdlets equivalentes.

Se um alias do PowerShell interceptar, chame `ls.exe`/`grep.exe` ou remova o
alias. `NUL` substitui `/dev/null`. O escape do PowerShell é crase, não `\`.

## 11. Git e branches

| Branch | Papel | Origem | Destino |
| --- | --- | --- | --- |
| `main` | produção; única que roda CI | `staging`, `release/*` ou `hotfix/*` | tag |
| `staging` | pré-release | `develop` ou `release/*` | `main` |
| `develop` | integração; default branch | `feat/`, `fix/`, `docs/*` | `staging` |
| `feat/`, `fix/`, `docs/*` etc. | trabalho curto | `develop` | `develop` |
| `release/x.y.z` | estabilização | `develop` | `staging` e `main` |
| `hotfix/*` | correção urgente | `main` | `main` e `develop` |

- CI roda só em `push` na `main`. `develop`, `staging`, `release/*`, `hotfix/*`, feature e PR não disparam pipeline.
- O gate local é obrigatório antes do merge; sem CI em PR, o merge não tem segunda barreira.
- Feature, fix e docs entram por squash em `develop`; um PR vira um commit.
- Release entra em `main` por merge commit, seguida da tag `vX.Y.Z`.
- Nunca mergear `develop` numa feature; rebase a feature em `develop`.
- Nunca commit ou push direto em `main`; o merge vem de `staging` ou `release/*`.
- Branch mergeada é apagada.
- Não use `--no-verify`.
- Fluxo, versão e tag: skill `talune-release-and-versioning` na raiz e ADR 0003.

## 12. Skills

O repositório tem `.agents/skills` e `skills-lock.json`, no formato dos irmãos.
Cada pasta tem um `SKILL.md` e uma entrada no lock. Pack externo entra com a
cópia da raiz; pack local entra com `sourceType: local` e a entrada no lock no
mesmo commit.

Vinte e dois packs, escolhidos por cobrirem arquivos que um agente abre aqui:

- Svelte, quatro dos cinco da raiz: `svelte`, `svelte-core-bestpractices` e
  `svelte-code-writer` (oficiais do `sveltejs`, o segundo traz CLI de consulta
  de documentação) e `svelte5-best-practices`
- CSS e UI: `talune-css` (local, regras do produto), `modern-css`,
  `modern-web-guidance`, `design-systems`, `ui-design`, `ux-design`,
  `web-design-guidelines`
- Movimento e performance: `motion`, `animation-performance`, `web-perf`
- Shell e Rust curto: `tauri-development`, `rust`, `rust-best-practices`,
  `rust-patterns`
- Processo: `test-driven-development`, `testing`, `clean-code`,
  `security-best-practices`

A lista acima é a contagem e os nomes de `.agents/skills`; o `skills-lock.json`
tem exatamente as mesmas entradas.

`svelte-runes` fica de fora: `svelte-core-bestpractices` e
`svelte5-best-practices` já cobrem rune e brigam menos pela mesma decisão.
`auth-implementation-patterns` fica de fora de propósito: a tela de auth mostra
estado, não implementa auth. `rust-async-patterns`, `rust-engineer`,
`rust-refactor-helper`, `rust-code-navigator` e `rust-trait-explorer` também: o
shell é composition root fino, não domínio.

O pack local `talune-css` entra no lock com `computedHash`: SHA-256 dos bytes
de `.agents/skills/talune-css/SKILL.md` em hexadecimal minúsculo. O
`.gitattributes` força `eol=lf`, então o hash é o mesmo em qualquer plataforma.
O comando está na seção 14 da skill.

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
