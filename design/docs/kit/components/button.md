# Botão

## Anatomia

Rótulo em `label` (mobile 11/16, desktop 12/16) centralizado, padding
horizontal de 16, raio `md`, altura de controle da plataforma. Ícone opcional
de 16 ou 20 à esquerda, com 8 de espaço para o texto.

## Variantes

| Variante | Fundo | Texto | Borda |
| --- | --- | --- | --- |
| primário | `textPrimary` | `background` | nenhuma |
| secundário | `surfaceRaised` | `textPrimary` | `border` |
| fantasma | transparente | `textSecondary` | nenhuma |
| destrutivo | `danger` | `background` | nenhuma |
| ícone | transparente | `textSecondary` | nenhuma |

Primário nunca é ciano. Ciano indica estado, não ação.

## Tamanhos

| Contexto | Altura | Padding | Ícone |
| --- | --- | --- | --- |
| desktop Windows | 32 | 16 | 16 |
| desktop macOS | 28 | 14 | 16 |
| mobile Android | 48 | 20 | 20 |
| mobile iOS | 44 | 18 | 20 |

Botão de ícone é quadrado com o mesmo lado. Mínimo de 32 desktop e 44 mobile.

## Tokens

`color.textPrimary`, `color.background`, `color.surfaceRaised`, `color.border`,
`color.textSecondary`, `color.danger`, `color.overlayHover`,
`color.overlayPressed`, `radius.md`, `size.focusRing`, `opacity.disabled`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | conforme variante |
| hover | `overlayHover` sobre o fundo |
| pressed | `overlayPressed` e escala 0.98 por `motion.fast` |
| focus | anel `focus` de `size.focusRing`, offset 2 |
| disabled | opacidade `disabled`, sem ponteiro |
| loading | rótulo oculto, spinner de 16 no lugar, mesmo tamanho |

## Comportamento

- Clique dispara uma ação; não alterna estado interno.
- Largura acompanha o conteúdo; largura total só em formulário mobile.
- Não quebre o rótulo em duas linhas; encurte o texto.

## Acessibilidade

- Nome acessível igual ao rótulo visível.
- Botão de ícone exige nome acessível próprio.
- Foco por teclado na ordem de leitura.
- Estado `loading` anuncia ocupado e bloqueia clique duplo.
