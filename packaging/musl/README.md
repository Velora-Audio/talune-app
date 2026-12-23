# musl / estático (P30)

Target: `x86_64-unknown-linux-musl` (`rustup target add` + musl-tools).
Comando mínimo de validação — PASS em 2026-12-22 (toolchain 1.98.0):

```sh
PKG_CONFIG_ALLOW_CROSS=1 nix develop --command \
  rustup run 1.98.0 cargo check -p talune-app --target x86_64-unknown-linux-musl
```

(`rustup run` porque o cargo do devShell Nix não enxerga os targets do
rustup; `PKG_CONFIG_ALLOW_CROSS=1` porque as build scripts das sys-crates
— fontconfig, alsa — só precisam emitir os links no `check`, sem linkar.)

Binário estático onde viável (`file dist/talune-x86_64-musl` deve dizer
"statically linked"); `scripts/check-matrix.sh` cobra isso quando o
artefato existe. O link final estático ainda não foi validado (exige
sysroot musl com libasound/libfontconfig compiladas para musl).

Limites conhecidos:

- `alsa` (backend Linux de `audio-out`): liga contra a libasound do
  sistema — o `cargo check` musl falha se o sysroot musl não tiver a
  libasound compilada para musl. Alternativas: compilar libasound para
  musl, ou um build musl sem o backend ALSA (task separada — NÃO mexer
  em código do app neste run).
- `keyring`/`zbus` (Secret Service via D-Bus): dependem de socket do
  sistema; funcionam no runtime, mas o teste de integração que fala com
  o daemon não roda no build estático isolado.
- `rusqlite` com feature `bundled`: compila o SQLite junto, ok no musl.
- `reqwest` com `rustls-tls-native-roots`: TLS em Rust puro, ok no musl.

Se o `cargo check` musl falhar em crates de áudio/segredo, o binário
estático fica pendente da task separada de `cfg`; o tarball glibc
(`scripts/build-tarball.sh`) continua sendo o artefato Linux principal.
