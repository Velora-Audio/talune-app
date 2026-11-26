# Auditoria e governança de CSS dos elementos

**Data:** 2026-11-07. **Motivo:** o app tem poucas telas hoje e vai crescer — os
contratos precisam correr no gate automático, não na memória de quem escreve.
Aplica `modern-css` + `talune-css` aos elementos existentes e endurece o regime
de lint/teste.

## 1. Status por regra (varredura completa do `src`)

| Regra (skill) | Status hoje | Registro |
| --- | --- | --- |
| `@layer` no global (`tokens, base, utilities`) | conforme | `src/styles/index.css` |
| `<style>` scoped, sem `@layer`, sem `@scope` indevido | conforme | nenhum `@scope` (nenhum conteúdo projetado) |
| Cor autoral (`#hex`, `rgb`, `hsl`, `oklch`) | **zero violação** | varredura |
| `!important` | **zero** | varredura |
| Literais de tamanho (`px`, `em`, `rem` fora de `clamp`) | 1 achado real | `Settings.svelte` `40rem` (ver §3) |
| Propriedade física (`padding-left`, `width:` etc.) | **zero** (tudo flow-relative) | varredura |
| `display` de dois valores | conforme em todo arquivo | talune-css mantém como opcional; realidade já atende |
| `text-wrap: balance/pretty` | conforme (`base.css` global) | — |
| Movimento: animações grandes em `prefers-reduced-motion` | conforme (só a pill anima, opt-in) | — |
| `z-index` | por token (`--tl-z-*`), exceto pilha local do `Cartao` (1/2, escopo interno fechado — documentado aqui, sem token novo por consumidor único) | — |
| Paridade hover/focus-visible | os focos vivem com o anel global de `base.css`; nenhum componente remove outline | refinamento por tela fica para design, não é gate |
| Media queries | nenhuma `min-width/max-width` — sem violação de sintaxe de range | — |
| Posse de fundos (um fundo, um pintor) | conforme | `mapa-posse-fundos-css.md` |

## 2. Endurecimento implementado

1. **Fonte única do contrato**: `scripts/css-contrato.mjs` exporta
   `violacoesDeCss()`, `blocosDeEstilo()` e `PADROES` — consumido pelo linter e
   pelo teste. Nova proibição entra em UM lugar.
2. **Bans novos** no contrato: `hex`, `rgb/rgba`, `hsl/hsla`, `!important`,
   durações fora de token (`\d+(ms|s)`). Melhorias de precisão: `rem` agora
   casamento com o número (`\d+rem`), antes `\brem\b` deixava escapar todo
   tamanho colado no dígito (bug do linter antigo — §3); comentários são
   despojados antes da varredura (prosa não quebra gate).
3. **`stylelint.config.js`**: além de `stylelint-config-modern`,
   `declaration-no-important`, `block-no-empty`,
   `shorthand-property-no-redundant-values`.
4. **O contrato corre no gate de teste**: `src/styles/css-contrato.test.ts`
   varre **todo** `.svelte` do `src` e falha com qualquer violação no
   `npm run test` (não depende de alguém lembrar de `lint:css`), além da
   unidade de cada padrão: `clamp` abriga o rem, comentário vira prosa livre
   e o marcado `token-pendente:` escapa a linha.
5. **`token-pendente:`** é o escape oficial para exceções sancionadas pela
   spec (inline na linha da violação); hoje há exatamente um, em
   `Settings.svelte` (§3).

## 3. Achado real da auditoria nova

`Settings.svelte` tinha `max-inline-size: 40rem` — sancionado na spec
`2026-11-07-main-content-max` §2.4 ("Settings mantém `40rem` até a fatia de
settings") mas **invisível para o linter antigo**: o regex `\brem\b` não casa
depois de dígito (`40rem` não tem fronteira entre `0` e `r`). Corrigido com o
escape `token-pendente:` inline; a troca por token do design continua
pendência registrada (passo 4/5 do `docs/route.md` + §2.4 da spec).

## 4. Protocolo de crescimento

1. Componente novo: escreve conforme o contrato — o gate de teste e o lint
   apontam a linha exata.
2. Fundo de região de shell: passa pela tabela de posse (`mapa-posse-fundos-css.md`).
3. Exceção comedida: marca com `token-pendente:` na linha e cita a spec que
   sanciona; a exceção morre quando o token existir.
4. Regra nova de contract: entra em `css-contrato.mjs` + caso no teste de
   unidade — nunca direto num único consumidor.
