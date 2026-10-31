# Decisões abertas

## 1. Cor de Hi-Res

`qualityHiRes` está `#F59E0B` (âmbar). O estudo do app oficial
(`labs/UI-Official`) encontrou ciano para Hi-Res, com MAX como único dourado.

- Estado: âmbar mantido para não alterar a paleta base sem aprovação.
- Impacto: badge Hi-Res pode parecer um tier que não existe no produto.
- Opções: manter âmbar; trocar para `accent`; criar tier próprio.
- Bloqueio: mudança de paleta base exige decisão de produto.

## 2. Line height do corpo

`lineHeightBody` é 1.4. O app oficial usa 1.5 no corpo (16/24).

- Estado: token legado mantido; os estilos nomeados usam px explícitos
  (16/24 = 1.5).
- Impacto: quem consumir o token antigo obtém 22,4 em vez de 24.
- Próximo passo: marcar o token como legado e migrar os apps para
  `type.styles`. Remoção só depois da migração.

## 3. Fonte display

Duas famílias proprietárias aparecem nos artefatos oficiais.

### Nationale

Metadados do arquivo `nationale_regular.otf`: copyright 2013 de Jonas
Hecksher, Playtype, e-Types AS; licença comercial em `playtype.com`.

- Uso observado: desktop inteiro (7 estilos) e tema legado do Android/TV.
- Licença: comercial, por plataforma, não registrada no acervo.
- Estado: não usar sem contrato.

### Square Sans

Metadados de `square_sans_text_regular.otf`, `square_sans_display_regular.otf`
e `square_sans_mono_regular.otf`: copyright 2021/2022 de Square, Inc e
Colophon Foundry. A licença diz que a fonte foi produzida sob medida para
Square, Inc e só pode ser usada por Square e parceiros associados em projetos
de marca; proíbe modificar, converter ou traduzir sem permissão da Colophon.

- Uso observado: Text na UI, Display em títulos grandes, Mono em número e
  tempo; substitui Nationale na migração recente.
- Licença: fechada, sem caminho de compra. TIDAL usa porque pertence ao grupo
  Square/Block.
- Estado: proibida no Talune. Não embarcar, não converter, não derivar.

### Alternativas

- Texto e UI: Inter, Archivo, Manrope, todas OFL.
- Display: Sora, Space Grotesk, Bricolage Grotesque, todas OFL.
- Mono: IBM Plex Mono, JetBrains Mono, ambas OFL.

### Decisão fechada em 2026-10-31

- Fonte de texto: **Geist** (corpo, labels, UI, título).
- Fonte mono: **Geist Mono** (tempo, contadores, bit depth, taxa).
- Fallback: IBM Plex Sans e IBM Plex Mono, depois fonte do sistema.
- Licença: SIL OFL 1.1 nas duas; embedding e redistribuição permitidos com
  aviso.
- Cobertura: latin, latin-ext, vietnamita, cirílico e cirílico estendido;
  sem grego. Português coberto.
- Eixos: variáveis de 100 a 900, normal e itálico, nas duas famílias.
- Fonte de display: não existe corte dedicado; `title` e `display` usam
  Geist 700 com tracking -0.02.
- Origem e licença: `assets/fonts/README.md`. Binários entram em
  `assets/fonts/` com o `OFL.txt` de cada família quando os geradores
  XAML, Swift, Compose e Reactor forem rodados.

## 4. Tema claro

Não existe tema claro. O app oficial só tem overrides escuros de biblioteca.

- Estado: o kit é escuro por decisão, não por falta de tempo.
- Impacto: `prefers-color-scheme` não muda a UI.
- Próximo passo: se tema claro entrar, ele precisa de paleta e contraste
  próprios, não inversão automática.

## 5. Proveniência das medidas

Medidas do app oficial vêm de observação de artefatos locais (bundle web,
capturas desktop e APK). Material proprietário.

- Uso permitido: observação e reimplementação independente.
- Proibido: copiar CSS, assets, fontes ou layout pixel a pixel.
- Lacuna: CSS do web não foi capturado; grade, z-index, sombra e easing do
  web não estão medidos. Onde o kit precisa desses valores, ele decide, não
  copia.

## 6. Plataformas sem medida direta

Android tem capturas e strings; iOS não tem artefato no acervo. Medidas de
iOS usam convenção da plataforma (44 pt, safe area, tab bar 49), não
observação.

- Impacto: números de iOS são proposta, não medida.
- Próximo passo: capturar o app iOS antes de tratar esses valores como
  contrato.

## 7. Escopo TV

Android TV fica fora deste kit. Foco ampliado, D-pad e densidade de TV
exigem spec própria.

## 8. Densidade compacta

O kit define uma densidade confortável. Uma densidade compacta para desktop
(linha 40, controle 28) não está definida e não deve ser improvisada por
tela.
