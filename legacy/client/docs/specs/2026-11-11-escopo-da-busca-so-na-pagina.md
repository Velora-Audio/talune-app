# Escopo da busca só na página (2026-11-11)

Data: 2026-11-11. Repo: `talune-client`. Wire: 1.23, sem bump.

## 1. Objetivo

O escopo `catalog`/`library` da busca deixa de ser estado compartilhado entre a
barra de navegação e a página de Busca e passa a morar só na página, como parte
da URL. A barra vira campo puro: lupa, campo e atalho `/`, sem selo de escopo.
Motivo: estado invisível na URL quebra link, histórico do navegador e o foco da
rota; quem compartilha verdade é a querystring, não um `$state` solto.

## 2. Forma da URL

| Estado | URL |
| --- | --- |
| padrão (catálogo) | `/search?q=rock` |
| biblioteca | `/search?q=rock&escopo=library` |
| com aba | `/search?q=rock&tipo=tracks&escopo=library` |

- O escopo vai para `escopo=`; `catalog` é o padrão e fica omitido, como `tudo`
  em `tipo=`.
- `escopoValido` continua sendo a única porta: qualquer valor fora do contrato
  cai em `catalog`. Nada de valor inventado na querystring.

## 3. A página

- O radiogroup acima das abas lê o escopo da querystring (`derived`, nunca
  estado local) e responde pelo rótulo novo: "Catálogo" e "Minha biblioteca".
- O `aria-label` do radiogroup é "Buscar em".
- Trocar escopo faz `push` da URL mantendo `q` e `tipo`:
  - com `q`: a busca refaz no escopo novo, na mesma aba;
  - sem `q`: só o convite muda (catálogo/biblioteca), sem chamada;
  - em qualquer caso os resultados zeram antes do push, então o que aparece é
    o esqueleto, nunca a lista antiga do escopo anterior.
- Trocar de aba mantém o escopo na URL (`urlDaBusca` recebe os três).

## 4. A barra

- Perde o selo e o botão de alternância; sobram ícone, campo, atalho e a lupa.
- O placeholder acompanha o escopo da rota atual: "Buscar" por padrão,
  "Buscar na minha biblioteca" com `escopo=library` na querystring.
- Enter preserva o escopo e descarta o tipo: `destinoBusca` só anexa
  `escopo=library` quando a rota atual o tem. Tipo é decisão de aba, não de
  barra.
- O estado compartilhado (`estadoEscopoBusca`, `alternarEscopo`,
  `proximoEscopo`) sai de cena; sobram em `escopoBusca.svelte.ts` as opções,
  `escopoValido` e `rotuloDoEscopo`.

## 5. Testes

- `escopoBusca.test.ts`: opções e rótulos novos, `escopoValido` fechada no
  contrato; sem estado, sem alternância.
- `barra.test.ts`: CampoBusca sem `estadoEscopoBusca`/`alternarEscopo`/classe
  `.escopo`; placeholder dinâmico; `destinoBusca` leva `escopo=library`.
- `Search.test.ts`: escopo vem da querystring; `urlDaBusca` omite `catalog`;
  radiogroup `aria-label="Buscar em"`; trocar escopo zera resultados antes do
  push e mantém `q` e `tipo`.

## 6. Fora desta fatia

- `sort`, `reverse`, `filters` e o filtro de categoria no servidor seguem
  pendência de contrato; o shell continua fixando `limit: 20`.
- Os chips de aba seguem filtrando exibição sem refazer a busca.
- Nada de escopo em `localStorage`: a URL é a única memória do escopo.
