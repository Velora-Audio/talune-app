# Talune Client

Cliente do Talune: Svelte 5 com runes sobre Vite, empacotado em Tauri 2. O
WebView é o do sistema em todos os alvos.

Este repositório contém shell, UI e, no futuro, o áudio nativo de mobile. Não
contém catálogo, auth, fila, decode nem contrato: esses vivem em `talune-core` e
`talune-protocol`. O áudio de sistema operacional de desktop vive em
`talune-audio`.

## Estado

1.0.0 do produto (wire 1.23). O pacote desktop é Windows (MSI/NSIS/MSIX) e
macOS (`.app`, `.dmg` e Homebrew). Android, iOS e Android TV ainda não têm build
neste repositório. Veja [docs/status.md](docs/status.md).

## Stack

- Vite 8 e Svelte 5 com runes, sem SvelteKit e sem SSR.
- `svelte-spa-router` 5.1.1 com roteamento por hash.
- Tauri 2 com CSP declarada e capabilities por comando.
- CSS puro com tokens gerados pelo `talune-design`. Sem Tailwind.

## Comandos

```powershell
npm ci
npm run check
npm run test
npm run build

npx tauri dev

cd src-tauri
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

`npm run sync:tokens` atualiza `src/styles/` a partir do `talune-design` e
reescreve o lock SHA-256. Requer o repositório irmão no disco ou a variável
`TALUNE_DESIGN_DIR`.

### Target do Cargo

Não versione `build.target-dir`: caminho absoluto quebra no Windows e no CI.
Defina `CARGO_TARGET_DIR` no ambiente, apontando para um temporário do SO —
macOS: `export CARGO_TARGET_DIR="$TMPDIR/cargo-target"` em `~/.zshrc`;
Linux: `"${XDG_CACHE_HOME:-$HOME/.cache}/cargo-target"` ou `/tmp/cargo-target`;
Windows: `[Environment]::SetEnvironmentVariable('CARGO_TARGET_DIR', "$env:LOCALAPPDATA\Temp\cargo-target", 'User')` (limpo pelo Sensor de Armazenamento).
Os scripts de build (`build-sidecar.mjs`, `build-windows.ps1`, `build-msix.ps1`,
`build-mac.sh`) resolvem o target efetivo via `cargo metadata`, cobrindo env,
config e padrão.

### Build macOS

```bash
chmod +x scripts/build-mac.sh
./scripts/build-mac.sh
```

Gera `.app`, `.dmg` e o cask em `dist/homebrew/talune.rb`. Requer macOS com
Xcode Command Line Tools. Passo a passo, CI e Homebrew em
[docs/distribuicao-macos.md](docs/distribuicao-macos.md).

## Instalação

O pacote 1.0 é desktop: Windows e macOS. A matriz completa está em
[docs/distribuicao.md](docs/distribuicao.md).

### macOS — Homebrew

O repo de binários é público (`Velora-Audio/talune-app`, antes tap
`homebrew-talune`): clonar o repo e ler o cask não exigem token. O código do
cliente continua privado.

```bash
brew tap velora-audio/talune-app https://github.com/Velora-Audio/talune-app
brew install --cask talune
```

Fora do padrão `homebrew-*`, o tap usa URL explícita e pede `brew trust` na
primeira vez. O cask só instala depois do release `vX.Y.Z` no repo público
com os instaladores anexados. O código-fonte continua privado; só os
instaladores são públicos. Detalhes em "Repo público de binários" em
[docs/distribuicao-macos.md](docs/distribuicao-macos.md).

Sem tap, instale o cask local que o build gera com o SHA-256 real do DMG:

```bash
./scripts/build-mac.sh --universal
brew install --cask ./dist/homebrew/talune.rb
```

O cask remove o atributo de quarentena (`xattr`), então um app sem notarização
abre. O estado dos três caminhos do Gatekeeper (cask, DMG direto e notarização)
está em [docs/distribuicao-macos.md](docs/distribuicao-macos.md).

### macOS — DMG

```bash
hdiutil attach Talune_1.0.0_universal.dmg
ditto "/Volumes/Talune/Talune.app" /Applications/Talune.app
hdiutil detach "/Volumes/Talune"
xattr -dr com.apple.quarantine /Applications/Talune.app
open /Applications/Talune.app
```

Na primeira abertura o macOS ainda pode barrar o app ad-hoc (sem assinatura
de Developer ID): abra `Ajustes → Privacidade e Segurança` e clique em
**"Abrir mesmo assim"**. Depois disso abre normal.

### Windows — MSI e NSIS

Baixe `Talune_1.0.0_x64_en-US.msi` ou `Talune_1.0.0_x64-setup.exe` do release.
O NSIS instala em silêncio com `/S`; o MSI com `/quiet`. O MSIX é opcional, exige
Windows SDK e assinatura; veja [docs/distribuicao.md](docs/distribuicao.md).

### Dev no navegador

`npm run dev` sobe só o Vite em `http://localhost:1420`. Fora do shell Tauri,
`src/lib/ipc/navegador/ativar.ts` instala `mockIPC` de `@tauri-apps/api/mocks`
apenas em `import.meta.env.DEV`, com dados de teste e eventos simulados; use o
DevTools do Chrome para inspecionar a UI. O build de produção não inclui o mock.
Capas usam o esquema `talune-cover://` e caem no placeholder no navegador.

## Estrutura

```text
src/                 UI Svelte 5
src/routes/          sete telas
src/lib/router/      tabela de rotas e focus manager
src/lib/ipc/         DTOs e chamadas tipadas
src/styles/          tokens sincronizados e lock
src-tauri/           shell Tauri 2
docs/                rota, status, specs e ADRs
scripts/             sincronização de tokens
```

## Licença

Proprietário. Todos os direitos reservados.
