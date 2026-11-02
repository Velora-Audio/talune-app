# Status de Design

Data: 2026-11-02.

## Feito

- Tokens v3: estilos de texto, elevação, breakpoints, medidas, z-index e
  opacidade; grupo `size` com 31 medidas (`sidebarRow`, `compactCard`,
  `exploreChip`, `playerAction`, `nowPlayingCover`), `nowPlayingTint`,
  `lyricsInactive`, `sizeMicro` e `weightDemi`.
- Overrides de Windows, macOS, Android e iOS.
- Kit de UI: fundamentos, tipografia, adaptação, layout desktop, layout mobile,
  33 componentes, padrões, decisões e contrato de port Windows/macOS.
- Referência de estudo em `docs/reference/tidalfast-blueprint/` (01–11, 13,
  TELAS-1/2/3): informa, não normatiza; kit vence em cor, tipografia e medida.
- Galeria HTML gerada do token canônico.
- Validação de cor, contraste e overrides em Python.
- Geradores XAML, Swift e Kotlin disponíveis em `generators/`.
- Cores de qualidade sincronizadas com a spec oficial
  (`labs/UI-Official/screens/now-playing.md`, seção **Qualidade exibida**):
  MAX e Hi-Res `#FFD432`, Lossless e HiFi `#33FFEE`, Low `#E4E4E7`. Windows
  espelha no build `develop-48333b4`; Apple e Android usam os mesmos tokens.

## Não feito

- Componentes implementados em código nos apps.
- Ícones e logo finais.
- Exportação da fonte display com licença de distribuição fechada.
- Validação de contraste no CI.

## Pendências

- Truncamento de sidebar e player bar: ellipsis + tooltip + largura mínima,
  sem quebra nem abreviação. Planejado em
  `docs/specs/2026-11-01-truncation.md`; sem código.
- Decidir fila flutuante: estudo 334/r12 ou contrato `size.queuePanel` 360.
- Migrar apps de `sizeBody` e `lineHeightBody` para `type.styles`.
- Embarcar Geist e Geist Mono em `assets/fonts` com o OFL.txt.
- Capturar o app iOS antes de tratar medidas de iOS como contrato.
- Ligar `generators/preview/build.py --check` ao CI.
- Fechar contraste de `textMuted` sobre `surface` (4.08, alvo 4.5).
- Decidir hero da Home, Touch Bar e bandeja no macOS.
