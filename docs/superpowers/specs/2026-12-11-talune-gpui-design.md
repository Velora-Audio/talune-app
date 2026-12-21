# Talune-GPUI: design

Data: 2026-12-11. Status: decisões do autor registradas; aguardando aprovação deste doc.
Destino: `/home/gusmunix/Developer/Talune-GPUI/` — o novo `talune-app`.

## Intenção

Substituir o Talune Tauri+Svelte (não roda bem no Linux) por um app Rust
nativo em GPUI, com a identidade visual do Talune (não a do TIDAL), reusando
o que já está provado: TidalGPUI (GPUI+GPUI-KIT, F0–F8), Sonora (GPUI em
produção, player de música multi-fonte) e os labs locais.

## Decisões do autor (2026-12-11)

| # | Decisão | Valor |
|---|---|---|
| D1 | Framework | GPUI + GPUI-KIT (`gpui-component`), sem Tauri/WebView |
| D2 | Pin do GPUI | gpui-kit sobre **a linha mais moderna disponível** (`gpui-pre 0.3.14` hoje, à frente do oficial `0.3.0` — ruling do autor 2026-12-11); migrar p/ oficial quando ele passar a pré |
| D3 | Ordem das fases | **3 → 1 → 2**: paridade visual (dados falsos) → fundação/spike → login + tocar |
| D4 | Git | Começar limpo em `Talune-GPUI/`; depois vincular ao repo do `talune-app` e dar push forçado substituindo tudo na branch `develop` |
| D5 | Orquestração | `/muse-code` + `/muse-orchestration`: `muse-spark-1.3-contributor` só no mais difícil em `#xhigh`; `muse-ember-1.1` no restante em `#max` (ember grátis) |
| D6 | Fora de escopo | Tauri, Android/iOS, Slint (licença exclui embedded/TV) |

## Restrição central (D2) e como ela morde

Hoje o GPUI-KIT 0.11 fixa `gpui-pre =0.3.14` (snapshots do Zed) — o próprio
`labs/GPUI-KIT/Cargo.toml` avisa que qualquer snapshot pode mudar a API.
O GPUI oficial 0.3.0 (checkout em `Velora Audio/labs/gpui`, workspace
`version = "0.3.0"`) tem estrutura modular nova: `gpui` + `gpui_platform` +
`gpui_platform_linux/macos/windows` + `gpui_renderer_wgpu`, e a entrada é
`gpui_platform::application()` (como o Sonora faz em
`crates/sonora/src/main.rs:126`, hoje sobre o fork `sonorahq/gpui@e4c177e`).

Portanto a primeira incógnita do projeto não é visual: é se
`gpui-component` compila sobre o GPUI 0.3.0 oficial. Abordagens:

| Abordagem | Troca | Veredito |
|---|---|---|
| A. Vendorizar GPUI-KIT e adaptar p/ gpui 0.3.0 | trabalho de porte no KIT, reuso total depois | **escolhida** |
| B. GPUI 0.3.0 puro + componentes próprios (molde Sonora/TidalGPUI) | sem KIT, mais código nosso, zero porte | fallback por componente que não portar |
| C. Fork do GPUI do Sonora (`sonorahq/gpui@e4c177e`) | fere D2 (não é o oficial) | rejeitada |

Se A travar, a fonte de verdade passa a ser a documentação local do 0.3.0:
`Velora Audio/labs/gpui/docs/src/` (quick-start, concepts, platforms,
reference) + `crates/gpui/examples/` (`hello_world`, `data_table`,
`list_example`, `image_gallery`, `popover`, `animation`, …) — decisão do autor.

## Fases (ordem D3)

### Fase V — Paridade visual primeiro (com gate de compilação embutido)

1. **Gate V0 (risco D2):** workspace mínimo que compila `gpui-component`
   sobre `gpui 0.3.0` oficial e abre janela no Wayland híbrido do autor
   (i9-13900H + Iris Xe + RTX 4070). Sem isso, nada visual começa.
   Quem faz: spark-1.3-contributor `#xhigh` (é o problema mais difícil).
2. Shell do Talune com dados falsos: sidebar, topbar, player bar,
   Home (trilhos), álbum (track table), now playing — traduzidos dos
   componentes Svelte (`Trilho`, `LinhaFaixa`, `PlayerBar`) usando os
   testes Vitest como contrato de comportamento.
3. Medição: `fps médio` no log, GPU escolhida (Iris Xe no Wayland;
   `ZED_DEVICE_ID` p/ 4070), critério ≥55 fps sustentado.

### Fase F — Fundação

Workspace de crates no molde do TidalGPUI (`model`, `tidal`, `library`,
`engine`, `audio-out`, `desktop-platform`, `app`), flake Nix, `check.sh`,
tokens/tema, fontes, i18n, ajustes de GPU (`DRI_PRIME`, retry, `GpuSpecs`).
Referências: `TidalGPUI/source/docs/` (gpu.md, egui-para-gpui.md,
superpowers/specs e plans F0–F8) e `TidalGPUI/sdd-arquivo/sdd/`.

### Fase P — Login + tocar

Sessão TIDAL (PKCE/device, keyring), catálogo mínimo, engine de áudio
portada do TidalGPUI/Talune (`talune-core`, `talune-audio`), ALSA/PipeWire,
MPRIS. Critério: tocar 1 música lossless ponta a ponta, como o `--play` do F2.

## Orquestração (D5)

- Orquestrador (esta sessão) escreve spec/plano/briefs, roda gates e revisa;
  agentes `muse exec` implementam — um agente = um worktree + uma branch,
  sem subagentes (`-c agents.execution_capacity=1`), modelo e esforço
  declarados em todo comando (ver `muse-orchestration`).
- Roteamento: `muse-ember-1.1 --reasoning-effort max` é o padrão (grátis);
  `muse-spark-1.3-contributor` só em `#xhigh` para: gate V0 (porte do KIT),
  revisões finais por área e impasses após 3 rodadas de fix.
- IDs conferidos em `muse exec --list-models` nesta data: existem
  `muse-spark-1.3-contributor` e `muse-ember-1.1`. Contributor mode deve ser
  declarado por run (`--contributor-mode`), nunca herdado.
- Ledger em `.superpowers/sdd/<run>/progress.md` (git-ignorado); toda decisão
  vira `Ruling: <o quê> — <por quê> — <custo se errado>`.

## Anti-objetivos

- Qualquer WebView/Tauri residual; mobile; Slint.
- Reescrever `talune-core`/`talune-audio` sem necessidade comprovada.
- Acompanhar snapshot novo do GPUI por impulso: upgrade de GPUI é decisão
  registrada, com o KIT compilando antes e depois.

## O que falta o autor aprovar

Este doc. Com `go`, o próximo passo é o plano (writing-plans) da Fase V
com o gate V0 como Task 1 — nenhum código de produto antes disso.
