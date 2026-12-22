# Talune Client

Cliente do Talune: Svelte 5 com runes sobre Vite, empacotado em Tauri 2. O
WebView é o do sistema em todos os alvos.

Esta é a área `client/` do monorepo. O contrato vive em `protocol/`, o domínio e
o dispatch em `core/`, e o áudio de sistema operacional em `audio/`. O shell não
implementa catálogo, auth, fila nem decode.

## Estado

`1.1.1` do pacote, wire `1.25`. O desktop é Windows (MSI/NSIS/MSIX) e macOS
(`.app`, `.dmg` e Homebrew). Android, iOS e Android TV ainda não têm build nesta
área. O root Linux é a fase 7 do monorepo. Veja [docs/status.md](docs/status.md).

## Stack

- Vite 8 e Svelte 5 com runes, sem SvelteKit e sem SSR.
- `svelte-spa-router` 5.1.1 com roteamento por hash.
- Tauri 2 com CSP declarada e capabilities por comando.
- CSS puro com tokens gerados pelo `design/`. Sem Tailwind.

## Comandos

Na raiz do monorepo:

```bash
cargo fmt --all --check
cargo clippy -p talune-client --all-targets -- -D warnings
cargo test -p talune-client
cargo build --release -p talune-client --features custom-protocol
```

Na área do cliente:

```bash
npm ci
npm run check
npm run test
npm run build
npm run lint:css
npx tauri dev
```

O Linux exige as libs Tauri (`webkit2gtk-4.1`, GTK 3, libsoup 3, librsvg e
appindicator). O `engine/` Linux já tem root, servidor Unix socket e o shell Linux conecta
pelo `UnixConnector`; o empacotamento ainda é a fase 7. No Windows/macOS o
gate é nativo.

## Docs

- [AGENTS.md](AGENTS.md): regras da área.
- [docs/status.md](docs/status.md): estado real.
- [docs/route.md](docs/route.md): rota e armadilhas.
- [docs/github.md](docs/github.md): secrets, canais e release.
- [docs/distribuicao.md](docs/distribuicao.md) e
  [docs/distribuicao-macos.md](docs/distribuicao-macos.md): empacotamento.
