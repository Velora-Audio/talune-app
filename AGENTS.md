# AGENTS.md — Velora Audio

Guia para agentes de IA e humanos que abrem `D:\Velora Audio` no Zed.

## 1. Como esta pasta funciona

A raiz é um repositório meta (`velora-audio`). Ele versiona apenas os arquivos
de meta: `AGENTS.md`, `README.md`, `CHANGELOG.md`, `CONTRIBUTING.md`,
`SECURITY.md`, `LICENSE`, `.editorconfig`, `.gitattributes`, `.gitignore`,
`.github`, `.agents`, `docs`, `skills-lock.json`, `project-map.json` e
`GOALS.md`. Os repositórios de produto ficam dentro dela e são ignorados pelo
Git da raiz.

Decisões estruturais do workspace ficam em `docs/adr`. O ADR 0001 aceita Svelte
5 com Tauri 2 como stack do cliente. O ADR 0002 define a topologia de
repositórios: transporte no core, áudio nativo em `talune-audio` e mobile no
cliente. O ADR 0003 separa a versão da wire da versão do artefato. O ADR 0004
coloca o despacho de domínio portátil no core e o composition root no cliente. O
ADR 0005 fixa a regra dura de camada (R1 a R8): a UI não decide, não infere
campo e não é fonte de verdade; na dúvida, a regra vai para o Rust.

`C:\Users\gusmunix\Desenvolvimento\Velora Audio` e `D:\Velora Audio` apontam
para o mesmo workspace. Trate qualquer caminho em `C:` como atalho para `D:`.

Cada subpasta de produto é um repositório independente, com `AGENTS.md`, `docs`,
`docs/specs`, `.agents/skills` e `skills-lock.json` próprios.

| Pasta | Papel |
| --- | --- |
| `talune-protocol` | contrato versionado, schema e fixtures |
| `talune-core` | núcleo Rust portátil, com transporte em `talune-engine-pipe` e despacho em `talune-engine-dispatch` |
| `talune-audio` | áudio nativo: sidecar WASAPI, DPAPI, armazenamento de segredo e CoreAudio |
| `talune-design` | tokens, UI/UX, tipografia e assets |
| `talune-client` | cliente Svelte 5 + Tauri 2: shell, UI, empacotamento e áudio nativo de mobile |
| `labs` | acervo de pesquisa: catálogo de bibliotecas, licenças e refs (ignorado pelo Git) |

`talune-windows`, `talune-apple` e `talune-android` estão em arquivamento. Servem
como referência de comportamento e não recebem feature nova.

Regra permanente: tudo o que vem de `talune-windows`, `talune-apple` e
`talune-android`, incluindo a branch `feat/nova-ui`, é só para conferência e
nunca é canônico. A interface mudou, a base daquela UI era beta e tinha defeitos,
e o repositório foi arquivado. Não copie layout, medida, estilo, comportamento nem
tolerância como verdade: use como pista de lógica e armadilha, e valide no
contrato e no código atuais. Onde divergir, valem o contrato, o core, os mocks
atuais e os ADRs.

Abra a raiz no Zed para enxergar todos os repos. Antes de editar, entre na
pasta do repo e leia `AGENTS.md` e `docs/route.md`.

## 2. Ordem de trabalho

1. Contrato: `talune-protocol`.
2. Núcleo: `talune-core`.
3. Áudio: `talune-audio`.
4. Design: `talune-design`.
5. Cliente: `talune-client`.

Nunca comece pelo cliente quando a mudança é de contrato, de núcleo ou de
áudio. Nunca faça fork local de tipo do protocolo. O cliente consome o contrato
e os tokens; não implementa catálogo, auth, fila nem decode. O áudio mobile fica
em plugin nativo, sem regra de negócio.

## 3. Specs e skills

Toda spec nasce da skill `spec-driven-development`. Toda decisão estrutural
vira ADR pela skill `documentation-and-adrs`. Contrato passa por
`api-and-interface-design`. Implementação usa a skill da stack: `rust`,
`svelte`, `tauri-development`, `kotlin-development` ou `swift`.

Cada repo tem seus próprios packs e o `skills-lock.json` correspondente. Não
copie skill entre repos sem atualizar o lock.

A raiz tem uma biblioteca ampla em `.agents/skills` (30 packs) e seu próprio
`skills-lock.json`. Use a raiz para processo e a cópia do repo para a stack.

## 4. Pesquisa e licenças

`labs/` é o acervo de pesquisa, ignorado pelo Git, com duas bases:

| Caminho | Conteúdo |
| --- | --- |
| `labs/libs/libs.json` | 94.085 crates no escopo do produto, com licença e política |
| `labs/libs/audio.json` | 8.666 crates de áudio e vídeo |
| `labs/libs/core.json` | 21.434 crates de domínio |
| `labs/libs/copyleft.json` | 8.537 crates com copyleft |
| `labs/libs/deps.json` | dependências diretas usadas pelos 25 refs |
| `labs/refs/` | 52 repositórios clonados, sem `.git`, somente leitura |
| `labs/refs/refs.json` | ficha de cada ref: licença, resumo, stack, API, LOC |

Antes de adicionar dependência ou copiar solução, consulte o acervo e siga
`labs/AGENTS.md`. Regra curta: permissivo pode ser reutilizado com aviso; GPL,
AGPL, BUSL, proprietário ou sem licença servem apenas para leitura e
reimplementação independente.

## 5. Regras de produto

- UI em Svelte 5 sobre Tauri 2 em todos os alvos. O WebView é o do sistema:
  WebView2 no Windows, WKWebView no Apple e System WebView no Android. Sem
  Electron, sem Chromium embutido, sem Node no runtime e sem SSR.
- Rust onde reduz risco ou compartilha lógica: núcleo, contrato, transporte do
  engine, áudio nativo, shell Tauri e ferramentas.
- O transporte do engine vive em `talune-core/crates/talune-engine-pipe`:
  cliente do named pipe, supervisor do processo do sidecar e serialização do
  wire. O crate é gated por alvo e não depende de `talune-api` nem de
  `talune-player`.
- O despacho de domínio vive em `talune-core/crates/talune-engine-dispatch`:
  método do wire para API do core, validação de parâmetro, erro de protocolo e
  snapshot de sessão. É portátil, roda nos cinco alvos e não chama API de SO,
  socket nem processo.
- O áudio nativo vive em `talune-audio`: sidecar WASAPI, DPAPI, armazenamento de
  segredo e CoreAudio. Não depende de UI.
- A normalização de dados vindos do engine, incluindo `trackResult` e
  `lyricsResult`, fica no `talune-core`, porque é transformação portátil e roda
  nos cinco alvos.
- Windows: `windows-rs` é o binding canônico para Win32, COM e WinRT no motor de
  áudio e no transporte; toolchain MSVC; shell Tauri em Rust; sem C# ou .NET.
- Apple: shell Tauri sobre WKWebView; CoreAudio no `talune-audio`;
  `AVAudioSession`/`AVPlayer` no cliente.
- Android/TV: shell Tauri sobre System WebView; Media3 no cliente.
- Nenhum segredo em commit, log, fixture ou doc. Token, JWT, `device_code` e URL
  assinada nunca cruzam para o WebView.
- Nenhum bypass de DRM.
- Nenhum código GPL/AGPL no binário.
- Commits atômicos e Conventional Commits.
- Mudança de comportamento atualiza spec, status e rota.

## 6. Temas privados

`labs/refs` contém engenharia reversa e código de terceiros. Nada dele entra em
repositório de produto, spec, doc, código, commit, issue ou resposta como
cópia. Use como referência de comportamento e protocolo, nunca como fonte de
implementação, e nunca versione `labs/`.

Os demais temas privados da raiz continuam fora de qualquer repositório de
produto. Não transforme esse material em requisito de produto.

## 7. Comandos por repo

```powershell
# talune-core e talune-protocol
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test

# talune-audio
cd talune-audio/windows
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test

cd ../apple
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test

# talune-client
cd talune-client
npm ci
npm run check
npm run test
cd src-tauri
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

`talune-windows`, `talune-apple` e `talune-android` não entram no gate de
release. O CI deles só roda enquanto o arquivamento não termina.

## 8. Git

- Um commit por repo, não um commit para a raiz inteira.
- A raiz versiona apenas o meta: `AGENTS.md`, `README.md`, `.editorconfig`,
  `.gitignore`, `.github`, `.agents`, `docs`, `skills-lock.json`,
  `project-map.json` e `GOALS.md`.
- Duas linhas de versão: a wire (`MAJOR.MINOR`, só no protocolo) e o artefato
  (`MAJOR.MINOR.PATCH`, em cada repo). A tabela única está no ADR 0003.
- Tag `vX.Y.Z` por repo, igual à linha primária: wire no protocolo, artefato
  nos demais. Tag não existe sem entrada correspondente no `CHANGELOG.md`.
- Bump de contrato: tag no protocolo, depois no core, depois no áudio, no
  design e no cliente.
- Só o dono cria tag, sobe MAJOR ou declara `1.0.0`. Agente sobe PATCH/MINOR e,
  na wire, MINOR com spec aprovada.
- Nunca reescreva tag publicada.
- Nunca faça push de `.env`, token ou artefato de build.

## 9. Auditoria

Antes de finalizar:

1. `git status` limpo no repo tocado.
2. `cargo fmt`, `clippy` e `test` verdes; `svelte-check` e `vitest` verdes no
   cliente.
3. Links de documentação válidos.
4. Nenhuma menção a tema privado.
5. `skills-lock.json` batendo com `.agents/skills`.
6. `CHANGELOG.md` e `docs/status.md` atualizados quando o comportamento muda.
7. Toda tag `vX.Y.Z` tem entrada `[X.Y.Z]` no `CHANGELOG.md`; no protocolo, a
   tag bate com `PROTOCOL_MAJOR`/`PROTOCOL_MINOR` e a entrada com o crate; nos
   demais, a tag bate com o manifesto. A linha do repo na tabela do ADR 0003
   bate com o manifesto e a wire.

## 10. Shell

Windows tem Coreutils for Windows (`winget install Microsoft.Coreutils`). Use
os comandos Unix nativos no PowerShell: `ls`, `cat`, `grep`, `find`, `xargs`,
`sort`, `tee`, `head`, `tail`, `wc`. Não traduza para `Get-ChildItem`,
`Select-String` ou cmdlets equivalentes.

Se um alias do PowerShell interceptar, chame `ls.exe`/`grep.exe` ou remova o
alias. `NUL` substitui `/dev/null`. O escape do PowerShell é crase, não `\`.
`dir`, `more`, `expand`, `kill`, `timeout` e `whoami` não são fornecidos.

## 11. Mapa de funções

[`project-map.json`](project-map.json) é a fonte de verdade de responsabilidades
por repo, pacote, arquivo, símbolo e camada.

Antes de criar ou mover uma função:

1. Procure a capability em `routing`.
2. Confirme o dono em `repos[].packages[].files[].functions`.
3. Se a capability não existir, decida a camada e atualize o JSON no mesmo
   commit.
4. Se o código divergir do mapa, corrija o código ou o mapa antes de concluir.

Regra de corte: UI, janela, permissão de sistema e ciclo de vida de app não
entram no core. Catálogo, auth, fila e decode não entram no app nem no áudio.
Contrato não carrega regra de negócio, áudio ou UI.

- Entra em `talune-engine-pipe`: cliente do named pipe, framing, handshake,
  timeout, reconexão, supervisão do processo do sidecar e serialização do wire.
  Fica gated por `cfg(target_os)` e não depende de `talune-api` nem de
  `talune-player`.
- Entra em `talune-engine-dispatch`: despacho de domínio portátil — método do
  wire para API do core, validação de parâmetro, erro de protocolo e snapshot de
  sessão. Não chama API de sistema operacional, não abre socket nem processo e
  depende de `talune-protocol` e dos crates de domínio do core.
- Entra em `talune-audio`: só o que toca API de sistema operacional — sidecar
  WASAPI, servidor do named pipe, DPAPI, armazenamento de segredo e CoreAudio.
- Entra no `talune-client`: shell Tauri, UI Svelte, composition root do engine e
  áudio nativo de mobile (Media3 e `AVAudioSession`). O composition root injeta
  dispatch e áudio; não mapeia método nem implementa catálogo, auth, fila,
  decode ou regra de negócio.

## 12. Metas

[`GOALS.md`](GOALS.md) é a fila de estabilização e as metas de backend por
camada. Consulte antes de abrir frente nova. O catálogo de referências do lab
fica em `labs/refs/refs.json` e serve para leitura, nunca para cópia.

## 13. Tabela de Governança de Skills para Delegação

Quando delegar tarefas para subagentes, use rigorosamente este mapeamento de skills:

| Quando chamar agente para | Skills a pedir |
|---|---|
| **Spec ou análise** (qualquer repo) | `spec-driven-development`, `documentation-and-adrs`, `planning-and-task-breakdown` (raiz ou core) |
| **Contrato e protocolo** (`talune-protocol`) | `api-and-interface-design`, `rust-testing`, `rust-best-practices`, `security-best-practices` |
| **Implementar no core** | `rust`, `rust-best-practices`, `rust-patterns`, `rust-async-patterns`, `rust-testing`, `test-driven-development`, `clean-architecture`; para refatorar, `rust-refactor-helper` e `rust-code-navigator`; para traits, `rust-trait-explorer` |
| **Áudio nativo** (`talune-audio`) | `rust`, `rust-engineer`, `rust-async-patterns`, `rust-testing`, `security-best-practices` (cofre e DPAPI) |
| **Cliente Svelte** | `svelte-core-bestpractices`, `svelte5-best-practices`, `svelte-code-writer`, `talune-css`, `modern-css`, `test-driven-development` |
| **Shell Tauri em Rust** (`src-tauri`) | `tauri-development`, `rust-best-practices`, `rust-patterns`, `security-best-practices` |
| **Acessibilidade e UI** | `ui-design`, `ux-design`, `web-design-guidelines`, `modern-web-guidance`; para movimento, `motion` e `animation-performance`; para desempenho, `web-perf` |
| **Tokens e design** (`talune-design`) | `design-systems`, `modern-css`, `ui-design`, `ux-design` |
| **Revisão** | `code-review-and-quality` (raiz ou core), `doubt-driven-development` para decisão de alto risco |
| **Bug ou falha de teste** | `debugging-and-error-recovery` (raiz) |
| **Migração ou remoção** | `deprecation-and-migration` (raiz) |
| **Branch, PR e merge** | `git-workflow-and-versioning` (raiz ou core), `ci-cd-best-practices` e `github-actions-efficiency` (protocolo, core, design) |

Ajustes nos prompts:
- Agente que escreve código: `test-driven-development` sempre.
- Agente de merge mecânico: `git-workflow-and-versioning`, e nada de skill de linguagem.
- Não pedir `svelte-runes`: o `AGENTS.md` do cliente deixou de fora de propósito, por conflitar com as outras duas de Svelte.
- Não pedir `auth-implementation-patterns` no cliente: a tela de auth mostra estado, não implementa auth.

