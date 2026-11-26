---
name: talune-css
description: Regras de CSS do cliente Talune. Use ao criar, revisar ou refatorar estilo global, token, componente Svelte ou layout. Cobre camadas, nomenclatura de token e de classe em português, CSS scoped do Svelte 5, @scope para conteúdo projetado, utilitários mínimos e os ajustes do modern-css para este produto.
---

# CSS do Talune

## 1. Escopo

Esta skill vale para `talune-client`: Svelte 5 com runes, Vite e Tauri 2, CSS
vanilla, sem Tailwind, sem CSS-in-JS e sem SSR.

Ela não substitui o `talune-design`. Cor, tipografia, espaço, raio, movimento,
elevação, tamanho, camada e opacidade nascem em
`talune-design/tokens/talune.tokens.json`. O cliente consome o artefato gerado e
não declara paleta própria.

## 2. Fonte e arquivos

```
src/styles/
  index.css      ordem das camadas e import único
  tokens.css     gerado pelo talune-design; não editar
  fonts.css      gerado pelo talune-design; não editar
  tokens.lock    hash dos artefatos gerados
  theme.css      tokens semânticos derivados no cliente
  base.css       reset e padrões de elemento
  utilities.css  utilitários globais mínimos
```

- `tokens.css`, `fonts.css` e `tokens.lock` vêm de `npm run sync:tokens`.
- `theme.css`, `base.css` e `utilities.css` são escritos à mão.
- As regras desta skill valem para o CSS autoral. `tokens.css` e `fonts.css`
  são artefatos gerados e estão isentos: eles declaram literal de cor, `rem`,
  `px` e nome próprio do design por definição, e ninguém os corrige aqui. Se um
  valor gerado está errado, o pedido é ao `talune-design`.
- `main.ts` importa `./styles/index.css` uma vez.
- Componente não importa CSS global. O estilo do componente fica no `<style>`
  do próprio `.svelte`.
- Não criar pasta de tema, reset ou utilitário paralela.

## 3. Camadas

A ordem global é declarada em `index.css`:

```css
@layer tokens, base, utilities;
```

- `tokens`: primitivos do design e derivados do `theme.css`.
- `base`: reset e padrões de elemento.
- `utilities`: classes globais poucas e reutilizáveis.
- Componente Svelte não entra em `@layer`. O `<style>` scoped é sem camada e
  vence o CSS global por desenho.
- Só criar a camada `components` quando existir CSS global de componente que
  não possa viver no `.svelte`. Não é o caso hoje.

## 4. Nomenclatura de token

### 4.1 Primitivo do design

O token canônico do produto usa `--tl-<categoria>-<papel>`:

```css
var(--tl-color-surface)
var(--tl-space-md)
var(--tl-radius-lg)
var(--tl-type-body-size)
var(--tl-motion-base)
```

Categorias: `color`, `space`, `radius`, `type`, `font`, `motion`, `elevation`,
`size`, `z`, `opacity`.

Não renomear token do `talune-design` no cliente. Não criar cópia local com
outro nome. Se falta um valor, o pedido é ao design.

### 4.2 Derivado do cliente

O `theme.css` cria só o que é função semântica recorrente, sempre a partir de
token existente, e só quando já existe consumidor no repositório.

Hoje o `theme.css` tem dois derivados, ambos com consumidor:

```css
var(--tl-size-focus-offset) /* base.css, :focus-visible */
var(--tl-size-hairline)     /* utilities.css e borda do shell */
```

Os nomes de cor derivada do porte — `surface-sunken`, `line-subtle`,
`focus-halo`, `art-1` — servem de padrão de nome, não de token existente. Cada
um entra quando a tela que o consome entrar, não antes.

Regras:

1. Nome segue `--tl-<categoria>-<papel>[-<qualificador>]`.
2. O papel é semântico, não visual: `surface-panel`, não `cinza-2`.
3. Estado usa sufixo: `-hover`, `-pressed`, `-selected`, `-disabled`,
   `-focus`.
4. Não usar nome de variante, agente ou mock: `--tl-velo-*`, `--alt-b-*`,
   `--tl-rail-fundo` e `--tl-painel-fundo` estão proibidos.
5. Não usar nome de componente em token global, nem em português nem em
   inglês. `--tl-faixa-*`, `--tl-tocador-*`, `--tl-color-surface-rail` e
   `--tl-color-surface-list` nomeiam componente: só valem como custom property
   local do componente, se ele precisar expor API de estilo.
6. Não criar alias de alias. Um derivado referencia primitivo, não outro
   derivado, salvo quando o encadeamento for necessário para tema.
7. Não criar dois nomes para o mesmo valor nem dois nomes indistinguíveis a
   olho. Mistura de 44% e 42% sobre a mesma base é um papel só. Se dois papéis
   podem divergir, separe; se nunca vão divergir, use um só.
8. Derivado só entra no `theme.css` quando serve dois ou mais componentes que
   existem agora. Sem consumidor, não entra; se o consumidor sai, o derivado
   sai junto. Uso único fica no `<style>` do componente com `color-mix()` sobre
   token.
9. Número é permitido só em série sem papel semântico, como uma futura
   `--tl-color-art-1` a `--tl-color-art-6` para capa sem arte.
10. Não criar escala paralela de espaço, raio, tipo ou movimento. Use a escala
    do design.

### 4.3 Valor literal

Proibido no cliente:

- `#hex`, `rgb()`, `hsl()` e `oklch()` como valor autoral;
- `px`, `rem` e `em` para espaço, raio, tamanho, borda ou tipografia;
- duração e curva de movimento fora de token.

Permitido:

- `0`, `100%`, `50%`, `auto`, `1fr`, `min-content`, `max-content`,
  `fit-content`;
- `dvh`/`svh` para viewport, `lh` para caixa de texto, `ch` para medida de
  leitura;
- `color-mix(in oklab, var(--token), ...)` para derivar de token;
- `calc()` sobre token.

`1px` de borda ou de utilitário de acessibilidade vem de
`--tl-size-hairline`, não do literal.

Exceção única e sancionada: o próprio `--tl-size-hairline: 1px` em
`theme.css`, primitivo de borda que mora no cliente até o design entregar
o token (seção 13). Nenhum outro literal entra.

## 5. Nomenclatura de classe

- Classe de componente é em português, kebab-case, curta e sem prefixo. O
  `<style>` do Svelte já isola: `.trilho`, `.botao-icone`, `.linha-faixa`,
  `.tocador`, `.fila`.
- Classe global e utilitário usam `.tl-`: `.tl-visualmente-oculto`.
- Não usar nome genérico de IA: `.container`, `.wrapper`, `.card`, `.section`,
  `.content`. Use o substantivo do domínio.
- BEM (`__`, `--`) é opcional. Use quando o bloco tiver muitas partes e o nome
  continuar legível; não converta todo componente em BEM por cerimônia.
- Estado prefere seletor nativo ou atributo: `:disabled`, `:focus-visible`,
  `[aria-current]`, `[data-estado]`. Evite classe `.ativo` quando o estado já
  existe no DOM.
- Conteúdo projetado pertence ao pai. O filho não estiliza classe do slot sem
  contrato explícito.

Mapa de nomes herdado do porte:

| Mock em inglês | Classe no Svelte |
| --- | --- |
| `.rail` | `.trilho` |
| `.topbar` | `.barra-topo` |
| `.search-field` | `.campo-busca` |
| `.icon-button` | `.botao-icone` |
| `.quality-badge` | `.selo-qualidade` |
| `.hero` | `.heroi` |
| `.cover` | `.capa` |
| `.track-row` | `.faixa` |
| `.queue` | `.fila` |
| `.player-bar` | `.tocador` |
| `.album-card` | `.cartao` |
| `.empty-state` | `.vazio` |
| `.context-menu` | `.menu` |
| `.dialog` | `.dialogo` |
| `.toast` | `.toast` |

## 6. Svelte 5

- Use `<style>` no `.svelte`. O compilador adiciona o escopo; não recrie
  isolamento com `@scope`.
- Estilo de componente fica junto do markup. Estilo compartilhado de verdade
  vira token, utilitário ou componente, não folha global solta.
- Para o pai ajustar o filho, passe custom property:

```svelte
<Filho --tl-faixa-cor="var(--tl-color-text-secondary)" />
```

- `:global()` é escape hatch para biblioteca de terceiro ou conteúdo
  realmente global. Não usar para "resolver" escopo.
- `style:--prop={valor}` leva valor de rune para o CSS.
- Use `class` com array ou objeto, não a diretiva `class:`.
- Use `onclick`, não `on:click`.
- Use `{#snippet}` e `{@render}`, não `<slot>`.
- Use `$props()`, `$state()`, `$derived()` e `$effect()` só quando necessário.
  `$effect` não calcula valor derivado.
- `each` com chave estável.
- Não usar store por padrão; use rune, contexto ou classe com `$state`.

## 7. `@scope`

`@scope` não é obrigatório em componente Svelte. O `<style>` scoped já resolve
o caso comum.

Use `@scope` só quando o componente projeta conteúdo que não é dele:

```css
@scope (.bloco) to (.limite) {
  :scope {
    display: grid;
  }

  h2 {
    font-size: var(--tl-type-heading-size);
  }
}
```

Regras:

1. Sempre com limite quando houver slot, snippet, conteúdo de usuário ou
   componente embutido.
2. `:scope` estiliza a raiz; seletor descendente estiliza conteúdo projetado.
3. Não usar `@scope` para isolar markup próprio. Isso duplica o trabalho do
   compilador.
4. Não usar `@scope` global em `base.css` ou `theme.css`.
5. Se o conteúdo projetado precisa de estilo, prefira contrato de classe
   documentado ou custom property. `@scope` é para o caso em que o pai precisa
   alcançar o que o filho renderiza.

## 8. Modern CSS com três ajustes

O `modern-css` é diretriz de escrita, não lei cega. Vale:

- `@layer` para todo CSS global.
- Propriedades lógicas: `padding-inline`, `inset-block-start`,
  `inline-size`, `text-align: start`.
- Aninhamento com `&` para estado e combinador implícito para descendente.
- Sintaxe de intervalo em media/container query, sem faixas sobrepostas.
  Arquivos gerados (`tokens.css`, `fonts.css`) estão isentos; o pedido de
  sintaxe vai ao `talune-design` (seção 13).
- `clamp()` com termo em `rem` para tipo fluido.
- `text-wrap: balance` em título e `pretty` no corpo.
- `oklch()` para cor nova. No cliente, cor nova só entra pelo design.
- `light-dark()` só quando existir tema claro. Hoje o produto é escuro.
- `color-mix(in oklab, ...)` para derivar de token.
- Movimento grande dentro de `prefers-reduced-motion: no-preference`.
- `field-sizing: content` em `textarea` quando o campo precisar crescer.

Ajustes do Talune:

1. **Sem `@scope` obrigatório em SFC.** O escopo do compilador basta. `@scope`
   só para conteúdo projetado, conforme a seção 7.
2. **`cqi` com critério.** `cqi` só dentro de componente que declara
   `container-type: inline-size` ou `container: <nome> / inline-size`. Sem
   container, o valor cai no viewport e engana. Não colocar `container-type`
   em `:root` ou `body`. Tipo fluido global usa o `clamp()` do design, com
   `vw`, ou token fixo.
3. **`display` de dois valores é opcional.** Use `display: block flex` ou
   `display: inline grid` quando deixar a caixa mais clara. Não é regra de
   lint e não justifica reescrever componente que já lê bem.

## 9. O que entra de cada skill instalada

### `svelte`

Entra: Svelte 5 com runes, componente coeso, `<style>` scoped, TS, HTML
semântico, acessibilidade.

Não entra: SvelteKit, SSR, SSG, `load`, form action, Paraglide, Tailwind,
Lighthouse como gate deste repo.

### `svelte-core-bestpractices`

Entra: `$state` só para estado reativo, `$derived` para cálculo, `$effect` como
escape hatch, `$props`, evento como atributo, snippet, `each` com chave,
`style:` para custom property, `<style>` scoped, `:global` como exceção,
contexto em vez de módulo global.

Não entra: Svelte assíncrono experimental, SSR/hydratable, `createSubscriber`
sem caso real.

### `svelte-code-writer`

Entra: consultar documentação oficial e rodar o autofixer ao criar ou revisar
`.svelte`. Não é ferramenta de CSS; use para validar markup e runes.

### `svelte5-best-practices`

Entra: runes, snippet no lugar de slot, callback prop no lugar de
`createEventDispatcher`, prop tipada, `$bindable`.

Não entra: SvelteKit, `load`, SSR, migração de store sem caso real.

### `modern-css`

Entra: camadas, propriedades lógicas, aninhamento, intervalo, `clamp()` com
`rem`, `text-wrap`, `oklch`, `light-dark`, `color-mix`, movimento opt-in.

Não entra sem ajuste: `@scope` obrigatório, `cqi` em todo lugar, `display` de
dois valores como regra.

### `modern-web-guidance`

Entra: consultar a guia da plataforma antes de implementar diálogo, popover,
formulário, tabela, cor, acessibilidade ou performance. A resposta é vanilla;
adapte ao Svelte sem trocar o recurso moderno por padrão antigo.

Não entra: tratar a guia como dependência de runtime ou copiar fallback que o
WebView do sistema não precisa.

## 10. Utilitários

Só existe utilitário global para necessidade transversal, usado em três ou
mais lugares. Hoje:

- `.tl-visualmente-oculto`: texto para leitor de tela sem caixa visível,
  usado pelo atalho de teclado em `App.svelte` (aparece em `:focus-visible`).

Não criar utilitário de layout (`flex`, `grid`, `gap-*`), de espaçamento
(`mt-*`, `p-*`) ou de tipografia (`text-lg`). Isso vira Tailwind manual e
compete com o token.

## 11. Movimento e acessibilidade

- Transição grande só dentro de `@media (prefers-reduced-motion: no-preference)`.
- Fora disso, o estado muda por corte.
- Foco sempre visível. `:focus-visible` usa `--tl-size-focus-ring`,
  `--tl-color-focus` e `--tl-size-focus-offset`.
- Não remover `outline` sem substituto com contraste.
- Contraste de texto segue o `talune-design`: mínimo 4.5:1.
- Área de toque mobile usa `--tl-size-control-height-mobile`; desktop usa
  `--tl-size-control-height-desktop`.
- `scrollbar-width: none` só em rolagem horizontal de toque, nunca para
  esconder conteúdo de leitor de tela.

## 12. Checklist de revisão

1. O CSS global está em `@layer`?
2. O componente usa `<style>` scoped e não `@scope` sem slot?
3. Todo valor visual vem de token ou de `color-mix()` sobre token?
4. A classe é em português, nomeia o domínio e tem CSS que a consome?
5. O token novo é semântico, sem nome de variante ou componente?
6. O token novo serve dois ou mais componentes que já existem?
7. `cqi` tem `container-type` no ancestral?
8. `display` de dois valores foi usado só onde ajuda a ler?
9. `:global` é exceção documentada?
10. Foco, contraste e movimento reduzido continuam corretos?
11. O `computedHash` do `talune-css` no `skills-lock.json` bate com a seção 14?
12. `npm run check`, `npm run test` e `npm run build` passam?

## 13. Pendente para o design

- Token nativo em `oklch()` sem o bloco `@supports` de fallback.
- Tema claro, se o produto decidir ter.
- Fonte `Geist` e `Geist Mono` com licença de distribuição e `@font-face`.
- Token de deslocamento de foco e de anel de foco por alvo (desktop, mobile,
  TV), hoje resolvido no cliente.
- Token de largura de borda, hoje resolvido por `--tl-size-hairline`.
- Sintaxe de intervalo no `fonts.css` gerado (`@media (width < …)` no lugar
  de `max-width`).

## 14. Lock desta skill

`talune-css` é pack local. A entrada no `skills-lock.json` usa `source`
`./.agents/skills/talune-css`, `sourceType` `local`, `skillPath` `SKILL.md` e
`computedHash` com o SHA-256 dos bytes deste arquivo, em hexadecimal
minúsculo. É o mesmo algoritmo do `src/styles/tokens.lock`.

O `.gitattributes` força `eol=lf`, então os bytes no diretório de trabalho são
os bytes do repositório e o hash é igual em Windows, Linux e macOS.

```powershell
sha256sum .agents/skills/talune-css/SKILL.md
```

Quem edita este arquivo regrava o `computedHash` no mesmo commit.

## 15. Boxicons

`@boxicons/core` substitui `@lucide/svelte`. `@boxicons/svelte` não entra: o
export map aponta para `.js` e o Vite não resolve os componentes.

Fonte local via `src/styles/index.css` (camada `tokens`): `basic` +
`filled`, do próprio pacote. Nada de CDN. `font-src 'self'` da CSP cobre os
`woff2` emitidos pelo Vite. `{@html}` continua proibido pelo tripwire.

Uso só pelo `Icone.svelte`: mapa `NomeGlifo → bx-*`, `<i>` com `bx` ou
`bxf`. `preenchido` troca o prefixo de `bx` para `bxf`. Todo glifo usado
existe nos dois packs (conferido em `svg/basic` e `svg/filled` do core).

Nomes verificados no core: `bx-play`, `bx-pause`, `bx-skip-previous`,
`bx-skip-next`, `bx-shuffle`, `bx-repeat`, `bx-heart`, `bx-search`,
`bx-cog` (ajustes), `bx-user` (conta), `bx-menu`, `bx-plus`, `bx-minus`,
`bx-x`, `bx-check`, `bx-volume`, `bx-volume-full`, `bx-volume-low`,
`bx-volume-mute`, `bx-lock`, `bx-enter` (entrar), `bx-globe`,
`bx-music-library` (biblioteca), `bx-list` (fila), `bx-music`,
`bx-speaker`, `bx-chevron-left`, `bx-chevron-right`, `bx-copy`,
`bx-alert-triangle` (aviso), `bx-dots-horizontal`, `bx-captions`,
`bx-tag` (explícito), `bx-arrow-from-left`, `bx-arrow-from-right`,
`bx-bell`, `bx-square`.

Cor por `currentColor` herdado; tamanho por `font-size` no `.icone` com
fator canônico 1.25 sobre a caixa, compensando o respiro interno da fonte.
`explicito` é exceção: vetor próprio em `Icone.svelte`, selo cheio com E
reto vazado (`evenodd`, invertido), contorno do badge `captions-cc`, com `scale: 1.25`
para acompanhar o fator da fonte. Estático no markup, sem `{@html}`.
Acessibilidade: `aria-hidden` no ícone, nome no controle pai.

Pendente: design/icons.md ainda cita Lucide; atualizar no design.
