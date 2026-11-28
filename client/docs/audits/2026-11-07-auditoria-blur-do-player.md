# Auditoria — o blur do player: efeito parcial e degradação em raios grandes

**Data:** 2026-11-07 · **Escopo:** auditoria (sem correção) · **Branch:** `feat/efeitos-nativos-janela`
**Pergunta aberta da sessão:** "o blur só acontece no centro da barra e, com 10rem, some — vem do Svelte ou do Tauri?"

## Resposta em uma linha

**Nem Svelte, nem Tauri, nem o CSS do produto.** O comportamento é da engine de
renderização (Blink/Chromium do WebView2): o `backdrop-filter` amostra só a
página (não o material nativo da janela) e degrada visivelmente em raios grandes sobre fundo
escuro. Comprovado por sondas em HTML puro rodando na **mesma engine** do
runtime da app.

## Pipeline — da fonte ao pixel

| Camada | O que faz com o `backdrop-filter` | Evidência |
| --- | --- | --- |
| **Fonte** | `.tocador[data-efeito='windows']` em `src/components/player/PlayerBar.svelte` (≈ L152): blur + tinte + `background-clip` | arquivo; diff da tree |
| **Svelte 5** | Compila 1:1; só adiciona a classe de escopo | compilação com `svelte/compiler`: CSS emitido mantém as linhas exatas (`-webkit-backdrop-filter`, `backdrop-filter`, `color-mix 80%`) com `.svelte-adlhoe` (o hash muda por conteúdo; no devtools da sessão aparecia `.svelte-21spz4`) |
| **Vite (dev)** | Injeta `<style>` no head; ordem global = `@layer tokens, base, utilities` (`src/styles/index.css`) + estilo de componente **sem layer** → componente vence por desenho; `main.ts` monta depois de `plataforma.carregar()`, então `data-efeito` já existe no primeiro paint. Build: `target chrome105` (sem transformação semântica de CSS) | `vite.config.ts`, `main.ts`, `index.css` |
| **DOM do app** | Nenhum ancestral de `.tocador` cria *backdrop root* (sem `filter()`, `opacity < 1`, `mix-blend`, `will-change`, `contain: paint`, `transform`, `clip-path` em `App.svelte`, `.casca`, `.reprodutor`, `BarraNav`). `.reprodutor` tem `position: sticky` + `z-index` — cria *stacking context*, **não** restringe a amostragem | varredura `grep` em `src` |
| **Tauri 2 (janela)** | `tauri.conf.json`: `transparent: true`; `lib.rs` aplica `set_effects(MicaDark)` → `DwmSetWindowAttribute(DWMWA_SYSTEMBACKDROP_TYPE)` — API oficial do Win11. A página é composta **sobre** o material nativo. **`backdrop-filter` amostra apenas pixels da página**: o Mica nativo não é borrável pelo CSS — regiões da barra sem conteúdo pintado atrás mostram o material nativo constante, qualquer que seja o raio | `src-tauri/tauri.conf.json`, `src-tauri/src/lib.rs` |
| **Chromium/WebView2** | A engine produz os dois fenômenos observados (abaixo), reproduzidos em HTML puro | sondas no lab |

**Versões comprovadas iguais:** Edge headless (usada nas sondas) = WebView2
runtime evergreen = **157.0.4341.42**. As sondas representam fielmente a app.

## Fenômeno 1 — "blur só no centro"

- A barra borra **toda** a sua caixa; o recorte percebido é o *limite do
  conteúdo pintado atrás de cada trecho* (capas no meio; trilho/voids escuros
  nos flancos).
- Sondas: `labs/TAURI-SVELTE-LABS/UI-MOCKS/player-probe.html` + PNGs
  `probe-acrilico-parede-curta.png` (parede curta → "corte" reproduzido exatamente
  como no screenshot) e `probe-acrilico-parede-cheia.png` (parede de borda a
  borda → smear até as bordas, sem recorte).
- Na composição nativa, atrás dos flancos fica o **Mica** (fora da página) —
  constante e sem borrão possível.

## Fenômeno 2 — "10rem ainda sem blur; 28px da sonda é muito mais forte que 24px"

- Escada de raio com tinte constante (`player-probe-6.html`, PNG `probe6.png`),
  engine 157: **24px forte · 48px fraco · 96/128/160px flat, "sem blur"**.
- Explicação técnica: a implementação de blur grande do Chromium **pré-reduz a
  textura do fundo** (downscale antes do desfoque); em fundo escuro a energia de
  cor dispersa e some. Raio alto não é "mais blur" — é blur mais degradado.
- Escada de tinte a raio fixo 28px (`player-probe-7.html`, `probe7.png`): tinte
  **80% (estado atual da app) ≈ flat**; **55% (a mock do usuário) vivo**; 40%
  vívido; saturate ± irrelevante nessa faixa.
- Moral da história medida: **o canal de transmissão (alpha da tinte) domina a percepção**
  (80% passa 20% da luz; 55% passa 45%); **raio grande só faz pior** sobre fundo
  escuro; o "28px mais forte" da referência era mais forte pelo tinte 55% da
  mock, não pelos 4px de raio.

## Território de cada camada (o que pode mudar o efeito)

- **Tauri**: efeito nativo por **janela** (Mica/LiquidGlass via API oficial);
  transparência limpa de composição; **não** expõe material por componente.
- **Svelte/Vite**: escopamento e injeção; sem interferência de filtro.
- **CSS de produto**: os knobs reais — alpha da tinte (`color-mix`), raio do
  blur moderado (1.5rem chega), `background-clip`, saturação opcional.

## Sondas e provas (arquivadas)

- `labs/TAURI-SVELTE-LABS/UI-MOCKS/player-probe.html` (+ `probe-acrilico-*.png`)
- `labs/TAURI-SVELTE-LABS/UI-MOCKS/player-probe-5/6/7.html` (+ `probe4..7.png`)
- Captura da compilação Svelte 5 do `PlayerBar.svelte` (emissor fiel — sessão
  2026-11-07 17:10, hash `.svelte-adlhoe`).
