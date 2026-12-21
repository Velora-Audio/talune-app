# Variante merged — notas

Data: 2026-11-05. Pasta: `labs/TAURI-SVELTE-LABS/UI-MOCKS/variante-merged/`.
Refs originais intactas. Nada aqui vai para produto.

## 1. Platô encontrado

`tokens.css` idêntico nas 3 (168 linhas, 6112 bytes).
Núcleo comum: accent `#33FFEE`, background `#000`, surface `#18181B`,
text `#FFF` / `#AFAFB6` / `#787887`, quality lossless ciano + hi-res/master
dourado `#FFD432`, danger `#FF5A5F`. Space, radius, motion, elevation, size,
z, opacity iguais.

`fonts.css` quase idêntico. B/C têm 1 linha a mais que A:
`--tl-type-label-transform: uppercase`. Merged usa versão B (completa).

Padrão de uso comum nas 3: tudo em `@layer`, um `@scope` por componente,
`color-mix(in oklab)` para derivados, props lógicas, `display` de dois
valores, `clamp()` com termo `rem`, movimento só em
`prefers-reduced-motion: no-preference`.

## 2. O que cada variante deu

- A (110/52/34 KB): fila como centro, origem nomeada pelo escopo, segmento
  Mais tocadas/Tudo, CTA com contagem, derivados `velo-*`, sem JS.
- B (182/103/77 KB): melhores insights. Semente + pivô visíveis, ordem
  original guardada, botão Ver ordem do disco, biblioteca com 10 grupos +
  visões salvas, busca 2 escopos, folha Embaralhar o quê?, TV completa
  (foco 0.3cqi, zona 4.5%/3%, busca sem teclado, pareamento com countdown).
- C (76/43/35 KB): mais enxuta, 25 scopes, semântica limpa, halo de foco,
  `oklch(from)` nas capas.

## 3. Decisões da entrevista

- Nomes: padrão A em PT (`tl-trilho`, `tl-fila`). Porte Svelte renomeia.
- Shuffle: semente visível (B). Semente + pivô na fila e player bar.
- CTA biblioteca: completo (B). Contagem do recorte + folha 3 opções +
  toggle manter faixa atual.
- TV: base B.
- Gerar merged: sim, base B + `comum.css`.

## 4. Arquivos

| Arquivo | Origem |
| --- | --- |
| `tokens.css` | cópia B (= A = C) |
| `fonts.css` | cópia B (completa) |
| `comum.css` | novo: `velo-*` de A + fundos rail/painel/fila de B §8 + halo/hover de C |
| `desktop.html` | cópia B + link `comum.css` |
| `mobile.html` | cópia B + link `comum.css` |
| `tv.html` | cópia B + link `comum.css` |

## 5. Mapa EN → PT (porte Svelte)

| B (EN, no HTML) | PT (A, alvo Svelte) |
| --- | --- |
| `.rail` | `.tl-trilho` |
| `.sidebar-item` / `.playlist-row` | `.tl-item-lateral` / `.tl-linha-colecao` |
| `.topbar` | `.tl-barra-topo` |
| `.search-field` | `.tl-campo-busca` |
| `.icon-button` / `.button` | `.tl-botao-icone` / `.tl-botao` |
| `.quality-badge` | `.tl-selo-qualidade` |
| `.hero` / `.cover` | `.tl-heroi` / `.tl-capa` |
| `.track-row` / `.track-head` | `.tl-faixa` / `.tl-cabecalho-tabela` |
| `.queue` / `.queue-item` | `.tl-fila` / `.tl-fila-item` |
| `.player-bar` | `.tl-tocador` |
| `.shuffle-deck` / `.shuffle-card` | `.tl-folha-embaralhar` / `.tl-cartao-embaralhar` |
| `.album-card` / `.card-grid` | `.tl-cartao` / `.tl-grade-cartoes` |
| `.empty-state` | `.tl-vazio` |
| `.filters-panel` / `.sort-menu` | `.tl-barra-filtros` / `.tl-menu-ordem` |
| `.artist-hero` | `.tl-heroi-artista` |
| `.context-menu` / `.dialog` / `.toast` | `.tl-menu` / `.tl-dialogo` / `.tl-toast` |

HTMLs merged ainda usam nomes EN de B. Rename PT acontece no porte para
`.svelte`, um `@scope` por componente, sem rename cego por script.

## 7. Voto das alternativas (pendente)

- Capas: tudo mantido. A (6 planas), B (4 gradientes), C (8 oklch) lado a lado
  na vitrine. Sem vencedor declarado.
- Tipo: recomendação B fluida (`fs-/m-/t-/pad-` com `cqi`, cai no token nos
  limites). Vitrine mostra B ao lado do token puro.
- Foco e fundos: ambos mantidos. A (offset 2px + fundo 55%) e B (foco TV
  0.3cqi + rail 62% / painel 44% / fila 42%) lado a lado na vitrine.

## 6. Backlog porte

1. Renomear scopes para PT segundo mapa §5.
2. Trocar fundos locais por `var(--tl-velo-*)` e `var(--tl-rail-fundo)`.
3. Trazer de A: segmento artista Mais tocadas/Tudo + linha origem expandida.
4. Manter de B: semente/pivô, CTA com contagem, folha escopo, TV completa.
5. Validar: sem hex no autoral, `clamp()` com `rem`, foco visível, sem overflow.
