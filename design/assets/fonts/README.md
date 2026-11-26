# Fontes

Os binários das fontes do produto estão commitados nesta pasta, com o
`OFL.txt` de cada família. O cliente consome por `@font-face`; não há fonte
proprietária de terceiros.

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

Famílias presentes:

```text
geist/          Geist variável + estáticas
geist-mono/     Geist Mono variável + estáticas
geist-pixel/    Geist Pixel
OFL.txt (um por família)
```

O cliente usa as variáveis; as estáticas ficam como fallback para ambientes que
não expõem eixos variáveis de forma confiável.

## fallback

Nenhuma outra família. Geist e Geist Mono entram embutidas em todas as
plataformas, com o `OFL.txt` de cada uma.

## Regras

- Todo binário novo entra com o texto da licença na mesma pasta.
- Nunca embute fonte proprietária de terceiros.
- Não modifique os contornos; OFL exige trocar o nome reservado em versão
  modificada.
