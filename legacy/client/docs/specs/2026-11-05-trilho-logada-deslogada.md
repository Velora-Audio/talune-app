# Spec — trilho lateral logada e deslogada

Data: 2026-11-05. Fase 4, fatia de shell.

## 1. Objetivo

Dar ao shell duas áreas visuais distintas: a logada, com coleção e biblioteca, e a
deslogada, sem elas. O trilho lateral segue a anatomia do `nav.rail` da maquete
merged, com a coleção em accordion e o hover da variante A.

Atualização 2026-11-09: o accordion e o grupo expansível saíram. A barra mostra
Adições recentes, Artistas, Álbuns e Músicas sob "Coleção", com o título ligado
à hub em `/library`, e as playlists em seção própria com capa. A fonte vigente é
`2026-11-09-colecao-hub-e-playlists-na-barra.md`; os itens abaixo ficam como
histórico da primeira entrega.

## 2. Escopo

Dentro:

- reconstrução de `src/components/Sidebar.svelte` com marca, grupos, ícones e
  rodapé;
- `src/lib/navegacao.ts` como fonte dos destinos por estado;
- componente de ícones em SVG inline, sem dependência nova;
- estado `logada` vindo de `authStatus()` em `App.svelte`, como já acontece;
- configuração e script do Stylelint para o CSS global;
- spec, status e rota atualizados.

Fora:

- conteúdo das sete rotas, que continua placeholder;
- barra de topo, tocador e fila;
- contagem de álbuns, artistas, faixas e playlists;
- lista de playlists do usuário;
- linha de dispositivo no rodapé;
- bloqueio de rota direta para `/library` quando deslogada;
- layout mobile do trilho.

## 3. Estados

### Logada

- marca;
- principal: Início, Explorar, Fila;
- coleção com Adições recentes, Artistas, Álbuns e Músicas; playlists em seção
  própria;
- rodapé: Ajustes.

### Deslogada

- marca;
- principal: Início, Explorar, Fila;
- sem coleção e sem playlists;
- rodapé: Entrar e Ajustes.

O estado vem de `authStatus()`. Falha na chamada cai em deslogada.

## 4. Anatomia do trilho

- `.trilho`: coluna, altura da viewport, rolagem própria, borda inline final,
  fundo `surface` misturado com `background`.
- `.marca`: link para `/`, símbolo em círculo com traço accent e nome `talune`
  em caixa baixa.
- `.grupo`: coluna de itens com separação por `--tl-space-lg`.
- `.item`: linha de `--tl-size-sidebar-row`, ícone, rótulo, raio `--tl-radius-md`.
- `[aria-current="page"]`: fundo `overlay-selected`, texto primário e barra
  accent de `2px` à esquerda via `::before`.
- Hover: fundo `overlay-hover` e texto primário. Sem contorno, sem barra accent.
- Foco: anel global de `base.css`, sem override.
- Accordion: removido em 2026-11-09; o título do grupo é link para `/library`.
  O estado `colecaoExpandida` não existe mais.

Ícones são de traço, desenhados no repositório, sem cópia da maquete.

## 5. Dados

`secoesVisiveis(logada)` devolve `principal` e `colecao`. `principal` é igual nos
dois estados. `colecao` tem Adições recentes, Artistas, Álbuns e Músicas e fica
vazia quando deslogada. `colecoesDaHub(contagens)` devolve todos os atalhos da
hub. As playlists vêm de `libraryPlaylists`, não de `secoesVisiveis`.

Nenhuma contagem, playlist ou nome de dispositivo é inventado. Esses elementos
entram quando o contrato do core os entregar.

## 6. Tokens e CSS

- Nenhum literal de cor, tamanho, espaço, raio, tipo ou movimento no CSS autoral.
- Ícone usa `calc(var(--tl-space-lg) + var(--tl-space-xs))`.
- Símbolo da marca usa `calc(var(--tl-size-sidebar-row) - var(--tl-space-xs))`.
- Transição de fundo e cor em `--tl-motion-fast` com
  `--tl-motion-easing-standard`; nenhuma animação grande.
- CSS do componente no `<style>` scoped, sem `@layer` e sem `@scope`.

## 7. Stylelint

`stylelint-config-modern` já está em `devDependencies`, sem configuração.

Entram:

- `stylelint.config.js` com `extends: ['stylelint-config-modern']`;
- `ignoreFiles` para `tokens.css`, `fonts.css` e `dist/`;
- script `lint:css` no `package.json`;
- gate local em `src/styles/*.css`.

O Stylelint não cobre `<style>` de `.svelte` sem um processador HTML. Isso fica
como dívida explícita: o CSS do componente é coberto por `svelte-check` e
revisão.

## 8. Critério de aceite

- Logada mostra marca, principal, coleção e Ajustes.
- Deslogada mostra marca, principal, Entrar e Ajustes.
- Accordion abre e fecha por teclado e por clique.
- Hover não desenha contorno nem barra accent.
- Nenhum link aponta para rota inexistente.
- `npm run check`, `npm run test` e `npm run build` verdes.
- `npm run lint:css` verde.
- `CHANGELOG.md`, `docs/status.md` e `docs/route.md` atualizados.
