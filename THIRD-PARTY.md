# Licenças de terceiros e proveniência

Auditoria do que entra — e do que deliberadamente não entra — neste repo.
Regra do projeto: **nenhuma dependência ou código copiado com licença
não-permissiva nova sem registro aqui e decisão explícita.**

## Dependências já presentes (manter como estão)

| Dependência | Licença | Nota |
|---|---|---|
| `gpui-kit`, `gpui-component` | Apache-2.0 | Manifestos publicados no crates.io. |
| `gpui-pre` (0.3.14), `gpui-fast-wgpu` (0.1.19), `gpui-pre-wgpu` (0.3.14) — **vendorados em `vendor/` via `[patch.crates-io]`** | Apache-2.0 | Cópias locais das mesmas versões do crates.io, patcheadas para adicionar backdrop blur (primitivo `Backdrop` + passe de blur no renderer wgpu). Desenho inspirado no fork [sonorahq/gpui](https://github.com/sonorahq/gpui) (Apache-2.0); implementação própria para esta stack. Detalhes em `vendor/README.local.md`. |
| `gpui-tray` (=0.3.0, features `gpui-kit` + `menu-state`) — bandeja do sistema (P21) | Apache-2.0 | Backend `gpui-kit` = `gpui-pre` 0.3.4, resolvido para o vendorizado 0.3.14 pelo `[patch.crates-io]` (mesma linha semver; spike `cargo check` passou no x86_64-linux). Sem fork. |
| `symphonia` | MPL-2.0 | Copyleft fraco em nível de arquivo; já estava na árvore. |
| `rusty_aac`, `quick-xml`, `alsa` | Apache-2.0 / MIT | Já na árvore, ver comentários no `Cargo.toml`. |
| `image`, `reqwest`, `tokio`, `serde`, demais | MIT/Apache-2.0 ou Unlicense | Árvore atual do lock. |
| `winresource` (0.1, só `[build-dependencies]` de `talune-app`) | MIT | Embute `packaging/windows/talune.ico` no executável Windows via `windres`; o build script só age quando `CARGO_CFG_TARGET_OS == "windows"`. Não entra no binário. |

## Código portado para dentro deste repo

| Origem | O quê | Base |
|---|---|---|
| TidalGPUI (`source/crates/app/src/shell/now_playing/video_cover.rs`) | Padrão do decoder de capas animadas (`video_cover.rs` neste repo): demux MP4→Annex B, agrupamento por access unit, tira de `RenderImage` com teto de quadros | Projeto do mesmo autor (Velora Audio), sem arquivo de LICENSE próprio; reimplementação adaptada às APIs locais (`talune-engine`, `talune-model`), com este registro de proveniência. |
| talune-ui-bkp (Svelte, origem talune-client @ 6cf062a, FSL-1.1-ALv2) | Layout/estrutura da sidebar e das telas reapropriados em Rust/GPUI | Reimplementação de layout pelo mesmo projeto; nenhum código Svelte copiado. A FSL não rege o código Rust resultante, mas a proveniência fica registrada. |

## Analisado, mas NÃO incorporado

| Origem | Licença | Motivo |
|---|---|---|
| high-tide | GPL-3.0 | Nenhum código copiado; só padrões de arquitetura referenciados nas análises. |
| gpui_video (labs) | Apache-2.0 | Licença permissiva, mas incompatível de stack (exige bite-gpui) — não adotado neste core. |
| hot-ui (labs) | MIT OR Apache-2.0 | Não adotado ainda (spike pendente); nenhum código incorporado. |
| clay (labs) | Apache-2.0 | Não adotado como framework; a técnica de `sync_all` no save de settings foi reimplementada de forma independente. |
