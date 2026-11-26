# Status de Design

Data: 2026-11-26.

## Feito

- Tokens v3: estilos de texto, elevação, breakpoints, medidas, z-index e
  opacidade; grupo `size` com 31 medidas (`sidebarRow`, `compactCard`,
  `exploreChip`, `playerAction`, `nowPlayingCover`), `nowPlayingTint`,
  `lyricsInactive`, `sizeMicro` e `weightDemi`.
- Overrides de Windows, macOS, Android e iOS.
- Kit de UI: fundamentos, tipografia, adaptação, layout desktop, layout mobile,
  33 componentes, padrões, decisões e contrato de telas do cliente único.
- Design próprio: o kit é a referência de cor, tipografia e medida, sem
  material de terceiro no repositório.
- Galeria HTML gerada do token canônico.
- Validação de cor, contraste e overrides em Python.
- Geradores de artefatos XAML, Swift e Kotlin em `generators/`; a exportação
  CSS do cliente ainda não está na linha principal (o `generated/tokens.css`
  foi ajustado à mão em 2026-11-07 só nos dois valores, mapeamento px/16,
  até o `gen_css.py` voltar à linha principal).
- Cores de qualidade definidas nos tokens: MAX e Hi-Res `#FFD432`, Lossless e
  HiFi `#33FFEE`, Low `#E4E4E7`.

## Não feito

- Exportação CSS na linha principal (branch `feat/TAURI-SVELTE-css-export`).
- Ícones e logo finais.
- Exportação da fonte display com licença de distribuição fechada.
- Validação de contraste no CI.

## Pendências

- Truncamento de sidebar e player bar: ellipsis + tooltip + largura mínima,
  sem quebra nem abreviação. Planejado em
  `docs/specs/2026-11-01-truncation.md`; sem código.
- Decidir fila flutuante: candidato 334/r12 contra contrato `size.queuePanel` 350 (decidido em 2026-11-07, paridade TIDAL/TidalFast).
- Migrar o cliente de `sizeBody` e `lineHeightBody` para `type.styles`.
- Embarcar Geist e Geist Mono em `assets/fonts` com o OFL.txt.
- Validar medidas de iOS no cliente antes de tratá-las como contrato.
- Ligar `generators/preview/build.py --check` ao CI.
- Fechar contraste de `textMuted` sobre `surface` (4.08, alvo 4.5).
- Decidir hero da Home e bandeja no macOS.
