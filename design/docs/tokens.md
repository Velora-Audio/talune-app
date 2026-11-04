# Tokens

Arquivo canônico: [`tokens/talune.tokens.json`](../tokens/talune.tokens.json).

Versão 3. Grupos v1 continuam válidos; o kit adiciona sem remover.

## Grupos

| Grupo | Conteúdo |
| --- | --- |
| `meta` | nome, versão e data |
| `color` | base, texto, acento, qualidade, overlay, scrim + `nowPlayingTint`, `lyricsInactive` |
| `type` | famílias, pesos, tamanhos legados e `styles` nomeados + `sizeMicro`, `weightDemi` |
| `space` | escala de 0 a 64, mais `page` e `gap` |
| `radius` | 0, 4, 8, 12, 16 e pill |
| `motion` | durações, cover, tint, backdrop e easings |
| `elevation` | sombras 0 a 3 |
| `breakpoints` | compact, medium, expanded, wide |
| `size` | medidas de layout e alvo + `artistHero`, `collectionHero`, `queueHeader`, `lyricsPanel`, `contextMenu`, `visualizer` |
| `z` | camadas de empilhamento |
| `opacity` | estados de opacidade |

O kit adicionou apenas chaves; nenhum token existente foi renomeado ou
removido.

## Regras

- Unidade de espaço e raio em pixels lógicos.
- Duração em milissegundos.
- Cor em hexadecimal RGB; alfa como oitavo par.
- Nome em camelCase e semântico.
- Token novo é aditivo; remoção exige migração no cliente.
- Valor fora da escala não entra sem passar por `docs/kit/decisions.md`.

## Geração

| Alvo | Destino |
| --- | --- |
| Cliente Svelte 5 + Tauri 2 | CSS do token (pendente na linha principal) |
| XAML (cliente arquivado) | `generated/Tokens.xaml` |
| Swift (cliente arquivado) | `generated/Tokens.swift` |
| Kotlin (cliente arquivado) | `generated/Tokens.kt` |
| Galeria | `docs/kit/preview/index.html` |

Gerar e validar:

```bash
python generators/validate.py
python generators/gen_tokens.py
python generators/preview/build.py
python generators/preview/build.py --check
python -m unittest generators/preview/test_tokens.py -v
```

`generated/` é ignorado pelo git; o preview é versionado. Overrides por
plataforma em `tokens/platform/`; override de token inexistente falha a
validação. Nenhum gerador escreve direto no repo do cliente. Este repositório
não versiona cópia gerada: o cliente consome CSS e os artefatos XAML, Swift e
Kotlin ficam como legado dos clientes arquivados.
