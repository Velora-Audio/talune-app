# Movimento

## Durações

| Token | Valor | Uso |
| --- | --- | --- |
| `fast` | 150 ms | hover, foco, ripple |
| `base` | 200 ms | painel, sheet |
| `slow` | 300 ms | transição de tela |

## Easing

- Padrão: `cubic-bezier(0.2, 0, 0, 1)`.
- Saída: `cubic-bezier(0.4, 0, 1, 1)`.

## Regras

- Movimento comunica hierarquia, não enfeita.
- Nada acima de 300 ms em interação.
- Respeitar `prefers-reduced-motion`.
- Crossfade de capa é permitido; zoom lento só em desktop.
- TV: movimento mínimo e foco imediato.
