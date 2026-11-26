# Janela personalizada (barra de título própria)

Data: 2026-11-06. Branch `feat/TAURI-SVELTE-janela-personalizada`.

## 1. Objetivo

Dar ao Talune uma barra de título própria no Windows e no Linux, com menu de
aplicativo nativo, sem perder a janela nativa do macOS. A UI deixa de depender
do frame do sistema operacional para chegar ao menu, mas continua sem desenhar
nada que o sistema já resolve melhor: no macOS o `titleBarStyle: Overlay` mantém
os semáforos e só esconde o título.

## 2. Escopo

Entra:

- detecção de sistema operacional vinda do shell (`client_info`);
- barra de título com menu, arrasto e controles de janela em Windows e Linux;
- menu de aplicativo nativo (`@tauri-apps/api/menu`) com quatro seções;
- estado compartilhado da barra lateral (`barraLateral`);
- navegação por evento (`talune:ir-para`) do menu para o roteador;
- capability separada para as permissões de janela e menu.

Não entra:

- About e Quit no menu;
- Snap Layouts do Windows (depende de `HTMAXBUTTON` na `WM_NCHITTEST`);
- semáforos do macOS redesenhados;
- menu de contexto do WebView;
- atalhos de teclado globais.

## 3. Detecção de sistema operacional

`client_info` passa a devolver `plataforma` com `std::env::consts::OS`
(`macos`, `windows`, `linux`, …). O campo é estático, não tem segredo e não
depende de rede nem de engine.

`plugin-os` foi recusado: ele adiciona um plugin, uma permissão de capability e
uma segunda fonte de verdade para a mesma informação que o shell já tem em tempo
de compilação. O comando existente já era o caminho mais curto e mantém a regra
de camada (a UI não infere; recebe do Rust).

No frontend, `src/lib/janela/plataforma.svelte.ts` normaliza o valor: `macos`,
`windows`, `linux` ou `outro`. Valor desconhecido, comando indisponível ou erro
de IPC caem em `outro`, que é tratado como não-macOS. Junto com o sistema, a
classe guarda `emTauri`, verdadeiro apenas quando `client_info` respondeu: abrir
`localhost:1420` no navegador resolve a promise em falha, marca `emTauri` como
falso. A barra de título só existe com `emTauri` e sistema `windows`: no navegador
e no Linux a janela segue nativa.
`main.ts` monta o `App` depois de `plataforma.carregar()` por promise encadeada,
sem top-level await (alvo `safari13`/`chrome105`).

## 4. Anatomia

### 4.1 macOS (`data-janela="nativa"`)

- `titleBarStyle: "Overlay"`, `hiddenTitle: true` e `trafficLightPosition`
  `{ x: 22, y: 30 }` no `tauri.conf.json`. As medidas vêm dos prints do Tidal (2x):
  semáforo a 22pt da borda e centro a ≈29pt do topo; no tao 0.37 o botão fica a
  `y − 9` do topo com 14pt, então `y: 30` centra os semáforos em 28, a linha do
  toggle (16 de `padding-block` + 12).
- No macOS o trilho usa `padding-inline: var(--tl-space-lg)` (itens a 16pt, como no
  Tidal) e o cabeçalho `padding-block-end: var(--tl-space-sm)`, o que põe o topo
  do primeiro item em 64pt.
- O toggle (24×24, `--toggle-mac`) sai do fluxo do trilho: `position: fixed` a
  `--toggle-esquerda` (96pt) e 16pt do topo, ao lado dos semáforos, igual expandido e
  recolhido. Assim ele não define a largura do trilho. O cabeçalho do rail fica só como
  espaçador de altura.
- O toggle troca de glifo: `recolher` (`ArrowLeftToLine`, `|←`) expandido e `expandir`
  (`ArrowRightFromLine`, `|→`) recolhido. Não há giro por CSS. O desenho usa o tamanho
  `pequeno` do `Icone` (16px, `--tl-space-lg`) e a caixa de clique não muda.
- Trilho recolhido: `--tl-size-rail-collapsed` (72) = 16 + 40 + 16, sem borda
  (`border-inline-end: none`, como no Tidal), com o mesmo padding dos dois lados. Cada
  item é um quadrado de `--tl-size-sidebar-row` (40), com a mesma altura do expandido. O
  toggle fica dentro do trilho expandido (96 < 240) e fora do recolhido (96 > 72); os
  semáforos (fim em 82) passam da borda de 72.
- O item usa `padding-inline` de `(sidebar-row − ícone) / 2` (10) nos dois estados, então o
  glifo fica no mesmo ponto ao recolher; só o rótulo some.
- Recolhido, a `BarraNav` ganha `padding-inline-start: var(--recuo-nav)` (60) para a pílula
  começar depois do toggle fixo. As variáveis moram em `.casca[data-so='macos']`, em `App`.

### 4.2 Windows (`data-janela="custom"`)

- `decorations` é desligado no `setup` do shell, sob `#[cfg(windows)]`.
- `App.svelte` passa a três linhas: `auto minmax(0, 1fr) auto`.
  `BarraTitulo` ocupa `grid-row: 1` / `grid-column: 1 / -1`; trilho e conteúdo
  na linha 2; o reprodutor na linha 3.
- `BarraTitulo`: faixa de 32px (`--tl-size-player-action`), grade
  `auto minmax(0, 1fr) auto` com botão de 46×32 como os de janela e o glifo médio desenhado + o texto "Talune";
  `div.arrasto` vazia com `data-tauri-drag-region` e `BotoesJanela`. A fonte é
  `'Segoe UI Variable Text', 'Segoe UI', system-ui` a 12px; os botões usam os
  glifos de `'Segoe Fluent Icons'` (fallback `'Segoe MDL2 Assets'`). 32px em
  pixels CSS é o 32 DIP padrão do Windows 11 em qualquer escala. O Tauri 2 não
  oferece botões de janela nativos (issue tauri#4973), então os botões são
  próprios.
- `Sidebar` mantém o cabeçalho completo abaixo da barra de título: marca
  (`Simbolo`, link para `#/`) à esquerda e toggle à direita, com o mesmo glifo
  trocado (`recolher`/`expandir`) e o mesmo tamanho `pequeno`. Recolhida, marca e toggle dividem a mesma
  célula e trocam no `:hover`/`:focus-within`, como na `develop`.
- `BotoesJanela`: minimizar, maximizar/restaurar e fechar, com estado de
  maximizado lido por `onResized` mais uma leitura inicial no `onMount`.
- Ações do menu: entrar (`/auth`), sair (`auth_logout` aplicado em
  `sessaoAuth`), ir para (`talune:ir-para`), transporte do `Tocador` obtido por
  contexto e alternar a barra lateral.

### 4.4 Ciclo de vida da janela

- **Tema:** `"theme": "Dark"` na janela `main`, além do `color-scheme: dark` do CSS.
- **Tamanho inicial:** sem estado salvo, a janela abre com 85% da área útil do monitor
  (`Monitor::work_area`), centralizada (`retangulo_inicial` em `lib.rs`, testada). Com estado
  salvo, vale o estado. A janela nasce com `visible: false` e o `setup` a mostra depois de
  dimensionar e, no Windows, de remover a decoração, o que evita o piscar do frame nativo.
- **Persistência:** `tauri-plugin-window-state` com arquivo `window-state.json`, só com
  `SIZE`, `POSITION`, `MAXIMIZED` e `FULLSCREEN`. `VISIBLE` fica de fora para que fechar a
  janela e sair não faça o app abrir escondido; `DECORATIONS` fica de fora porque o shell
  controla isso no Windows.
- **Fechar oculta (macOS):** `CloseRequested` da janela `main` faz `prevent_close`, sai da tela
  cheia e oculta; o áudio segue no motor. `RunEvent::Reopen` sem janela visível (clique no
  Dock) a mostra de novo. Cmd+Q encerra o app. Windows e Linux fecham normalmente.
- **Arrasto no macOS:** faixa fixa de 30px no topo (`.arrasto-topo`, `data-tauri-drag-region`),
  como a do Tidal, mais a `BarraNav`. `acceptFirstMouse: true` deixa o primeiro clique chegar
  à página mesmo com a janela fora de foco (limite do `Overlay`, tauri#4316).

### 4.3 Rolagem do conteúdo

`.conteudo` é a região que rola (`overflow-block: auto`, `scrollbar-gutter: stable`) e
guarda a `BarraNav` e o `main`. A barra é `position: sticky` no topo, sem fundo próprio, e
o conteúdo passa por trás dos botões, como no Tidal. `main` não rola mais; o
`scroll-padding-block` da região reserva a barra no topo e o reprodutor embaixo.

## 5. Modelo de menu

`src/lib/janela/menuApp.ts` é puro e testável fora do DOM:

| Seção | Itens | Regra |
| --- | --- | --- |
| Sessão | Entrar com TIDAL, Sair | habilitado só no estado que o item representa |
| Ir para | Música `/`, Explorar `/search`, Feed `/feed`, Biblioteca `/library`, Ajustes `/settings` | rotas vêm de `ROTAS_MENU` e existem em `routes` |
| Reprodução | Tocar/Pausar, Próxima, Anterior | os três desabilitados sem faixa; o primeiro alterna o rótulo |
| Ver | Recolher/Expandir barra lateral | rótulo alterna e `marcado` espelha o estado recolhido |

Seções são quatro e nenhuma delas tem About ou Quit.

`src/lib/janela/menu.ts` é a ponte: monta `Menu`, `Submenu`, `MenuItem` e
`CheckMenuItem` do `@tauri-apps/api/menu` a partir do modelo, abre com
`LogicalPosition` ancorada no `getBoundingClientRect()` do botão e fecha o menu
anterior antes de abrir o próximo, para não vazar handle do lado Rust.

## 6. Capabilities

`src-tauri/capabilities/main.json` continua travada pelo teste
`capability_grants_exactly_the_declared_commands`: só comandos de aplicação.

`src-tauri/capabilities/window.json` é nova e cobre apenas as duas permissões
de janela e menu usadas pela barra de título:

- `core:window:default`
- `core:window:allow-close`
- `core:window:allow-minimize`
- `core:window:allow-toggle-maximize`
- `core:window:allow-start-dragging`
- `core:menu:default`
- `core:event:default`

O teste `window_capability_grants_only_core_permissions` recusa qualquer
permissão fora de `core:` nesse arquivo, para ele não virar porta de comando de
aplicação.

## 7. Tokens

Só token `--tl-*`, propriedade lógica, `<style>` scoped, classe em português:

| Uso | Token |
| --- | --- |
| altura da barra | `--tl-size-player-action` (32px) |
| largura de cada botão de janela | `calc(var(--tl-space-xxxl) - var(--tl-space-xxs))` (46px) |
| glifo do botão de janela | `calc(var(--tl-space-sm) + var(--tl-space-xxs))` (10px) |
| toggle no macOS | `calc(var(--tl-space-lg) + var(--tl-space-sm))` (24px) |
| área do hamburger | `--tl-size-player-action` |
| folga dos semáforos no macOS | `calc(var(--tl-space-lg) + var(--tl-space-xxl))` |
| hover de botão | `--tl-color-overlay-hover` |
| fechar no hover | `--tl-color-danger` sobre `--tl-color-background` |

Nenhum `px`, `rem`, `em`, hex ou `oklch` literal entrou; `lint:css` cobre os
`<style>`.

## 8. Aceite

- `client_info` devolve `plataforma` igual a `std::env::consts::OS`.
- `App` renderiza `data-janela="nativa"` no macOS e `"custom"` no resto.
- Exatamente uma região `data-tauri-drag-region`, sem filho interativo.
- Menu com quatro seções, sem About/Quit, com transporte desabilitado sem faixa
  e rótulos que acompanham o estado.
- Rotas do menu existem em `src/lib/router/routes.ts`.
- `capability_grants_exactly_the_declared_commands` continua verde e a nova
  capability só concede `core:*`.
- `npm run check`, `npm run test`, `npm run lint:css`, `npx stylelint
  "src/styles/*.css"`, `cargo fmt --all --check` e `cargo test` verdes.

## 9. Pendências

- Cliques reais nos controles de janela em Windows não foram validados: a
  validação desta fatia é de gate, sem `npm run tauri dev`.
- Semáforos do macOS com `Overlay` não foram conferidos em tela.
- About e Quit: fora por decisão. About depende de metadados de build e Quit
  duplica `auth_logout` + fechar; nenhum dos dois entra sem pedido.
- Snap Layouts do Windows: o botão maximizar é HTML, então o hover não aciona o
  `HTMAXBUTTON`. Resolver exige `WM_NCHITTEST` no lado Rust.
- Linux e `outro` desenham `BarraTitulo` mas continuam com a decoração nativa:
  o `set_decorations(false)` está sob `#[cfg(windows)]`, como pedido nesta
  fatia. Enquanto a decisão não for tomada, o Linux tem frame do sistema e
  barra própria ao mesmo tempo.
- Arrastar, duplo clique para maximizar e o menu nativo dependem de
  `core:window:allow-start-dragging` e `core:menu:default`; sem elas a barra
  desenha mas não arrasta.
