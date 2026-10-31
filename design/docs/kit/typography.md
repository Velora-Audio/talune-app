# Tipografia

Duas famílias, OFL-1.1, embutidas nas quatro plataformas:

```text
Geist       corpo, labels, UI, título
Geist Mono  número, tempo, bit depth, taxa
```

Fallback: IBM Plex Sans, depois IBM Plex Mono, depois a fonte de sistema.

Licença SIL OFL 1.1. Origem e copyright registrados em
`assets/fonts/README.md`. Nenhum app usa fonte de sistema como identidade;
fonte de sistema entra só como fallback quando o binário não carregar.

## Papéis

| Corte do app oficial | Fonte Talune | Papel |
| --- | --- | --- |
| Square Sans Text | Geist | corpo, labels, UI, botões, settings |
| Square Sans Display | Geist 700, tracking -0.02 | title e display |
| Square Sans Mono | Geist Mono 500 | numeric, tempos, bit depth, taxa |

Não existe corte óptico dedicado de display; o papel de hero usa Geist com
peso 700 e tracking negativo. Não invente terceira família para cobrir a
diferença.

## Estilos

| Estilo | Desktop | Mobile | Peso | Tracking | Caixa | Uso |
| --- | --- | --- | --- | --- | --- | --- |
| `display` | 48/52 | 32/36 | 700 | -0.02 | normal | hero de álbum e now playing |
| `title` | 32/40 | 24/32 | 700 | -0.02 | normal | título de tela |
| `heading` | 24/32 | 20/28 | 600 | -0.01 | normal | seção |
| `subheading` | 20/28 | 18/24 | 500 | -0.01 | normal | subtítulo e nome de card |
| `body` | 16/24 | 16/24 | 400 | 0 | normal | texto e linha de faixa |
| `bodySmall` | 14/20 | 14/20 | 400 | 0 | normal | metadado e descrição |
| `caption` | 12/16 | 12/16 | 400 | 0 | normal | duração, contagem, rodapé |
| `label` | 12/16 | 11/16 | 500 | 0.12 | upper | label de seção e aba |
| `badge` | 10/14 | 10/14 | 700 | 0.08 | upper | tier de qualidade |
| `eyebrow` | 10/16 | 10/16 | 500 | 0.12 | upper | contexto acima do título |
| `numeric` | 14/20 | 14/20 | 500 | 0 | normal | tempo, contador, bit depth |

`size/lineHeight` em px lógicos. `tracking` em em. Estilos com `family:
mono` no token usam Geist Mono; os demais, Geist.

## Regras

- No máximo três estilos por tela, fora de listas.
- Título curto: uma linha no desktop, duas no mobile.
- Caixa alta só em `label`, `badge` e `eyebrow`, sempre com tracking.
- Nunca aplique tracking manual em `body` ou `bodySmall`.
- Geist Mono só em `numeric`: tempo, contadores, bit depth e taxa. Nunca em
  texto corrido, título ou label.
- Tempo e contadores usam `numeric` com números tabulares.
- `caption` é o menor texto permitido; não desça abaixo de 12.
- Não corte texto essencial: use quebra ou elipse com tooltip.
- Escala do sistema (Dynamic Type, tamanho de texto do Windows) incide sobre
  `body`, `bodySmall` e `caption`; títulos podem parar em 200%.
- `lineHeightBody` 1.4 continua no token por compatibilidade; os estilos
  nomeados usam os valores da tabela e são a referência.
