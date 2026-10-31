# Fontes

Aqui entram os binários das fontes do produto. Nada está commitado hoje.

## Geist e Geist Mono

| Campo | Valor |
| --- | --- |
| Uso | Geist: corpo, labels, UI, título. Geist Mono: tempo, contadores, bit depth, taxa |
| Licença | SIL OFL 1.1 |
| Versão | Geist v5, Geist Mono v6 (Google Fonts, 2026) |
| Origem | github.com/vercel/geist-font e github.com/google/fonts (ofl/geist) |
| Origem do download | https://github.com/vercel/geist-font/releases |
| Copyright | The Geist Project Authors, Vercel |
| Eixos | variáveis 100–900, normal e itálico |
| Cobertura | latin, latin-ext, vietnamita, cirílico; sem grego |

Arquivos esperados na entrada do binário:

```text
Geist[wght].ttf
Geist-Italic[wght].ttf
GeistMono[wght].ttf
GeistMono-Italic[wght].ttf
OFL.txt (um por família)
```

WinUI não expõe eixos variáveis de forma confiável: gere instâncias estáticas
400, 500, 600 e 700 a partir do variável e use essas nas plataformas.

## fallback

IBM Plex Sans e IBM Plex Mono, ambas OFL-1.1. Segue a fonte do sistema.
Gere os binários só se o fallback for embutido; caso contrário, o sistema
resolve.

## Regras

- Todo binário novo entra com o texto da licença na mesma pasta.
- Nunca embute Nationale ou Square Sans: são proprietárias e sem contrato.
- Não modifique os contornos; OFL exige trocar o nome reservado em versão
  modificada.
