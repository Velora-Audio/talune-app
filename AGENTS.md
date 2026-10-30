# AGENTS.md — Velora Audio

Guia para agentes de IA e humanos que abrem `D:\Velora Audio` no Zed.

## 1. Como esta pasta funciona

A raiz é um repositório meta (`velora-audio`). Ele versiona apenas os arquivos
de meta: `AGENTS.md`, `README.md`, `CHANGELOG.md`, `CONTRIBUTING.md`,
`SECURITY.md`, `LICENSE`, `.editorconfig`, `.gitattributes`, `.gitignore`,
`.github`, `.agents`, `skills-lock.json`, `project-map.json` e `GOALS.md`. Os
repositórios de produto ficam dentro dela e são ignorados pelo Git da raiz.

`C:\Users\gusmunix\Desenvolvimento\Velora Audio` e `D:\Velora Audio` apontam
para o mesmo workspace. Trate qualquer caminho em `C:` como atalho para `D:`.

Cada subpasta de produto é um repositório independente, com `AGENTS.md`, `docs`,
`docs/specs`, `.agents/skills` e `skills-lock.json` próprios.

| Pasta | Papel |
| --- | --- |
| `talune-protocol` | contrato versionado, schema e fixtures |
| `talune-core` | núcleo Rust portátil |
| `talune-design` | tokens, UI/UX, tipografia e assets |
| `talune-windows` | engine WASAPI e app WinUI 3 |
| `talune-apple` | apps macOS e iOS |
| `talune-android` | apps Android e Android TV |
| `labs` | acervo de pesquisa: catálogo de bibliotecas, licenças e refs (ignorado pelo Git) |

Abra a raiz no Zed para enxergar todos os repos. Antes de editar, entre na
pasta do repo e leia `AGENTS.md` e `docs/route.md`.

## 2. Ordem de trabalho

1. Contrato: `talune-protocol`.
2. Núcleo: `talune-core`.
3. Design: `talune-design`.
4. Aplicativo: `talune-windows`, `talune-apple` ou `talune-android`.

Nunca comece pelo app quando a mudança é de contrato ou de núcleo. Nunca faça
fork local de tipo do protocolo.

## 3. Specs e skills

Toda spec nasce da skill `spec-driven-development`. Toda decisão estrutural
vira ADR pela skill `documentation-and-adrs`. Contrato passa por
`api-and-interface-design`. Implementação usa a skill da linguagem do repo:
`rust`, `swift`, `swiftui-development`, `kotlin-development` ou
`android-development`.

Cada repo tem seus próprios packs e o `skills-lock.json` correspondente. Não
copie skill entre repos sem atualizar o lock.

A raiz tem uma biblioteca ampla em `.agents/skills` (34 packs) e seu próprio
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
| `labs/refs/` | 25 repositórios clonados, sem `.git`, somente leitura |
| `labs/refs/refs.json` | ficha de cada ref: licença, resumo, stack, API, LOC |

Antes de adicionar dependência ou copiar solução, consulte o acervo e siga
`labs/AGENTS.md`. Regra curta: permissivo pode ser reutilizado com aviso; GPL,
AGPL, BUSL, proprietário ou sem licença servem apenas para leitura e
reimplementação independente.

## 5. Regras de produto

- UI nativa em todas as plataformas. Sem aplicação web, híbrida ou runtime de
  navegador.
- Rust onde reduz risco ou compartilha lógica: núcleo, contrato, engine e
  ferramentas.
- Windows: Rust sobre `windows-rs` (binding canônico); engine em Rust; UI (quando houver) em Rust com `windows-reactor` sobre WinUI 3, sem C# ou .NET.
- Apple: SwiftUI; áudio CoreAudio/AVPlayer.
- Android/TV: Kotlin/Compose; áudio Media3.
- Nenhum segredo em commit, log, fixture ou doc.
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

# talune-windows
cd talune-core
.\workspace\bootstrap.ps1
cd ..\talune-windows\engine
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test

# talune-apple
cd talune-apple\native
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test

# talune-android
cd talune-android\native
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## 8. Git

- Um commit por repo, não um commit para a raiz inteira.
- A raiz versiona apenas o meta: `AGENTS.md`, `README.md`, `.editorconfig`,
  `.gitignore`, `.github`, `.agents`, `skills-lock.json` e `project-map.json`.
- Tag `vX.Y.Z` por repo.
- Bump de contrato: tag no protocolo, depois no core, depois nos apps.
- Nunca reescreva tag publicada.
- Nunca faça push de `.env`, token ou artefato de build.

## 9. Auditoria

Antes de finalizar:

1. `git status` limpo no repo tocado.
2. `cargo fmt`, `clippy` e `test` verdes.
3. Links de documentação válidos.
4. Nenhuma menção a tema privado.
5. `skills-lock.json` batendo com `.agents/skills`.
6. `CHANGELOG.md` e `docs/status.md` atualizados quando o comportamento muda.

## 9. Shell

Windows tem Coreutils for Windows (`winget install Microsoft.Coreutils`). Use
os comandos Unix nativos no PowerShell: `ls`, `cat`, `grep`, `find`, `xargs`,
`sort`, `tee`, `head`, `tail`, `wc`. Não traduza para `Get-ChildItem`,
`Select-String` ou cmdlets equivalentes.

Se um alias do PowerShell interceptar, chame `ls.exe`/`grep.exe` ou remova o
alias. `NUL` substitui `/dev/null`. O escape do PowerShell é crase, não `\`.
`dir`, `more`, `expand`, `kill`, `timeout` e `whoami` não são fornecidos.

## 10. Mapa de funções

[`project-map.json`](project-map.json) é a fonte de verdade de responsabilidades
por repo, pacote, arquivo, símbolo e camada.

Antes de criar ou mover uma função:

1. Procure a capability em `routing`.
2. Confirme o dono em `repos[].packages[].files[].functions`.
3. Se a capability não existir, decida a camada e atualize o JSON no mesmo
   commit.
4. Se o código divergir do mapa, corrija o código ou o mapa antes de concluir.

Regra de corte: UI, janela, device, permissão de sistema e ciclo de vida de app
não entram no core. Catálogo, auth, fila e decode não entram no app. Contrato
não carrega regra de negócio, áudio ou UI.

## 11. Metas

[`GOALS.md`](GOALS.md) é a fila de estabilização e as metas de backend por
camada. Consulte antes de abrir frente nova. O catálogo de referências do lab
fica em `labs/refs/refs.json` e serve para leitura, nunca para cópia.
