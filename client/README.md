# Talune Client

Cliente do Talune: Svelte 5 com runes sobre Vite, empacotado em Tauri 2. O
WebView é o do sistema em todos os alvos.

Este repositório contém shell, UI e, no futuro, o áudio nativo de mobile. Não
contém catálogo, auth, fila, decode nem contrato: esses vivem em `talune-core` e
`talune-protocol`. O áudio de sistema operacional de desktop vive em
`talune-audio`.

## Estado

Fase 3 do programa 0.1: scaffold. As sete rotas existem e estão vazias. Não há
conexão com o core e nenhum dado de domínio é simulado. Veja
[docs/status.md](docs/status.md).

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

### Build macOS

```bash
chmod +x scripts/build-mac.sh
./scripts/build-mac.sh
```

Gera `.app`, `.dmg` e o cask em `dist/homebrew/talune.rb`. Requer macOS com
Xcode Command Line Tools. Passo a passo, CI e Homebrew em
[docs/distribuicao-macos.md](docs/distribuicao-macos.md).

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
