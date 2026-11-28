# Main com teto igual ao TIDAL/TidalFast

Data: 2026-11-07. Branch: `develop` (working tree, sem commit).
Sem mudança de wire. Código: `src/styles/tokens.css`,
`src/styles/tokens.lock` (via `npm run sync:tokens` da fonte
`talune-design/generated`). Decisão de produto no
`talune-design`: `size.contentMax` 1440→1500 e `size.queuePanel`
360→350.

## 1. Objetivo

A coluna de conteúdo passa a ter o mesmo teto do TIDAL oficial
(`--pageWidth: 1500px`) e do TidalFast (`COLUMN_WIDTH` de settings à
parte): `93.75rem` no `.rota` da Home e nas zonas do `PlayerBar`.
O painel de fila passa a valer `21.875rem` (350px, igual ao
`--playQueueWidth` do TIDAL e ao `QUEUE_WRAPPER_WIDTH` do TidalFast),
ainda sem consumidor: a fila segue rota placeholder até a fatia da
fila na Fase 4.

## 2. Decisões

1. Token primeiro no `talune-design`, consumo por variável no cliente.
   Nenhum literal novo no `<style>`; a fórmula estrutural (teto
   centralizado, `main` em largura total com a rolagem na borda)
   continua a mesma, só muda o valor.
2. A subtração da fila (`main −= 350`, empurrando para o lado sem
   overlay, como no TIDAL) chega com a fatia da fila, que detém o
   estado de aberta/fechada. Sem estado, sem termo na conta.
3. Janela mantida (`1280×800`, mínima `960×640`): estreitar o mínimo
   para `760×520` exige o token de breakpoint da barra
   (`docs/route.md`, "esconder volume e selo em barra estreita").
4. `Settings.svelte` mantém `40rem` até a fatia de settings; largura
   de coluna de settings vira token do design nessa fatia.
5. O sync puxou um drift de `fonts.css` (`@font-face` Geist vindo do
   `generated` do design, fora da linha principal). Revertido para
   manter o diff só nos tamanhos; o `tokens.lock` registra o hash
   correspondente ao arquivo em disco. O sync de fontes é pendência
   do passo 4 de `docs/route.md`.

## 3. Testes

- `npm run check`: 0 erros, 0 avisos.
- `npm run test`: 50 arquivos, 484 testes, todos verdes (asserts por
  variável, nenhum valor literal quebrado).
- `npm run build`: `dist/` gerado.
- Valores conferidos no CSS sincronizado: `--tl-size-content-max:
  93.75rem`, `--tl-size-queue-panel: 21.875rem`.
- `.svelte` intocado: `lint:css` dispensado por `AGENTS.md` §8.
