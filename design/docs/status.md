# Status de Design

Data: 2026-11-01.

## Feito

- Tokens v2: estilos de texto, elevação, breakpoints, medidas, z-index e
  opacidade; grupo `size` com 26 medidas, `nowPlayingTint`, `lyricsInactive`,
  `sizeMicro` e `weightDemi`.
- Overrides de Windows, macOS, Android e iOS.
- Kit de UI: fundamentos, tipografia, adaptação, layout desktop, layout mobile,
  20 componentes, padrões, decisões e contrato de port Windows/macOS.
- Galeria HTML gerada do token canônico.
- Validação de cor, contraste e overrides em Python.
- Geradores XAML, Swift e Kotlin disponíveis em `generators/`.

## Não feito

- Componentes implementados em código nos apps.
- Ícones e logo finais.
- Exportação da fonte display com licença de distribuição fechada.
- Validação de contraste no CI.

## Pendências

- Decidir `qualityHiRes`: âmbar do token ou ciano do app oficial.
- Migrar apps de `sizeBody` e `lineHeightBody` para `type.styles`.
- Embarcar Geist e Geist Mono em `assets/fonts` com o OFL.txt.
- Capturar o app iOS antes de tratar medidas de iOS como contrato.
- Ligar `generators/preview/build.py --check` ao CI.
- Fechar contraste de `textMuted` sobre `surface` (4.08, alvo 4.5).
- Decidir hero da Home, Touch Bar e bandeja no macOS.
