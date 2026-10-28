# Referência visual — TIDAL

Direção visual do produto. Nada aqui autoriza copiar assets, fontes
proprietárias ou layout exato de terceiros.

## 1. Tese

TIDAL não é “app ciano”. É preto absoluto, texto branco e tipografia
editorial. Ciano é estado e qualidade, não decoração. O botão primário do app
Android é cinza (`#242429`), não ciano.

## 2. Paleta medida

| Token | Valor | Uso |
| --- | --- | --- |
| `bg` | `#000000` | janela e páginas |
| `surface` | `#18181B` | cards, painéis |
| `elevated` | `#242429` | botão, hover, controle |
| `high` | `#303036` | seleção, campo |
| `text` | `#FFFFFF` | títulos e corpo |
| `muted` | `#AFAFB6` | secundário |
| `dim` | `#787887` | terciário |
| `accent` | `#33FFEE` | tocando, Lossless, progresso, foco |
| `accent-bright` | `#99FFF7` | hover do acento |
| `accent-dark` | `#3D8F88` | acento pressionado |
| `gold` | `#FFD432` | MAX |
| `border` | `#FFFFFF14` | divisor sutil |
| `glass` | `#66EBEBFF` | realce de qualidade, com moderação |

Regra: ciano ocupa menos de 5% da tela. Play, seleção e foco usam branco.

## 3. Tipografia

- TIDAL usa Nationale (400–900) e Square Sans Text como alternativa. Ambas
  proprietárias; não embutir sem licença.
- Fallback do Talune: Inter, com números tabulares.
- Escala: 12/14/16/20/24/32/48; line-height 16/20/24/28/36/40/60.
- Labels 10–12, uppercase, tracking `0.12em`.
- Título de página 32–48, tracking negativo; corpo 14–16.

## 4. Grade

| Medida | Valor |
| --- | --- |
| Rail | 240 px (colapsado 72) |
| Top bar | 56 px |
| Player bar | 88 px |
| Fila lateral | 360 px |
| Padding de página | 20 px |
| Gap entre módulos | 40 px |
| Linha de faixa | 48 px |
| Capa na linha | 40 px |
| Capa no player | 52 px |
| Raio de arte | 2–5 px |
| Raio de card | 8–12 px |
| Foco | 3 px |

## 5. Anatomia das telas

### Home

- Fileiras de 5–8 cards de 175–200 px.
- Título de seção 19–24; “Ver tudo” 12 uppercase.
- Histórico em lista compacta de 3 colunas, capa 48.

### Álbum

- Hero 340–450, capa 200–240 à esquerda.
- Eyebrow pequeno, título 32–48, meta em 60% branco.
- Um Play sólido; Shuffle secundário.
- Fundo full-bleed derivado da capa, gradiente para preto.
- Faixas em tabela de 48 px, sem card por linha.

### Artista

- Banner 340, foto com máscara lateral, blur `brightness(.55)`.
- Nome 48–60; top tracks e discografia em seções.

### Now Playing

- Takeover 50/50: capa 500–620 à esquerda; tabs Lyrics/Credits/Queue à
  direita.
- Letra atual branca 16 semibold; demais 30–40% branco.
- Fundo é a cor dominante da capa em lightness ~30%, escurecida.

### Player bar

- Capa 52, título 14, artista 12.
- Transporte central; seek abaixo.
- Fila, letras e qualidade à direita.
- Pill `24/96 FLAC` com cor do tier, fundo 10% e stroke 50%.

### Navegação

- Item ativo: texto branco + barra de 2 px à esquerda ou superfície
  `#FFFFFF26`.
- Foco de teclado: contorno ciano de 3 px.
- Rail colapsa para 72–78 px.

## 6. Movimento

| Elemento | Duração |
| --- | --- |
| Hover/foco | 120–150 ms |
| Troca de página | 150–200 ms |
| Crossfade de capa | 300 ms |
| Tint da capa | 450 ms |
| Backdrop | 800 ms |

Respeitar `prefers-reduced-motion`.

## 7. O que não copiar

- Código, assets, fontes e layout de terceiros.
- Fonte Nationale/Square Sans, logo, wordmark e assets TIDAL.
- Layout pixel-perfect do app oficial.
- Runtimes híbridos e injeção de estilo.
- Mica, Acrylic e azul do sistema como identidade.
- Temas de usuário de outros apps.
- Blur gratuito; blur só para legibilidade.

## 8. Decisões abertas

1. Licenciar Nationale ou usar Inter.
2. Confirmar contraste de `muted` sobre `surface`.
3. Definir se a Home usa hero editorial ou fileiras densas.
4. Medir o ciano em tela cheia para manter abaixo de 5%.
