# Status de Design

Data: 2026-10-31.

## Feito

- Tokens v2: estilos de texto, elevação, breakpoints, medidas, z-index e
  opacidade.
- Overrides de Windows, macOS, Android e iOS.
- Kit de UI: fundamentos, tipografia, adaptação, layout desktop, layout
  mobile, 17 componentes, padrões e decisões.
- Galeria HTML gerada do token canônico.
- Validação de cor e contraste em Python, com teste unitário.

## Não feito

- Geradores XAML, Swift e Compose.
- Componentes implementados em código.
- Ícones e logo finais.
- Fonte display: Geist 700, decisão fechada.
- Validação de contraste no CI.

## Pendências

- Decidir `qualityHiRes`: âmbar do token ou ciano do app oficial.
- Migrar apps de `sizeBody` e `lineHeightBody` para `type.styles`.
- Embarcar Geist e Geist Mono em `assets/fonts` com o OFL.txt.
- Capturar o app iOS antes de tratar medidas de iOS como contrato.
- Ligar `generators/preview/build.py --check` ao CI.
