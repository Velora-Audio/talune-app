# Nix

Flake do monorepo Talune. Cobre Linux (`x86_64-linux`) de ponta a ponta;
macOS tem só `devShell` parcial (limitação abaixo).

## Pré-requisitos

Nix com flakes habilitado (`experimental-features = nix-command flakes`).

## Uso

```bash
# Shell de desenvolvimento (rust estável do rust-toolchain.toml + node 22 +
# pkg-config e libs de sistema do Tauri no Linux)
nix develop

# Dentro do shell:
npm --prefix client ci
npm --prefix client run build   # gera client/dist (exigido pelo tauri-build)
cargo build -p talune-client
cargo test -p talune-protocol

# Build reproduzível do app Linux (binário + .desktop + ícones)
nix build .#talune
./result/bin/talune

# Checagem do flake (builda pacotes + roda teste do protocol no sandbox)
nix flake check
```

## O que o flake entrega

| Saída | Conteúdo |
| --- | --- |
| `devShells.default` | rust estável, node 22, pkg-config; no Linux soma webkitgtk_4_1, gtk3, libsoup_3, openssl, alsa-lib, dbus, glib, cairo, pango, gdk-pixbuf, atk, librsvg (mesmo conjunto do `shell.nix` do moldbench) |
| `packages.talune-frontend` | `npm ci` + `vite build` em `client/` via `buildNpmPackage` (hash prefetch do `package-lock.json`) |
| `packages.talune-client` | `cargo build --release -p talune-client --features custom-protocol` via crane (vendoring pelo `Cargo.lock` da raiz); o `dist/` do frontend é copiado para `client/dist` no `preBuild` porque o `tauri-build` o embute no binário |
| `packages.talune` (`default`) | binário + `talune.desktop` + ícones hicolor (32/128/256/512) + `SSL_CERT_FILE` (updater usa TLS) |
| `checks.protocol` | `cargo test -p talune-protocol` no sandbox |

## Decisões e limitações honestas

- **Caminho com espaço (`Velora Audio`).** O `nix develop` exporta
  `$out=<repo>/outputs/out` e injeta `-rpath $out/lib` no `NIX_LDFLAGS`; o
  linker do rust quebra por word splitting. O `shellHook` remove só essa
  entrada (evidência: `rust-lld: error: cannot open
  Audio/talune-app/outputs/out/lib`). Não mova o repo por causa disso.
- **Sem `tauri build --bundles deb` no sandbox.** O bundler reinvoca o cargo
  com rede e exige `dpkg-deb`/`fakeroot`; o pacote entrega o mesmo binário
  (que já embute o frontend via `tauri-build`) com `.desktop`/ícones gerados
  no nix. Empacotar `.deb` continua sendo papel do CI/release.
- **Runtime precisa de `libayatana-appindicator` (tray-icon).** Evidência:
  `ldd` acusa 0 faltantes mas o binário abortava no boot com `Failed to
  load ayatana-appindicator3 or appindicator3 dynamic library` — o
  `libappindicator-sys` carrega via `dlopen`, então o build passa sem ele
  (como no `shell.nix` do moldbench) mas a execução não. O wrapper prefixa
  `LD_LIBRARY_PATH` com ele; o devShell exporta o mesmo para rodar
  `./target/debug/...`.
- **macOS: sem build no nix.** Só `devShell` (rust + node). Build Tauri para
  macOS no nix exigiria SDK do Xcode, que não é redistribuível via nixpkgs;
  release de macOS continua no `release.yml` (runner `macos-15`).
- **`aarch64-darwin` não verificado aqui** (máquina `x86_64-linux`); o shell
  é avaliado pelo `nix flake check`, não testado de fato.
- **Windows fora do escopo do nix** (MSVC + WebView2; build no `release.yml`).
