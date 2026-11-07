# Changelog

Todas as mudanças notáveis deste repositório. O formato segue Keep a Changelog.
A versão é a do artefato; a wire é do `talune-protocol` (ADR 0003 da raiz).

## [Unreleased]

### Changed

- Fora do app (navegador em `localhost:1420`), o `PlayerBar` deixa de assinar eventos e consultar o motor: o pill não mostra mais o `TypeError` de `invoke` e fica no estado ocioso compacto. Dentro do app, uma falha real do motor continua aparecendo.

- Pill flutuante do reprodutor: deixa de ter linha própria na grade e passa a flutuar sobre o conteúdo (`grid-column: 2`, `align-self: end`). O trilho e a área de conteúdo vão até o rodapé, sem o buraco escuro sob o trilho, e o `main` reserva espaço no fim para a pill não cobrir a última linha. A barra compacta segue no rodapé inteiro.

- O toggle do macOS voltou a receber cliques: a `BarraNav` sticky, com o mesmo `z-index`, ficava por cima dele no rail recolhido. Ele agora usa `--tl-z-overlay`.

- Rail: o toggle volta a trocar de glifo (`recolher`/`expandir`) em vez de girar.
  No macOS, semáforos em `{ x: 22, y: 30 }` e itens a 16pt, medidos no Tidal; o toggle fica fixo ao lado dos semáforos, fora do fluxo do rail, e o glifo do item não se move ao recolher. O rail recolhido perde a borda e tem o mesmo padding nos dois lados. Fora do macOS recolhido, a marca
  ocupa o lugar do toggle e ele reaparece no hover ou foco, como na `develop`.
- Barra de título só no Windows (não no navegador nem no Linux), em 32px, com
  fonte Segoe UI Variable e botões de 46×32 com glifos Segoe Fluent Icons.
- Glifos do toggle: `recolher` usa `ArrowLeftToLine` e `expandir` usa `ArrowRightFromLine`. O desenho do toggle ficou menor (16px), com a caixa de clique igual.

- A `BarraNav` e o `main` rolam na mesma região (`.conteudo`): a barra fica grudada no topo, sem fundo preto, e o conteúdo passa por trás dos botões, como no Tidal.

### Added

- Home com abas `For you`, `Editorial` e `Uploads` sobre `catalog_home`.
  `catalogHome({ feed? })` repassa o feed 1:1 e o DTO continua sem segredo. O
  fake do shell responde por feed; `uploads` e feed desconhecido devolvem
  `invalid_request`. `Home.svelte` pinta herói e trilhos da aba ativa, mostra
  selo só do campo `quality`, ver-tudo só com `next_cursor` e transforma
  `requires_session` em convite. Spec em
  [docs/specs/2026-11-07-home-abas.md](docs/specs/2026-11-07-home-abas.md).
- Deep link `tidal://`: o Talune registra o esquema (`tauri-plugin-deep-link`), traz a janela para a frente e abre `/detail/<id>?tipo=<tipo>` para `track`, `album`, `artist`, `playlist`, `mix` e `video`. Query e segmentos extras são descartados e links inválidos são ignorados. Spec em `docs/specs/2026-11-06-deep-link-tidal.md`.

- Janela: abre com 85% da área útil e centralizada na primeira vez, lembra posição, tamanho,
  maximizado e tela cheia (`tauri-plugin-window-state`), fecha ocultando no macOS (Dock reabre)
  e declara `theme: Dark`. Faixa de arrasto de 30px no topo e `acceptFirstMouse` no macOS.

- Janela personalizada fora do macOS: `src/components/janela/BarraTitulo.svelte`
  (hamburger de 32px, texto "Talune", região `data-tauri-drag-region` e controles) e `BotoesJanela.svelte`
  (minimizar, maximizar/restaurar e fechar, com estado de maximizado por
  `onResized`).
- `src/components/Simbolo.svelte`: marca ondulada do produto em SVG, uma única
  fonte do `path` para a barra de título e o cabeçalho do rail.
- `src/lib/janela/`: `plataforma.svelte.ts` (sistema vindo de `client_info`),
  `controles.ts`, `menuApp.ts` (modelo puro do menu, quatro seções, sem
  About/Quit), `menu.ts` (ponte para `@tauri-apps/api/menu` com
  `LogicalPosition` e fechamento do handle anterior) e `navegacao.ts`
  (`talune:ir-para`).
- `src/lib/barraLateral.svelte.ts`: estado compartilhado do recolhido, usado
  pelo `Sidebar` e pelo menu.
- `src-tauri/capabilities/window.json`: capability separada com apenas
  `core:window:*` de janela, `core:menu:default` e `core:event:default`.
- `ClientInfo.plataforma` (`std::env::consts::OS`) no shell e em `src/lib/ipc/types.ts`;
  `plugin-os` recusado para não duplicar a fonte de verdade.
- Glifos `menu`, `minimizar`, `maximizar`, `restaurar` e `fechar` no `Icone`.
- Meio entre setas e busca arrasta a janela no mac (`div.arrasto` vazia com
  `data-tauri-drag-region`, sem filho interativo). Padding da barra (`nav`,
  grupos e lateral) também arrasta: a região vale só no elemento marcado,
  então botões e campo continuam clicáveis (doc oficial do Tauri).

- Barra de navegação acima do router: `BarraNav`, `BotaoHistorico`
  (`history.back`/`history.forward`), `CampoBusca` (`role="search"`, `kbd`,
  escopo estático "Tudo") e `ContaNav` (avatar ou Entrar, sem nome inferido e
  sem credencial). O envio do campo só abre `#/search`. Não chama catálogo.
- Barra do player em `src/components/player/`: `PlayerBar`, `FaixaAtual`,
  `Controles`, `Progresso`, `Volume`, `SeloQualidade` e `BotaoIcone`. Seek e
  volume usam `<input type="range">`. Controles sem contrato ficam
  `disabled` com `aria-disabled` e `title`. Sem selo, sem título inventado:
  vazio mostra "Nada tocando"; com faixa, o `trackId`.
- Comandos Tauri 1:1 com o wire já no dispatch: `queue_previous`, `queue_stop`,
  `player_seek`, `player_volume`, `queue_track`, `queue_shuffle`,
  `queue_unshuffle`, `quality_set`, `exclusive_set`, `devices_list`,
  `device_select`, `queue_get` e `queue_set`. `queue_track` devolve só o id
  pedido. `QueueStatus` ganha volume, trava, repeat, rótulo de qualidade,
  origem, erro e buffering quando o status traz o campo; ausência fica `null`.
- Classe `Tocador` em `src/lib/tocador/Tocador.svelte.ts`, com contexto, máquinas
  da fatia 1 e assinatura de `talune://queue-status`.
- Pin de `talune-protocol` no shell sobe de `0.10.0` para `0.11.0` para
  compilar contra o checkout irmão. A UI não passa a interpretar metadados.

- `src/lib/tocador/`: máquinas puras da barra (`maquinaSeek`, `geometriaSeek`,
  `maquinaVolume` com `nivelPorRoda`/`nivelPorTecla`, `ponteiro` com relógio
  monotônico, `tempo` com `m:ss`/`h:mm:ss`) mais `index.ts`, com 29 testes
  Vitest em ambiente `node` (28 casos da spec mais reexporto de
  `formatarTempoMs`). Sem componente, sem CSS, sem comando Rust.
- `src/components/Sidebar.svelte` e `Icone.svelte`: trilho lateral com marca,
  ícones, Coleção em accordion (só logada), rodapé com Entrar (só deslogada) e
  Ajustes. `stylelint.config.js` e `npm run lint:css` para o CSS global.
- `src-tauri/src/engine.rs`: comandos Tauri sobre o named pipe real do
  `taluned-win`, com timeout, erro tipado e mapeamento para DTOs sem segredo.
  Fake em memória só com `TALUNE_FAKE=1`.
- `src/lib/ipc`: wrappers tipados dos oito comandos e `onQueueStatus` para
  `talune://queue-status` emitido pelo pipe.

- `engine/taluned-win`: composition root do Windows em crate separada do shell,
  sem `tauri-build`. Liga `talune-engine-dispatch`, `talune-audio-sidecar` e
  `talune-audio-secret`: lock por primeira instância do pipe, loop de aceitação
  e encerramento limpo. Empacotamento via `externalBin` fica para frente
  própria.
- `engine/taluned-win`: `Player` real com `TidalResolver` e sessão do cofre
  DPAPI via bridge `Secret`/`String` no root. `ClosedResolver` removido; sem
  sessão válida o binário recusa subir.
- `src-tauri/tauri.conf.json` + `scripts/build-sidecar.mjs`: sidecar
  empacotado via `externalBin` (`binaries/taluned-win-<triple>.exe`, nunca
  commitado), `tauri build` gera exe + MSI + NSIS em GNU.
- `engine/src/mac.rs`: composition root macOS in-process (`MacEngine`,
  `CoreAudioPort`), sem pipe/daemon/spawn; validação em hardware pendente.
  `apple/secret` (Keychain) ainda não consumido pelo shell.
- `src/styles/`: base CSS em camadas (`@layer tokens, base, utilities`) com
  import único em `main.ts`. `tokens.css` e `fonts.css` são gerados;
  `theme.css` guarda só os derivados com consumidor (`--tl-size-focus-offset`
  e `--tl-size-hairline`), `base.css` traz o reset e `utilities.css` traz
  `.tl-visualmente-oculto`.
- `.agents/skills/talune-css`: skill local com as regras de CSS do cliente —
  camadas, nomenclatura de token e de classe em português, `<style>` scoped do
  Svelte 5, `@scope` só para conteúdo projetado, isenção dos arquivos gerados e
  método de hash da própria entrada no `skills-lock.json`.
- `engine/src/mac.rs`: `MacEngine::start` tolerante sem sessão (tokens vazios,
  `eprintln` e segue deslogado, como o `run()` do Windows) e dispatcher com
  `with_login(LoginManager)`; sem pipe, sem daemon, sem spawn.
- `src-tauri/src/engine.rs` + `src-tauri/Cargo.toml`: `request()` no macOS via
  `MacEngine::dispatch` in-process (tradução `ProtocolError` para
  `EngineError`); Windows segue no pipe e outra plataforma responde
  `engine_unavailable`. Dependência `taluned-win = { path = "../engine" }` só
  em `cfg(target_os = "macos")`.
- `src-tauri/src/commands/mod.rs`: `auth_autorizar_embutido` com fake-first
  (`TALUNE_FAKE=1` curto-circuita antes do engine) e `MacEngine::start()`
  pulado no fake, sem tocar Keychain nem rede.
- `src/App.svelte` e `src/routes/*.svelte`: classes do shell em português
  (`casca`, `cabecalho`, `marca`, `navegacao`, `rodape`, `rota`, `nota-rota`,
  `lista-boas-vindas`) com `<style>` scoped mínimo, só sobre token, sem UI
  nova. `App.svelte` tem atalho de teclado "Pular para o conteúdo" usando
  `.tl-visualmente-oculto`.
- `repeat_set` no shell e `allow-repeat-set` na capability: o comando já existia
  no protocolo, no despacho e no player, faltava a ponta Tauri. `QueueStatus`
  ganha `qualityTier`, mapeado de `status.quality_tier`.
- Glifo `reticencias` (`Ellipsis` do Lucide) em `Icone.svelte` para o botão
  "Mais ações" da barra.
- Rota Biblioteca ganha a ação primária real "Embaralhar e tocar"
  (`Tocador.tocarBibliotecaEmbaralhada`, com trava e erro anunciado); o resto
  da tela segue placeholder.
- `Botao` comum ganha a propriedade opcional `desabilitado`.

### Changed

- Janela `main` com `titleBarStyle: "Overlay"` e `hiddenTitle: true` (efeito
  só no macOS) e capabilities `["main", "window"]`. `decorations` segue padrão:
  no Windows a decoração é desligada no `setup` do shell
  (`set_decorations(false)` sob `#[cfg(windows)]`).
- `main.ts` monta o `App` depois de `plataforma.carregar()`, por promise
  encadeada e sem top-level await.
- `plataforma` ganha `emTauri`, verdadeiro só quando `client_info` responde. No
  navegador (`localhost:1420`, sem Tauri) o IPC falha, `emTauri` fica falso e a
  casca não desenha `BarraTitulo` nem herda `data-janela="custom"`: cai no
  mesmo grid do macOS, sem botões de janela mortos.
- `App.svelte` passa a três linhas quando `data-janela="custom"` e escuta
  `talune:ir-para` para navegar por `push`.
- `Sidebar` recupera o cabeçalho fora do macOS (marca `Simbolo` linkando `#/` e
  toggle à direita, com troca por `:hover`/`:focus-within` na rail recolhida) e
  usa `barraLateral` em vez de estado local. No macOS o cabeçalho segue só com o
  toggle, ancorado à esquerda pelo `padding-inline-start`, atrás dos semáforos.

- Player oficial passa a ser a barra compacta: `PADRAO` em
  `lib/ipc/modoTocador.svelte.ts` vira `compacta`; variante gravada continua
  vencendo.
- `PlayerBar` segue o mock `player-bar.html`: três zonas, um único play grande
  no centro; o play da biblioteca vira `icon-button` no slot do coração.
  Repetição fiada com `aria-pressed` e ciclo `Off → All → One`. `SeloQualidade`
  ganha as variantes de tier sobre `--tl-color-quality-*`.
- Zona da faixa segue a referência visual do TIDAL: capa + título/origem +
  coração (desabilitado, favoritar chega com o contrato novo) + reticências
  ("Mais ações", desabilitada, menu de ações ainda não existe). O play da
  biblioteca sai da barra e vira a ação primária da rota Biblioteca.
- `Sidebar` deixa o accordion: a Coleção vira heading e lista direta, como
  `rail.html`, mantendo teclado, `aria-current` e modo recolhido. Título de
  grupo conferido contra `.rail-heading` do mock, sem divergência.

### Fixed

- `commands::exclusive_set` restaurado no `mod.rs`: havia sido removido
  enquanto seguia registrado em `lib.rs`, `COMMANDS` e capability, quebrando a
  compilação do shell.

## [0.1.0] - 2026-11-04

### Added

- Repositório criado com branch `develop` e versão `0.1.0`.
- Frontend Vite 8 com Svelte 5 (runes) e TypeScript, sem SvelteKit e sem SSR.
- `svelte-spa-router` 5.1.1 com roteamento por hash e tabela de rotas tipada.
- Sete rotas vazias: auth, home, busca, biblioteca, detalhe, fila/playback e
  settings.
- Focus manager por `data-focus-key`, preparado para D-pad.
- `src-tauri` com Tauri 2, CSP declarada e capability por comando.
- Comando `client_info`, único comando exposto, sem campo de segredo.
- Consumo dos tokens do `talune-design` com lock SHA-256 e teste de
  sincronização.
- Testes de contrato de rota, de sincronização de token e de tripwire de
  segredo.

### Security

- Nenhum segredo cruza para o WebView: a capability da janela concede apenas
  `allow-client-info` e a CSP não abre `connect-src` para a rede.
- Hambúrguer da barra do Windows no tamanho do TidalFast: botão de `32px` para `28px` (`calc(var(--tl-space-xl) + var(--tl-space-xs))`) e glifo de `20px` para `18px` (novo `tamanho="medio"` no `Icone`, linhas de 12px como as do Fast). A barra segue com `32px` de altura.

- Teto da coluna de conteúdo igual ao TIDAL/TidalFast: `--tl-size-content-max` passa de `90rem` para `93.75rem` (1500px) e `--tl-size-queue-panel` de `22.5rem` para `21.875rem` (350px), via `npm run sync:tokens`. Nenhum literal novo no cliente; a subtração da fila chega com a fatia da fila (spec `docs/specs/2026-11-07-main-content-max.md`).

