# Changelog

Todas as mudanças notáveis deste repositório. O formato segue Keep a Changelog.
A versão é a do artefato; a wire é do `talune-protocol` (ADR 0003 da raiz).

## [Unreleased]

### Added

- Rota `/view-all` e "Ver tudo" da Home por `catalog_more`: cada seção com `next_cursor` abre a listagem real em grade de `Cartao`, partindo dos itens já carregados da seção e paginando por cursor com "Carregar mais"; a seção `mix_list` vai direto a `/library/mixes`. Spec `2026-11-10-heroi-capa-tocador-preenchido-e-ver-tudo.md`.
- `HeroContinuar` recebe `tipo` e sempre mostra o espaço da capa, com o glifo do tipo (álbum, artista, playlist, faixa, vídeo) quando não há imagem ou ela falha.

- `Ver tudo`: link/botão de texto compartilhado por trilhos e grades, com link
  quando há destino e botão quando há ação, usado por Home, Explorar, Detalhe e
  `GradePaginada`.
- Hub `/library` em carrosséis: cinco `Trilho` (Adições recentes por `library_recent_albums`; Artistas, Álbuns, Músicas e Playlists por `library_query` com `sort: "added"` e limite 10), com título só para leitor de tela, setas de `SetaNavegacao` e ver-mais do `VerTudo`; `h1` só para leitor de tela, sem hero nem abas. O ver-mais abre `#/library/recentes` ou `#/library/<grupo>/tudo` (rota `/library/:colecao/tudo`, mesma página de `/library/:colecao`). Mixes e rádios viram link para `/library/mixes`; Vídeos, Compras, Salvar para depois e Baixados ficam fora dos carrosséis, sem dado simulado. Spec `2026-11-09-colecao-hub-e-playlists-na-barra.md`.
- Wire 1.22 no cliente: comando `collection_feed` (crate `talune-protocol`
  0.20.0), 1:1 com `collection.feed`, e `/feed` deixa de ser placeholder. A
  rota mostra só novidades de quem o usuário segue, agrupadas em Este mês, Mês
  passado e Anteriores, com selo "Novo" por entrada e total de não vistos no
  cabeçalho; sem sessão vira convite de login, não erro. Cartões reaproveitam
  `Cartao`, capas pelo molde `images` do contrato e abrir/tocar passam pelo
  detalhe e pela fila existentes. Spec `2026-11-10-feed-novidades.md`.
- Explorar como hub de descoberta (2026-11-10). O shell expõe `catalog_explore` (`limit`, `country`, `locale`), 1:1 com `catalog.explore` (wire 1.19), com DTO `CatalogHomePage`, fake de três seções (`new_releases`, `top_hits`, `videos`), permissão `allow-catalog-explore` e erro de contrato próprio. `/explore` passa a ser a hub: cabeçalho com a fronteira do Feed, pílulas com o título de cada seção para rolar na página, um trilho por seção na ordem do core, cartões de álbum, artista, playlist e faixa, vídeo em moldura 16:9 sem capa inventada e sem ação, convite para o que exige sessão, e estados de carregando, erro e vazio. Gêneros, humores, décadas, HiRes/Masters e "Ver tudo" ficam como pendência de contrato, sem link morto. Spec `2026-11-10-explorar-hub-de-descoberta.md`.

- Accent do sistema no macOS (2026-11-09). O shell lê `NSColor.controlAccentColor` no `setup` e no foco da janela principal, publica `talune://accent` e responde `accent_sistema` com `#RRGGBB`; a regra de contraste (WCAG, 3:1 contra o fundo mais claro do app) fica no Rust e cai para o accent do design quando a cor do sistema é ilegível. O modo é lido de `AppleAccentColor` nos `NSUserDefaults`: sem a chave (Multicolor/automático) nada é publicado e o app fica no teal; com cor específica, a cor é herdada. A UI escreve `--tl-accent-sistema` e o tema deriva `--tl-accent-efetivo`, usado no trilho de navegação, nas abas segmentadas e nos filtros; `--tl-color-accent` não muda de valor. No Windows a leitura passa a ser `UISettings.GetColorValue(UIColorType::Accent)` (feature `UI_ViewManagement`); Linux e navegador seguem no accent do design. Spec `2026-11-09-accent-do-sistema.md`.
- Wire 1.21 no cliente: comando `collection_mixes` (crate `talune-protocol` 0.19.0), 1:1 com `collection.mixes`, e rota `/library/mixes` com grade de cartões playlist por seção `mix_list`, paginação por cursor com "Carregar mais", capas pelo esquema local e detalhe/toque existentes. A hub linka a página nova e a entrada `mixes` sai do "Em construção"; sem seção de rádio. Spec `2026-11-09-mixes-pagina.md`.
- Wire 1.20 no cliente: comandos `library_history` e `library_recent_albums` (crate `talune-protocol` 0.18.0), evento `talune://library-history-changed` no Windows/macOS e mocks do navegador. A fila mostra o histórico por execução, da mais antiga para a mais recente, com cursor e recarga pelo evento. Adições recentes virou uma grade única de álbuns paginada por offset; álbuns salvos abrem o detalhe completo e álbuns só com faixas curtidas abrem `/library/recentes/:albumId`, com cabeçalho pelo catálogo, somente as faixas devolvidas, corações e reprodução com origem tipada. Specs `2026-11-09-painel-fila.md` e `2026-11-09-colecao-hub-e-playlists-na-barra.md`.
- Painel da fila com histórico e reordenação (2026-11-09): três seções (Histórico, Tocando agora, A seguir) derivadas de `queue.get`, com a faixa atual rolada para o topo ao abrir; hoje o histórico é só o das faixas anteriores do snapshot, e a lista completa depende de método novo do core. Cada linha ganha um botão de ações (`bx-dots-horizontal-rounded`) que abre o `MenuContexto` com tocar, mover para cima/baixo, remover da fila, ir para o álbum e ir para o artista. As próximas reordenam por arrasto (pointer events, indicador de soltura, Esc cancela) ou por Alt+↑/↓ com aviso em região `aria-live`; a UI envia `queue.set` com a nova ordem, o mesmo índice e a origem, e recarrega `queue.get`. Spec `2026-11-09-painel-fila.md`.
- `SetaNavegacao`: seta de voltar/avançar compartilhada pela barra de navegação e pelos trilhos, com foco visível e transição só sem `prefers-reduced-motion: reduce`.
- `Icone` `reticencias-arredondadas` (`bx-dots-horizontal-rounded`); `reticencias` segue em `bx-dots-horizontal`.
- Coleção em hub e playlists na barra (2026-11-09): `/library` vira hub em grade de atalhos para todas as coleções, com contagem de `library.stats` quando existe; Mixes e rádios, Vídeos, Compras, Salvar para depois e Baixados seguem no estado "Em construção". Nova rota `/library/recentes` mostra uma seção por tipo (álbuns, artistas, faixas e playlists), cada uma com `library_query` e `sort: "added"` e limite pequeno, sem mesclar tipos. Playlists ganham seção própria na barra com capa quadrada via `urlDaCapa` e `imageId`, placeholder sem imagem e só a capa quando recolhida; `libraryPlaylists` lê `library.query` com `kind: playlists`. Spec `2026-11-09-colecao-hub-e-playlists-na-barra.md`.
- Modo navegador de desenvolvimento: com `npm run dev` e sem `window.__TAURI_INTERNALS__`, o `mockIPC` de `@tauri-apps/api/mocks` responde aos comandos com dados de teste e eventos simulados, permitindo inspecionar a UI no Chrome. Ativa só em `import.meta.env.DEV`; o build de produção não inclui o mock. Spec `2026-11-09-modo-navegador-dev.md`.
- Herói da Home com o último conteúdo ouvido: comando `library_recents` (1:1 com `library.recents`) e `itemDoUltimoOuvido`; sem histórico, cai no item do TIDAL. Spec `2026-11-09-hero-ultimo-ouvido.md`.
- Tamanho inicial da janela: o teto de 1280×800 vale em pontos e é convertido pela escala do monitor, corrigindo a abertura estreita em Retina.
- Ponte de eventos no macOS: tarefa no `setup` assina `Player::subscribe` e `Dispatcher::subscribe_events` e reemite `talune://queue-status`/`talune://queue-changed` pelo mesmo mapeamento do Windows, com `Lagged` refazendo o `status`; `library.recentsChanged` vira `talune://library-recents-changed`. Evento sem comando novo.
- `observe_player_event` passou a rodar em produção no mac e no root do Windows, gravando Recentes ao fim de faixa em `spawn_blocking`.
- Origem da fila na barra do player: `QueueStatus`/`QueueView` carregam o `QueueSource` tipado (`kind`, `title`, `item_type`, `item_id`) e exibem `♪ Músicas`, `♪ Busca`, `◉ <título>` ou `♪ <título>` abaixo do artista, com link para a página quando o item é tipado; `queue_play`, `queue_play_list`, `queue_play_shuffled` e `queue_set` recebem `source`, e Home, Detalhe, Busca e Biblioteca enviam a origem da intenção. Sem `source`, a linha não aparece.
- Discografia do artista em página própria: "Ver tudo" de `top_tracks`, `albums`, `singles` e `compilations` navega para `#/artist/<id>/<secao>`, com total do core, `catalog_more` paginado por `next_cursor`, botão "Carregar mais" com `IntersectionObserver`, estados de esqueleto, erro com retry e vazio; "Lançamento recente" destaca o item de `albums` ou `singles` com `release_date` nos últimos 90 dias.
- Comando `catalog_more` no shell e na capability, 1:1 com `catalog.more`, e campo `total` em `CatalogDetailSection`.
- Coleção real na biblioteca:
  - Comandos `library_query` (`kind`, `limit`, `offset`, `sort`), `library_stats` e `library_sync` (`mode`), 1:1 com o wire, com DTOs sem segredo e permissões na capability.
  - Rotas `/library/:colecao` para Álbuns, Artistas (perfis seguidos), Faixas e Playlists, com paginação incremental, ordenação do contrato, estados de carregando/erro/vazio e "Sincronizar" com as estatísticas devolvidas.
  - Sidebar lista as nove áreas da Coleção na ordem do dono, cada uma com ícone próprio, e mostra as contagens de `library.stats`. Mixes e rádios, Playlists, Álbuns e Faixas ficam visíveis; as outras cinco abrem em "Ver mais opções"/"Ver menos", com `aria-expanded`, `aria-controls` e preferência local em `talune.colecao-expandida`. Rota ativa numa área oculta abre o grupo sem gravar a preferência.
  - Páginas "Em construção" para Mixes e rádios, Vídeos, Compras, Salvar para depois e Baixados, sem dado simulado.
  - Tocar faixa da Coleção envia `source { kind: "library", title: "Músicas" }` ao `play`.

- Painel lateral da fila: abre pelo botão Fila do player e por Ctrl+Shift+F; lista vinda de `queue.get`/`queue.changed`, com faixa atual destacada, metadado, link do álbum com `?faixa=`, origem, contagem, pular com `play { tracks, index }` e "Limpar fila" via `queue.set` vazio com diálogo de confirmação. "Salvar como playlist" fica oculto porque o contrato não tem método.
- Evento `talune://queue-changed` no shell, com `length` e `index`, e `durationMs` no `TrackRef`; `QueueView` ganha `sourceKind`, `sourceItemType` e `sourceItemId`.
- Favicon do navegador: `public/favicon.svg`, `favicon.ico` (16/32/48) e `apple-touch-icon.png` do brandkit, ligados por `<link>` no `index.html`. Antes a aba ficava sem ícone.

- Lacunas do player (wire 1.16):
  - Comandos novos `mute_set` e `queue_play_list` no shell e nas capabilities.
  - Mudo com toggle honesto via `mute_set`, sem armazenar volume anterior na UI e funcionando com saída travada.
  - Tocar lista com uma chamada só (`queuePlayList` → `play { tracks, index }`).
  - Repeat com três estados visuais (`Off`, `All`, `One`), ícone `repetir-1` para `One` e `aria-label` descritivo. Ciclo configurado pelo `hello.repeat_modes`.
  - Configurações marca a qualidade pedida vinda de `quality_requested`.
  - Opções de qualidade mapeadas a partir de `hello.qualities`.
  - Trava de volume com motivo no popover (`exclusive`, `forced`).
  - `parse_track_id` aceita apenas ID numérico.
  - `apply_event` mescla `volume` e `muted` de `playback.state`.

### Fixed

- "Ver tudo" da Home apontava para `#/search`; agora abre a listagem da seção (ou `/library/mixes` na seção de mixes).
- O herói da Home perdia a capa quando o item não tinha imagem resolvível ou quando a imagem falhava; o espaço da capa agora é fixo.
- Accent do sistema no modo automático do macOS (2026-11-10). Em Multicolor, `NSColor.controlAccentColor` devolve o fallback `#007AFF` da cor de catálogo `System controlAccentColor`, que não é o teal do Talune nem o azul atual do macOS (`#0091FF` no macOS 27); o app aplicava esse azul e parecia bug. O shell passou a detectar o modo pela ausência de `AppleAccentColor` nos `NSUserDefaults` e, no automático, remove `--tl-accent-sistema` para o tema cair em `--tl-color-accent`. Com cor específica nada muda: a cor continua sendo herdada, com o mesmo limiar de contraste de 3:1. Spec `2026-11-09-accent-do-sistema.md`.

### Changed

- Botões do tocador (`Controles`, `PlayerPill`, `PlayerBar`) e o volume usam glifo preenchido (`bxf`); nenhum ficou em outline.
- `/library/mixes` e `/view-all` não mostram título nem descrição visíveis; o `h1` fica só para leitor de tela com `data-focus-key`.
- Explorar sem cabeçalho: saem o sobretítulo "Descobrir", o `h1` visível e o
  texto introdutório da página, e saem também o `h2` e o subtítulo de cada
  seção. A página vai direto ao conteúdo: uma única fileira de pílulas como
  navegação/âncora e os cartões em seguida, sem repetir o título da seção. O
  `h1` continua no DOM só para leitor de tela, com o foco da rota.
- "Ver tudo" vira link de texto no `VerTudo` compartilhado: menor que as setas
  do trilho, sem padding nem borda, com sublinhado só no hover, foco visível e
  nome acessível por seção ("Ver tudo em <seção>"). Home manda `#/search`
  quando o core devolve `next_cursor`; no Detalhe, as seções da discografia e
  "Ver todos" das mais tocadas passam a rota da seção em vez de callback.
- Setas dos trilhos andam exatamente um cartão por clique: o passo passa a ser
  a largura de um cartão mais a folga, medido no DOM (`getBoundingClientRect`
  do primeiro item e `columnGap`) e recalculado em resize, com o deslocamento
  travado nas bordas nos dois sentidos e `auto` em vez de `smooth` quando o
  sistema pede menos movimento. Antes cada clique andava uma página inteira.
- Painel da fila: sai a borda do painel (ancorado e sobreposto), saem a duração e o número de posição de cada linha, e confirmar "Limpar fila" fecha o painel direto (grava `talune.fila-aberta` como `false`) em vez de recarregar a lista vazia. `ItemFila` ganha `artistaId`; `definirFila` aceita a origem.
- Shell: a barra do player compacta ganha linha própria no grid da casca (linha 2; linha 3 com a barra de título do Windows), e trilho, conteúdo e fila terminam no topo dela. Saem `--fila-recuo`, o padding do trilho, a margem do conteúdo e o padding do `main` que compensavam a altura da barra; a pill segue sobrepondo o conteúdo. A sobreposição da fila atrás da barra não reproduziu em Chrome headless antes da mudança (a margem já compensava a altura medida); a linha própria remove a dependência dessa medição. Spec `2026-11-09-player-pill.md`, seção 11.
- Setas dos trilhos de cartões usam `SetaNavegacao`, o mesmo ícone, tamanho e estilo das setas da barra de navegação; `BotaoHistorico` deixa de ter CSS próprio de botão. O grupo `Segmentado` do trilho e `BotaoSegmentado` das abas da Home não mudam.
- Modo navegador de dev: `queue_set` só zera a posição quando a faixa atual muda, como o core; `queue_play_list` e `queue_play_shuffled` continuam reiniciando.
- A seção "Coleção" da barra lateral passa a listar só Adições recentes, Artistas, Álbuns e Músicas; o título vira link para a hub em `/library`. Saem o botão "Ver mais opções"/"Ver menos", o grupo expansível, `colecaoExpandida` e a preferência `talune.colecao-expandida`.
- Player pill central: a variante `completa` do `PlayerBar` passa a ser uma
  pill de três zonas, com transporte à esquerda, LCD (capa, título, artista,
  álbum e origem) no centro e selo, fila, volume e ações à direita. O progresso
  vira trilho fino na borda inferior, com tempos no hover/foco, e a pill
  responde a três larguras por container query `tocador-pill` (largo, médio e
  mini-pill), sem alterar a barra compacta. O selo de qualidade continua sempre
  visível com faixa.
- O trilho de cartões volta a paginar por botões: anterior e próximo ficam
  acima do trilho, à direita do título, no mesmo controle segmentado das abas
  For you, Editorial e Uploads (`Segmentado` e `BotaoSegmentado`, extraídos da
  Home). As setas sobrepostas saem, e a roda/trackpad deixam de ser
  convertidos em rolagem horizontal com `preventDefault`; fica a rolagem
  nativa do overflow, com a paginação por `scrollTo({ left, behavior })` e
  `smooth` só sem preferência por menos movimento. `deslocamentoDaRoda` e seu
  teste saem.
- Configurações/Capas perde o seletor de qualidade (`cover.quality`): a capa passa a usar sempre a qualidade máxima, estática e animada, e fica só o interruptor `capas.animadas` (`cover.animated`). A busca de Configurações não oferece mais a entrada. `cover_quality_get`, `cover_quality_set`, o DTO `CoverQuality` e a chave `CoverQualityId` saíram do shell, da capability e do IPC; o core ainda aceita `cover.quality`, depreciada na wire 1.19.
- Sidebar: o `aria-controls` do grupo "Ver mais opções" usa id único por instância via `$props.id()`, e o teste cobre rota oculta ativa, "Ver menos" e a reabertura ao navegar para outra rota oculta.
- `BotaoSegmentado` exige `rotulo` no tipo, para o botão nunca ficar sem nome acessível quando não tem `texto`.
- Trilho: paginação por `scrollTo({ left, behavior })`, com `smooth` só sem `prefers-reduced-motion`; `rolagemMaxima`, `limitarRolagem`, `destinoDaPagina` e `podeRolar` saem junto com os testes.
- `SettingSelect` sai por não ter consumidor; Configurações não usa mais o componente.
- Filtros da busca viram abas com contagem por categoria, estado sem resultado
  na categoria e `tipo` na querystring (`/search?q=...&tipo=artists`). O clique
  não refaz a busca: as quatro categorias vêm na mesma resposta e a filtragem é
  de exibição.
- Busca ganha o escopo do contrato (`scope`): controle segmentado "Tudo" /
  "Minha biblioteca" envia a intenção 1:1 ao `search` do core, com convite,
  vazio e erro próprios por escopo. `catalog_search` repassa o campo e o fake
  devolve só faixas no escopo `library`.
- Configurações/Capas perde o controle visual de cache (presets de 1/10/30 GB, slider e limpar cache), que não enviava intenção ao core; fica só o interruptor de capas animadas (R8).
- Home sem título/subtítulo visíveis no topo; abas de feed viram tablist acessível com roving tabindex e setas/Home/End.
- Busca aplica o texto no Enter, não a cada pausa de digitação; digitar não altera a rota nem refaz a lista, evitando o clamp do `scrollTop`.
- Espaço alterna play/pause fora de controles interativos, usando `Tocador.alternarReproducao`.
- Item Biblioteca da coleção vira Álbuns.
- Filtros de busca enviam `types` plurais do contrato (`tracks`, `albums`, `artists`, `playlists`).
- Volume horizontal só a partir de 720px; mudo mostra `volume-mute` e zera o trilho visualmente.
- Ícone Master (e explícito) em listas, cartões, trilhos e cabeçalho do álbum; removido do player.
- Selo de qualidade do player com mais respiro e oculto em container estreito.
- Busca não rola a página ao topo a cada tecla; play sobre a capa do álbum; artista clicável nas colunas; link do artista no player com fallback para `artist_id`.
- Volume: ícone alterna mudo quando a barra horizontal aparece; painel vertical compacto só quando não cabe.
- Ícone Master (hi_res e hi_res_192) no player e no cabeçalho do álbum; selos de qualidade em texto saíram de listas e cartões; selo do player volta à fonte de badge.
- Busca com debounce de 650 ms e foco preservado no campo.
- Painel de qualidade sempre com as quatro opções.
- Rolagem da variante compacta termina acima do player.
- Playlist, mix e artista sem número de faixa, com colunas Música, Artista, Álbum e Duração; cabeçalho de colunas em playlist e mix.
- Wire 1.17: tier tipado do core (`quality_tier`, inclusive `hi_res_192`) substitui a derivação por string; `play` com `shuffle: true` ao tocar embaralhado (comando `queue_play_shuffled`); artistas do player como links a partir de `TrackDetail.artists`; duração do cabeçalho do álbum como `56min`.
- Busca: texto local com debounce de 300 ms, Enter aplica na hora e o campo não é reescrito enquanto tem foco.
- Volume horizontal: trilho de 6rem de tokens com valor numérico; limite de largura da lateral subiu para 420px.
- Shuffle, repetir, volume e trilho herdam a cor do tier da qualidade; tier `hi_res_192` (24/192) com tom próprio no selo do player, na linha de faixa, no cabeçalho do álbum e na folha.
- `FolhaQualidade` deixa de ser `<dialog>` modal e vira painel ancorado acima do selo, com um selo por opção.
- Cabeçalho do álbum: selo MAX oficial só quando é MAX, `ano · N faixas · duração`, sem borda inferior. Página de álbum/playlist sem rótulo `Faixas`; playlist mostra selo só para lossy, hi-res e 24/192.

- Cartão de álbum/faixa: o botão de play só aparece no hover/foco da capa (`.arte`), não mais em qualquer ponto do cartão. Cabeçalho do álbum sem o rótulo “Álbum”; o bloco de título/artista/detalhes centraliza na vertical e as ações ficam ancoradas na base, alinhadas ao inferior da capa.

- Lista de faixas do álbum: sem cabeçalho de colunas (`#`/`Título`/`Duração`); um clique seleciona a faixa (fundo persistente igual ao do hover), dois cliques tocam; o play que surge no hover é o glifo preenchido. Cabeçalho sem duração (só o selo MAX dourado quando há versão MAX) e créditos sem a linha “Lançado em".

- Ícone do Dock no macOS deixa de aparecer maior que o dos outros apps: `icon.icns` e `icon.png` vêm de `macos-app-icon-1024.svg` (squircle de 824px no canvas de 1024px, com margem transparente) e `icons/icon.icns` entra em `bundle.icon` do `tauri.conf.json`. Sem ele, o `tauri dev` embutia o `icon.png` de canvas cheio. Ícones do Windows e da Store vêm de `windows-app-icon-256.svg`; Android não mudou.
- Rastro de desenvolvimento opt-in (`TALUNE_TRACE=1` na partida): o shell grava JSON Lines em `%LOCALAPPDATA%\Talune\trace\trace-<AAAAMMDD-HHMMSS UTC>.jsonl` com cada comando Tauri (nome, ms, ok ou `code`/`message`, sem parâmetro), cada evento do pipe (método e `track_id`) e eventos da UI pelo comando novo `trace_ui` (clique com tag, papel, `aria-label`, chave de foco e texto em até 60 caracteres, navegação por hash, `error` e `unhandledrejection`). `client_info` ganha `trace`; desligado, a UI não instala ouvinte e `trace_ui` não grava. Texto com `token`, `bearer`, `http` ou `code=` é descartado nos dois lados. Script `npm run dev:trace`.

- Embaralhar sai da UI (ADR 0005): `Detail` e a biblioteca mandam a fila na ordem original (`queue.set`, índice 0), pedem `queue.shuffle` ao core (pivot = faixa atual, seed gerada no engine) e retomam com `play` sem faixa; o botão do tocador usa `queue.shuffle`/`queue.unshuffle` e lê `shuffled` de `queue.get`. `embaralhar.ts` e o Fisher-Yates do `Detail` saem. Tocar álbum, artista ou cartão deixa de chamar `play` com uma faixa só, que trocava a fila inteira por aquela faixa e esvaziava próxima, anterior e shuffle. `Detail` não adivinha mais o tipo pelo prefixo do id nem inventa `fake-art-01` como artista.

- Barra de progresso pinta o preenchimento pela faixa de qualidade que o core manda (`qualityTier`: `lossy`, `lossless`, `hi_res`) via `--trilho-cor`; sem tier ou com tier desconhecido, fica no acento. Antes o tier chegava ao `Tocador` mas só o selo o usava, e o selo some quando o core não manda `quality_label`.

- Volume vira popover: o ícone abre um painel com o trilho (porcentagem em `aria-valuetext`) e o botão de silenciar; fecha com Escape, clique fora ou foco fora e devolve o foco ao ícone. Mudo troca só ícone e rótulo, sem cor de destaque. Volume desconhecido ou travado mostra o motivo no painel. O trilho antigo, solto no `flex` da lateral, tinha largura intrínseca zero e sumia.

- Materiais nativos da janela consolidados: o shell confirma o material (`Effect::MicaDark` no Windows, `LiquidGlassRegular` no macOS 26+) e o entrega via campo `material` em `client_info`; a UI publica em `html[data-material]` no boot, sem `eval` e sem corrida. O fundo do documento e a barra de título abraçam o material; **player (barra e pill) segue sólido** — o degrau de acrílico ficou suspenso com diagnóstico de engine em `docs/audits/2026-11-07-auditoria-blur-do-player.md`.

- Efeitos de transparência viram preferência do usuário (toggle nas Configurações, padrão ON no Windows/Apple): desligado, a app volta ao sólido da Develop em todos os alvos; ligado, cada SO mostra o material nativo. Store própria em `src/lib/janela/efeitos.svelte.ts`.

- Ícones do produto no desenho swave: `tauri icon` regenerou ico/icns/PNG/mosaicos (Windows/macOS/Android/iOS) de `talune-app-icon-swave.svg`, e o glifo da sidebar trocou para o `icon-swave.svg`. A marca da sidebar navega para a Home e ganha glow no hover.

- Pill do player redesenhada (revisão deepseek + mock atualizado): tocando = altura da barra (88px, raio 28px via `calc`), capa quadrada de 52px com respiro quase uniforme; ociosa = mini de 64px por 352px; erro tira o progresso da conta via custom property (`--progresso-exibivel`). Transparência zero (superfície opaca).

- Teto da coluna de conteúdo igual ao TIDAL/TidalFast: `--tl-size-content-max` passa de `90rem` para `93.75rem` (1500px) e `--tl-size-queue-panel` de `22.5rem` para `21.875rem` (350px), via `npm run sync:tokens` (spec `docs/specs/2026-11-07-main-content-max.md`). A subtração da fila chega com a fatia da fila.

- Trilho reserva a altura medida do reprodutor (`ResizeObserver` em `src/lib/janela/reprodutorAltura.ts` escreve `--reprodutor-altura` na casca; fallback no token): o rodapé do trilho não fica sob o player nem quando ele estica. A regra vale só na variante barra (`data-variante='compacta'`); na pill o trilho vai até o inferior.

- Hambúrguer da barra de título do Windows na métrica dos botões de janela (46×32, sem raio), com o glifo médio desenhado no lugar atual (novo `tamanho="medio"` no `Icone`), a marca sem padding à esquerda e a fonte do sistema.

- Contrato de CSS de componente no gate de teste: `scripts/css-contrato.mjs` é a fonte única de proibições (hex/rgb/hsl/oklch autorais, `!important`, durações fora de token, px/em/rem fora de `clamp`) e o `css-contrato.test.ts` varre todo `.svelte` no `npm run test`; stylelint ganha `declaration-no-important`, `block-no-empty` e `shorthand-property-no-redundant-values`. Corrige bug do `rem` antigo, que deixava passar tamanhos colados no dígito (`40rem`).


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

- Barra do tocador mostra capa, título e artista da faixa atual: `queue_track` devolve o `TrackDetail` do core no `TrackRef` (sem URL assinada; capa pelo template público) e o `Tocador` pede o metadado uma vez por troca de faixa. O id cru nunca vira título.
- Botão de silenciar no volume (`aria-pressed`), que envia volume 0 e restaura o nível anterior; desabilitado com volume travado ou desconhecido.
- Seção Reprodução nas Configurações com os tiers do wire (`LOW`, `HIGH`, `LOSSLESS`, `HI_RES_LOSSLESS`) em radio nativo; a escolha vai por `quality_set`.
- Composition root do engine (Windows e macOS) resolve faixas em `StreamMode::Streaming`: DASH toca por segmento em vez de baixar a faixa inteira.
- Páginas de álbum e artista (`#/detail/<id>?tipo=album|artist`, com `&faixa=<id>` para destacar a faixa vinda de cartão): `Detail.svelte` carrega `catalog_album` / `catalog_artist` com esqueleto, erro e vazio; `CabecalhoAlbum` (capa, título, artista clicável, ano, faixas, duração, selo MAX) e `CabecalhoArtista` (herói, seguidores, reproduzir/aleatório); faixas em `LinhaFaixa` (capa, número que vira play no hover, E explícito branco sem fill, duração, `+`/coração com filled de estado, qualidade só em playlists); seções extras em `GradePaginada`.
- Trilhos com janela sempre cheia e passo 1 em 1 (`Trilho`, `GradePaginada`): 5 colunas no mínimo e 10 no máximo pelo viewport (1443px→5, 1910px+→10), até 50 itens, botões redondos que só desativam no fim e "Ver todos" com grade completa. Clique no artista abre a página dele; clique no título da faixa abre o álbum com ela destacada e rolada para o centro.
- Selo de qualidade só para MAX (cor `hi_res`): o resto do catálogo é lossless implícito e não ganha selo, como no TIDAL.
- Play no hover das capas do trilho, à esquerda: faixa via `queue_track`; álbum/artista resolvem as faixas (`catalog_album`/`catalog_artist`) e `queue_set`; sem faixa tocável, abre a página.
- Cartão com título em botão próprio (só ele sublinha no hover/foco), selo MAX ao lado do nome do disco e `Icone` com `preenchido` (filled = estado executado) e `strokeWidth` 1.5.

`docs/specs/2026-11-07-atmosfera-player.md`): `PlayerBar` aplica `backdrop-filter: blur(var(--tl-size-player-blur))` nas duas variantes (compacta e pill flutuante, mesmo `.tocador`), com o fundo translúcido como fallback e sem literal novo. Inclui `-webkit-backdrop-filter` com o mesmo token, porque o WKWebView do macOS/iOS só entende o prefixo antes do Safari 18 e o pipeline não tem autoprefixer — sem ele, o Mac ficava no sólido. Com `prefers-reduced-transparency: reduce` o blur desliga e volta ao sólido. Token via `npm run sync:tokens`.

- Materiais nativos da janela (só spec, sem código): `docs/specs/2026-11-07-materiais-nativos-janela.md` + ADR `docs/adr/0002-efeitos-nativos-de-janela.md` — `MicaDark` no Windows 11, `LiquidGlassRegular` no macOS 26+ (públicos, sem API privada), `transparent` na janela `main`, fallback sólido e aceite em hardware real. Implementação na mesma branch após aprovação.

- Efeitos nativos ligados no shell (`transparent` na janela `main`, `MicaDark` no Windows e `LiquidGlassRegular` no macOS 26+ via `sw_vers`, com erro em log e fallback sólido). Sem comando, capability ou DTO novo.
- Correção da revisão DeepSeek (S1+S2, mesma branch): player com alfa real (`transparent` no `color-mix`), raiz e wrapper da compacta sólidos só sem `data-material` (marcado pelo shell via `eval` após `set_effects` confirmado), e `MicaDark` (produto dark-only; validação com o sistema em dark).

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

- macOS: `Cmd+Q` chama `player.stop()` no `RunEvent::Exit`, liberando o device de áudio em vez de manter o hog. `remember_status` deixou de ser no-op no mac.
- Configurações: a seção Aparência volta com os dois controles reais removidos pela reorganização. "Efeitos de transparência" alterna `efeitos.ligado`/`efeitos.definir` e aplica ou remove `data-material` por `plataforma.aplicarMaterial`, chegando ao `data-efeito` do `PlayerBar`; sem material confirmado, a linha mostra nota e o interruptor segue ativo. "Modo do tocador" volta ao segmentado com `VARIANTES_TOCADOR` (`Pill flutuante` / `Barra no rodapé`) ligado a `modoTocador`. Ambos são preferência local de aparência (ADR 0005), entram na busca e no deep link `#/settings/aparencia`.
- Home: o trilho de faixas mantém o `album_id` do contrato no DTO do shell (`CatalogHomeItem`), no tipo do IPC e no mapeamento do cartão. Abrir um item de "Spotlighted Uploads" leva a `#/detail/<albumId>?tipo=album&faixa=<trackId>`; antes o id da faixa ia sem álbum e o detalhe caía no fallback álbum→artista→playlist, mostrando "Não foi possível carregar a página".
- Shell guarda o último status do pipe (`remember_status`) em toda leitura de `status`; eventos de posição e estado deixam de mesclar sobre status vazio ou velho, o que fazia a barra mostrar o id, depois "Nada tocando", e o volume voltar sozinho.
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

