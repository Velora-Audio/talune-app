# Mapa de posse de fundos do CSS (um fundo, um pintor)

**Data:** 2026-11-07. **Gatilho:** a sessão `feat/efeitos-nativos-janela`
evidenciou estilos conflitando por cascata três vezes na mesma família
(property `background` de superfícies de shell pintadas em dois lugares).

## 1. Regra

Para cada região de shell (`body`, `.barra`, `.reprodutor`, `.tocador`,
`.casca`), **exatamente um** arquivo pinta `background`. Os demais arquivos
não declaram a propriedade — nem em override, nem em fallback, nem como
themed default próprio. O pintor anota a posse em comentário no próprio CSS
(exemplos: `BarraTitulo.svelte`, `PlayerBar.svelte`).

Por que posse exclusiva e não `@layer` dentro do componente: o `@layer` do
`modern-css` decide a guerra quando vários arquivos concorrem pelo mesmo
valor em pelo mesmo elemento; aqui a intenção não é vencer a guerra, é não
haver guerra. O `talune-css` do cliente mantém o `<style>` scoped do
componente fora de `@layer` e vencedor por desenho, então uma camada nova
não mudaria esse desenho. Pintores exclusivos eliminam o conflito na origem,
sem introduzir a camada que a skill do repo não pede.

## 2. Mapa vigente (contratado no gate)

| Região | Fundo | Pintor único | Contrato |
| --- | --- | --- | --- |
| `body` | `--tl-color-background` | `base.css` | `base.test.ts` |
| `body` sob material | `transparent` | `base.css` (`html[data-material] body`) | idem |
| `.barra` (título) | `--tl-color-background` | `base.css` | `barraTitulo.test.ts` (tripwire: a regra `.barra` do componente não contém `background`) |
| `.barra` sob material | `transparent` | `base.css` (`html[data-material] .barra`) | idem |
| `.reprodutor[data-variante='compacta']` | `--tl-color-surface` | `base.css` | `base.test.ts`; `App.svelte` não declara fundo nenhum |
| `.tocador` na variante compacta | nenhum | o fundo chega do wrapper pintado pelo `base.css`; o card não declara fundo | `PlayerBar.test.ts` |
| `.tocador[data-variante='completa']` (pill) | `color-mix(surface 88%, background)` | `PlayerBar.svelte` (superfície flutuante própria sobre o conteúdo, sólida em todos os alvos) | idem |
| `.casca` | nenhum | ninguém pinta | — |

Sob `data-material` (efeitos ligados): **só** `body` e `.barra` abrem para o
material nativo (Mica/LiquidGlass). Player e pill nunca são translúcidos.

## 3. Conflitos da sessão (arqueologia registrada)

| Caso | Sintoma | Causa | Resolução |
| --- | --- | --- | --- |
| Barra preta com Mica ativo | barra de título opaca: `background` incondicional no componente vencia o gate global de material | pintor duplicado | fundo da `.barra` retirado do componente; posse no `base.css` + tripwire |
| `.reprodutor[compacta]` | fundo declarado em `base.css` **e** em `App.svelte`, com teste engessando o lugar errado | pintor duplicado | removido do componente; `base.test.ts` travou a posse |
| Acrílico do tocador | fundo do card com tinte, blur e ruído espalhados por três formas de seletor (base, media e variante) | pintor instável | limpo; o card compacto não pinta fundo; posse do wrapper documentada |

## 4. Como estender a regra

1. Região de shell nova: ajuste esta tabela antes de escrever o CSS.
2. Fundo novo em componente de conteúdo (cards, listas, controles): livre,
   desde que o seletor não atinja região registrada na tabela.
3. Se uma decisão futura exigir que um componente reescreva o fundo de uma
   região de shell, a troca de posse passa por atualizar esta documentação e
   um ADR (mudança de comportamento) — nunca silenciosamente.
