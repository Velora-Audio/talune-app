# Windows (P30)

Cross: `x86_64-pc-windows-gnu` via `scripts/build-windows.sh`, que gera
`dist/talune-<ver>-x86_64-windows-portable.zip` (exe + THIRD-PARTY.md +
CHANGELOG.md). Pré-requisitos: `rustup target add x86_64-pc-windows-gnu`
e mingw-w64 no PATH.

Instalador NSIS: não incluído neste run — o zip portable cobre a
distribuição; um `.nsi` mínimo (atalho + desinstalador) fica para o run
de release com máquina Windows para testar o instalador gerado.

Validação (2026-12-22): `cargo check -p talune-app --target
x86_64-pc-windows-gnu` compila até a build script vendorizada de
`gpui-pre`, que exige `windres` do mingw-w64 (`embed_resource`, para o
manifesto Windows) — ausente neste ambiente. Com mingw-w64 no PATH, o
`scripts/build-windows.sh` deve passar; sem ele, o cross Windows fica
como documentado, não verificado.
