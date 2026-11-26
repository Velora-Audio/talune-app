# Build e distribuição macOS

## Por que não dá para gerar o `.dmg` no Windows

O build macOS do Tauri usa o SDK do Xcode, `codesign` e `hdiutil`. Nada disso
existe no Windows e não há cross-compile suportado. O `.dmg` precisa sair de um
Mac: o do seu amigo ou um runner `macos-*` do GitHub Actions.

O app no Mac é in-process: `MacEngine` injeta o dispatch do core e o CoreAudio
no mesmo processo do shell. Não existe `taluned-win` nem named pipe no bundle
macOS.

## Caminho A — compilar no Mac do seu amigo

### Pré-requisitos

- macOS 14 (Sonoma) ou mais novo. O menu usa a Popover API do WKWebView 17; em
  versões anteriores o app abre, mas o menu de contexto pode não abrir.
- Xcode Command Line Tools:

```bash
xcode-select --install
```

- Node 22.12 ou mais novo.
- Rust stable via [rustup](https://rustup.rs).
- Acesso aos quatro repositórios privados.
- Homebrew, se for instalar pelo cask.

### Layout dos repositórios

Os paths do `Cargo.toml` são irmãos. Os quatro precisam ficar lado a lado:

```text
~/Developer/
├── talune-client/
├── talune-core/
├── talune-protocol/
└── talune-audio/
```

```bash
mkdir -p ~/Developer
cd ~/Developer
git clone git@github.com:Velora-Audio/talune-client.git
git clone git@github.com:Velora-Audio/talune-core.git
git clone git@github.com:Velora-Audio/talune-protocol.git
git clone git@github.com:Velora-Audio/talune-audio.git
```

### Build

```bash
cd ~/Developer/talune-client
chmod +x scripts/build-mac.sh
./scripts/build-mac.sh
```

O script:

1. confere Xcode CLT, Node 22, Rust e os três repositórios irmãos;
2. roda `npm ci`, `npm run check` e `npm run test`;
3. roda `npx tauri build --target <alvo>`;
4. localiza o `.app` e o `.dmg`;
5. calcula o SHA-256 e gera `dist/homebrew/talune.rb` com a URL local do DMG.

Alvos:

```bash
./scripts/build-mac.sh
./scripts/build-mac.sh --universal
./scripts/build-mac.sh --target x86_64-apple-darwin
./scripts/build-mac.sh --no-tests
```

Sem opção, compila para a arquitetura da máquina. `--universal` gera um bundle
com arm64 e x86_64, que é o formato recomendado para distribuir.

Saída esperada:

```text
src-tauri/target/<alvo>/release/bundle/macos/Talune.app
src-tauri/target/<alvo>/release/bundle/dmg/Talune_<versão>_<arch>.dmg
dist/homebrew/talune.rb
```

## Caminho B — compilar pelo GitHub Actions (a partir do Windows)

O workflow `.github/workflows/release-macos.yml` roda em `macos-14`, faz
checkout dos quatro repositórios e chama `npx tauri build`.

- Manual: Actions → `release-macos` → Run workflow. Escolha
  `universal-apple-darwin`, `aarch64-apple-darwin` ou `x86_64-apple-darwin`.
- Tag não dispara build: o workflow só roda por dispatch na `main`. O DMG sai
  como artifact; o anexo ao release é manual.

O secret necessário é `TALUNE_REPOS_TOKEN`, com leitura nos repositórios
`talune-protocol`, `talune-core` e `talune-audio`. O mesmo secret já é usado
pelo `ci.yml`. Os checkouts irmãos default para `main`; os inputs
`protocol_ref`, `core_ref` e `audio_ref` permitem pinar uma tag ou commit.

Baixe o artifact `talune-macos-<alvo>` na página da execução e envie o `.dmg`
para o Mac do seu amigo. Em repositório privado, o asset do release também é
privado: o download pelo navegador exige login. Para o Homebrew baixar sem
login, o DMG precisa estar em uma URL pública.

O alvo universal compila duas arquiteturas e é mais lento. Se o Mac do amigo for
Apple Silicon, `aarch64-apple-darwin` gera um DMG menor e mais rápido.

## Instalar com Homebrew

O cask usa a DSL estruturada de `postflight_steps` com `run` e o token
`{{appdir}}`, que o Homebrew 7.0.13 carrega sem erro. O cask publicado vive no
repo `Velora-Audio/talune-app`, a casa pública de todos os binários (DMG hoje,
MSI/NSIS/MSIX quando forem gerados); o `dist/homebrew/talune.rb` gerado pelo
script de build serve de base para atualizar versão e SHA-256.

### Cask local (recomendado para o amigo)

O script de build gera um cask com `url "file://..."` apontando para o DMG
recém-gerado e o SHA-256 real:

```bash
brew install --cask ./dist/homebrew/talune.rb
```

O cask só funciona enquanto o DMG estiver no caminho absoluto gravado na linha
`url`, então ele serve para instalar na mesma máquina que gerou o DMG. Se o DMG
veio de outro Mac, edite a `url` para o caminho do arquivo no Mac do amigo ou
use a instalação sem Homebrew abaixo.

### Repo público de binários (antes tap `homebrew-talune`)

O repo `Velora-Audio/talune-app` é público desde 2026-11-12 e tem
`Casks/talune.rb` na versão 1.0.0 (aarch64, SHA-256 `fe8fbd37…`, igual ao DMG
gerado localmente). Fora do padrão `homebrew-*`, o tap usa URL explícita;
`brew tap`, `brew trust` e a leitura do cask não pedem token. O código do
cliente continua privado.

A `url` do cask aponta para o release `v1.0.0` do próprio
`Velora-Audio/talune-app` (público, sem código do produto), então o
download é anônimo e dispensa token. Estado do download (spec
`2026-11-12-release-1-0-0-tap-publico.md`): o release `v1.0.0` existe com o
`Talune_1.0.0_aarch64.dmg` anexado e o digest bate com o `sha256` do cask.
`brew install --cask talune` funciona em qualquer Mac Apple Silicon, sem
token e sem login. MSI/NSIS/MSIX entram como assets do release deste mesmo
repo quando forem gerados no Windows.

Para publicar uma versão nova:

1. Gere os instaladores e copie os SHA-256: DMG pelo script, MSI/NSIS/MSIX no
   Windows. Anexe todos ao mesmo release do `talune-app`.
2. Atualize `version` e `sha256` em `Casks/talune.rb` no repo.
3. Confira a URL: o nome do asset precisa ser exatamente o que o Tauri gerou
   (`Talune_<versão>_universal.dmg`, `..._aarch64.dmg` ou `..._x64.dmg`). O
   `version` do cask e a tag do release precisam bater com o `version` do
   `src-tauri/tauri.conf.json`.
4. Instale:

```bash
brew tap velora-audio/talune-app https://github.com/Velora-Audio/talune-app
brew install --cask talune
```

O `postflight_steps` remove o atributo de quarentena do app. Sem isso, um app
ad-hoc sem notarização pode ser bloqueado pelo Gatekeeper.

O cask publicado usa `url` versionada (`.../download/v#{version}/...`), o
`sha256` real do DMG e `depends_on macos: :sonoma`: `brew audit --cask
velora-audio/talune-app/talune` passa limpo (tap com URL explícita pede
`brew trust` antes). O `scripts/build-mac.sh` já gera o
cask local com SHA real e a mesma forma de `depends_on`.

## Instalar sem Homebrew

```bash
hdiutil attach Talune_<versão>_universal.dmg
ditto "/Volumes/Talune/Talune.app" /Applications/Talune.app
hdiutil detach "/Volumes/Talune"
xattr -dr com.apple.quarantine /Applications/Talune.app
open /Applications/Talune.app
```

`ditto` preserva os metadados do bundle melhor que `cp -R`.

## Assinatura e notarização

Por padrão o build é ad-hoc ou sem assinatura. Isso basta para abrir o app na
máquina que compilou, mas um app baixado da internet fica com quarentena e o
Gatekeeper pode dizer que o app está danificado. O `xattr` do cask resolve.

Para distribuir sem esse passo, use um Apple Developer ID e notarize:

- `APPLE_CERTIFICATE`
- `APPLE_CERTIFICATE_PASSWORD`
- `APPLE_SIGNING_IDENTITY`
- `APPLE_ID`
- `APPLE_PASSWORD`
- `APPLE_TEAM_ID`

O `release-macos.yml` já lê esses secrets: importa o certificado num keychain
temporário e repassa `APPLE_ID`, `APPLE_PASSWORD` e `APPLE_TEAM_ID` ao
`npx tauri build`. O Tauri assina e notariza quando as variáveis estão
presentes. Sem conta de desenvolvedor, mantenha o `xattr` no cask.

### Gatekeeper: estado dos três caminhos

| Caminho | Estado | Ação do usuário |
| --- | --- | --- |
| Cask do Homebrew | O `postflight_steps` do cask do tap roda `xattr -dr com.apple.quarantine` em `Talune.app` (`must_succeed: false`). | Nenhuma. |
| DMG direto | Documentado em "Instalar sem Homebrew": `xattr -dr` e, se o macOS ainda barrar, **Abrir mesmo assim** em `Ajustes → Privacidade e Segurança`. | Os dois passos manuais. |
| Notarização | O workflow lê `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD` e `APPLE_TEAM_ID`. Sem `APPLE_CERTIFICATE`, o passo do certificado imprime "build ad-hoc" e sai com 0. | Nenhuma, depois que houver Developer ID e os secrets. |

Sem os secrets o build segue ad-hoc, conforme a leitura do workflow. Não foi
executado: um secret ausente chega ao passo de build como string vazia, e se o
Tauri trata `APPLE_ID`, `APPLE_PASSWORD` e `APPLE_TEAM_ID` vazios como
"não configurado" só o CI confirma.

## Dev no Mac

```bash
./dev-talune.sh
```

O motor é in-process; não há sidecar para compilar nem daemon para subir. O
script só encerra o app anterior, libera a porta 1420 e chama `npx tauri dev`.

Não use `npm run tauri` no Mac: o script do `package.json` define
`CARGO_TARGET_DIR=C:/tleng/tauri-dev`, um caminho de Windows. Use `npx tauri` ou
os scripts do repositório.

## Troubleshooting

- `xcrun: error: invalid active developer path`: rode `xcode-select --install`.
- `linker not found` ou erro de SDK: confirme o Xcode CLT com `xcode-select -p`.
- Porta 1420 ocupada: `lsof -ti:1420 | xargs kill -9`.
- "Talune está danificado": `xattr -dr com.apple.quarantine /Applications/Talune.app`.
- App morre com `Killed: 9` em Apple Silicon: assinatura ausente. Rebuild com
  `npx tauri build` no Mac ou assine ad-hoc com
  `codesign --force --deep --sign - /Applications/Talune.app`.
- Áudio: o CoreAudio usa modo shared; exclusive/DAC ainda não foi validado.
- Login real, primeira saída de áudio e capas contra o TIDAL: validar no Mac
  real antes de considerar a release pronta.
- `brew uninstall --zap` remove dados do app, mas não os itens do Keychain
  (`Talune/secrets`). Remova-os pelo Acesso às Chaves, se necessário.
