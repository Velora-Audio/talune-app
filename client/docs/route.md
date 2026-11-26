# Rota do Talune Client

Atualizado em 2026-11-11. Este repositório inicia um histórico novo.

Leia este arquivo antes de qualquer tarefa. Se código e documento divergirem, o
código vence: corrija o documento antes de continuar.

## 1. Fase atual

Fase 3 do programa 0.1 (shell). O scaffold existe, compila e passa no gate. O
shell fala com o core pelo pipe no Windows e por `dispatch` in-process no macOS;
Home, Busca, Detalhe, Coleção, Explorar e Feed já consomem contrato e as demais
telas seguem placeholders de rota.

## 2. Implementado

| Área | Onde | Estado |
| --- | --- | --- |
| Build SPA | `vite.config.ts`, `package.json` | Vite 8 com Svelte 5 e TypeScript |
| Roteamento por hash | `src/lib/router/routes.ts` | dezoito rotas, tabela tipada |
| Focus manager | `src/lib/router/focus.ts` | lembra por `data-focus-key` e restaura em `onRouteLoaded` |
| Tokens e base CSS | `src/styles/`, `scripts/sync-tokens.mjs` | tokens e fontes sincronizados com lock SHA-256; derivado só com consumidor, reset, utilitário mínimo e `<style>` scoped no shell e nas rotas |
| Shell Tauri | `src-tauri/` | Tauri 2, `frontendDist` em `../dist`, 67 comandos e o esquema de URI `talune-cover`: pipe no Windows, `MacEngine::dispatch` in-process no macOS e `engine_unavailable` nas demais; bandeja (`src-tauri/src/tray.rs`) com menu Mostrar/Tocar-Pausar/Próxima/Anterior/Sair e preferência de fechar em `janela.json`; fake atrás de `TALUNE_FAKE=1`; login real e primeira saída de áudio não validados em runtime (validar só em Mac real) |
| Composition root Windows | `engine/` | `taluned-win`: liga dispatch, sidecar WASAPI, cofre e `TidalResolver` com sessão; sem `tauri-build` |
| Composition root macOS | `engine/src/mac.rs` | `MacEngine` in-process: injeta dispatch + CoreAudio via `talune-audio-apple`, inicia deslogado e liga `LoginManager`; instalado no `setup` do shell (`OnceLock`) e chamado por `engine::request` no macOS; sem pipe, sem daemon |
| Fronteira de segredo | `src-tauri/build.rs`, `src-tauri/capabilities/main.json` | permissão por comando, sem segredo em DTO |
| Empacotamento | `src-tauri/tauri.conf.json`, `src-tauri/tauri.windows.conf.json`, `src-tauri/tauri.microsoftstore.conf.json`, `scripts/build-sidecar.mjs`, `scripts/build-mac.sh`, `scripts/build-windows.ps1`, `scripts/build-msix.ps1`, `packaging/homebrew/talune.rb`, `packaging/msix/AppxManifest.xml` | `externalBin` e `beforeBundleCommand` só no Windows (`taluned-win`, MSI/NSIS gerados em GNU); no macOS o bundle é sem sidecar (MacEngine in-process), `build-mac.sh` gera `.app`/`.dmg` e cask com SHA-256, e `release-macos.yml` builda em `macos-14`; no Windows, `build-windows.ps1` gera MSI/NSIS e `release-windows.yml` builda em `windows-2022` por dispatch com anexo no `talune-app`, e `build-msix.ps1` monta o MSIX (Windows SDK + assinatura); matriz em `docs/distribuicao.md`, Flatpak adiado (engine Linux ausente) |
| CSP | `src-tauri/tauri.conf.json` | sem wildcard, `connect-src` só IPC; `img-src` e `media-src` só com o esquema local `talune-cover` (`talune-cover://localhost` e `http://talune-cover.localhost`) |
| Capas e capa animada | `src-tauri/src/capas.rs`, `src/lib/ipc/capas.ts`, `src/components/comum/CabecalhoAlbum.svelte`, `src/components/configuracoes/SettingToggle.svelte`, `engine/src/media.rs` | esquema `talune-cover` serve `image.get`/`video.get`; `<video>` no cabeçalho do álbum; preferências `cover.quality`/`cover.animated` no core; composition root liga cache e settings ([spec](specs/2026-11-08-capas-por-esquema-local.md)) |
| Configurações | `src/routes/Settings.svelte`, `src/components/configuracoes/`, `src/lib/configuracoes/`, `src/lib/ipc/atualizador.svelte.ts` | hierarquia Conta, Áudio › Qualidade, Áudio › Saída, Capas, Aparência, Idioma, Janela, Integrações › Last.fm e Sobre com ids estáveis (`conta`, `audio.qualidade`, `audio.saida`, `capas.animadas`, `aparencia`, `aparencia.transparencia`, `aparencia.accent`, `aparencia.selo`, `aparencia.tocador`, `idioma.preferencia`, `janela.fechar`, `scrobble.lastfm`, `sobre`, `sobre.versao`, `sobre.atualizacao`); busca por id, título, descrição, seção e palavras, sem caixa nem acento; deep link `#/settings/<secao>`; saída real com `devices.list`/`device.select` (`Padrão do sistema` primeiro e padrão inicial, envia `device: null`), `exclusive.set`, trava de volume (`volume_lock_reason`) e fallback (`output.fallback`, `device.recovered`); composition root observa o `DefaultWatcher` com `decide()` e re-seleciona o padrão sem erro; controles do contrato (`auth.logout`, `quality.set`, `cover.animated`, `client_info`, `scrobble.*`) e preferências locais de aparência e janela (`efeitos` aplica ou remove `data-material`, `modoTocador` escolhe pill ou barra compacta, `janela.fechar` lê e grava no shell por `janela_fechar_oculta_get`/`janela_fechar_oculta_set`, com o valor persistido em `janela.json`), sem simular campo do wire; opt-in `scrobble.enabled` e sessão só no cofre, `verification_uri` nunca cruza para o WebView; "Ouvindo agora" na Integrações refresca o status do scrobble a cada troca de faixa (espelho local; now-playing no wire é gap registrado na spec `2026-11-14-settings-janela-scrobble-ao-vivo.md`) e o idioma aplica na hora com a escolha "Sistema" persistida; Sobre com atualização automática conduzida pelo shell (`updater_*`, evento `talune://updater-status`), sem decisão na UI |
| Testes | `src/**/*.test.ts` | contrato de rota, tripwire e máquinas da barra |
| Barra do player | `src/components/player/`, `src/lib/tocador/` | barra compacta é o padrão; a pill só aparece com variante gravada. Três zonas do mock `player-bar.html`, um único play grande no centro; botões de transporte e ação (e o volume) com glifo preenchido `bxf`, sem exceção em outline. Zona da faixa segue o TIDAL: capa + título clicável para o álbum com a faixa selecionada (`?tipo=album&faixa=`) + artista clicável para a página do artista (`?tipo=artist`) (`FaixaAtual`) + coração (`BotaoSalvarFaixa`: salva ou remove a faixa atual por `library_save`/`library_remove`, com base no `saved` do status e sem estado local além da resposta do core) + reticências desabilitadas. Repetição fiada em `repeat.set`, volume horizontal inline (trilho de 6rem de tokens e valor numérico) quando há espaço ou painel vertical com WAAPI quando estreito (`Volume`), aplicando durante o gesto com coalescência de 75 ms e assentando o valor no soltar (`definirVolume`/`confirmarVolume`, como a referência tidalfast), e selo clicável (`SeloQualidade`) que abre o painel ancorado acima dele, `FolhaQualidade` (Esc, clique ou foco fora fecham, sem scrim), com as resoluções que a faixa aceita e um selo por opção (`quality.set` ao vivo). Ícone Master (só masters) junto do explícito em listas, cartões e álbum. Zona da faixa com um link por artista (`TrackDetail.artists`). Tocar embaralhado usa `play { shuffle: true }`. Shuffle, repetir, volume e trilho herdam a cor do tier (`--trilho-cor` no `PlayerBar`); 24/192 tem tom próprio (`hi_res_192`, do core); a linha de origem da fila, abaixo do artista, vem do `QueueSource` do contrato (`♪ Músicas`, `♪ Busca`, `◉ <título>` para álbum, `♪ <título>` para artista, playlist e seção) e só aparece quando o core manda `source`; com `item_type` e `item_id` vira link para a página ([spec](specs/2026-11-08-origem-da-fila-na-barra.md)); letra, fila, dispositivo e bit-perfect seguem desabilitados com motivo. A capa da barra é botão ("Abrir Tocando agora", desabilitado sem faixa) que abre a tela Tocando agora em tela cheia: overlay `role="dialog"` com **só a capa grande** (640 ou o maior tamanho do molde), sem título, artista, álbum nem links — o metadado vive na barra —, sem transporte próprio e sem fila própria, e sem texto de título na tela (o diálogo usa `aria-label`); a faixa das abas fica 32 px abaixo do topo — logo abaixo dos botões de janela no Windows, recuando a largura deles, e no mesmo alto à direita no macOS —, com `Fila de reprodução` (`aria-pressed`) alternando o painel, `Letras` desabilitada e o fechar no glifo `bx-minimize`; com o painel aberto a tela reserva a largura dele (`data-fila`) e a faixa recua para a esquerda do painel; sem faixa tocando a tela não abre e fecha sozinha se a fila esvaziar; fundo é a própria capa desfocada com véu de token, animação só sem preferência por menos movimento, Esc/botão/fundo fecham devolvendo o foco e a tecla L alterna fora de campo de texto ([spec](specs/2026-11-15-tocando-agora.md)) |
| Player pill central | `src/components/player/PlayerBar.svelte`, `src/components/player/PlayerFlutuante.svelte` | a variante `completa` vira pill central de três zonas: transporte à esquerda, LCD (capa, título, artista — álbum e a mesma linha de origem da barra, de `FaixaAtual`) no centro e coração (salva a faixa atual), volume, selo e fila à direita, nesta ordem — a fila é a última, para o ícone não andar com a largura do selo —, com progresso fino na borda inferior e tempos no hover/foco. Três larguras por container query `tocador-pill`: largo `>= 56rem`, médio `< 56rem` (saem ações de faixa, letra e dispositivo) e estreito `< 45rem` (mini-pill com LCD, tocar, próxima e selo; fila e volume seguem no painel e nos atalhos). Sem tocar a barra compacta; limiares marcados `token-pendente` até o design entregar token ([spec](specs/2026-11-09-player-pill.md)) |
| Rail de navegação | `src/components/Sidebar.svelte`, `src/lib/navegacao.ts` | listagem direta como o mock `rail.html`: heading de grupo e itens na mesma lista, sem accordion, com teclado, `aria-current` e modo recolhido; título de grupo conferido contra `.rail-heading` (fs-label, uppercase, tracking), sem divergência. Sob "Coleção" ficam Adições recentes, Artistas, Álbuns e Músicas, cada uma com ícone próprio; o título do grupo é link para `/library`. Playlists ficam em seção própria, com capa quadrada via `urlDaCapa`/`imageId` e placeholder sem imagem; recolhida, só a capa com nome acessível. "Tocados recentemente" fica abaixo do grupo Coleção e acima das Playlists, só com sessão: até 5 itens de `library_recents` (álbum, artista e playlist, sem repetição) com capa (sem imagem: glifo do tipo, ou iniciais no artista), título e o subtipo que o core manda, mais o sexto lugar, o link "Ver histórico completo" para `/library/historico`, atualizada por `talune://library-recents-changed` (`src/lib/tocadosRecentemente.svelte.ts`, refaz a leitura a cada evento; o core avisa já no `track.started`). Álbuns, Artistas e Músicas mostram a contagem de `library.stats` ([spec](specs/2026-11-09-colecao-hub-e-playlists-na-barra.md)) |
| Coleção | `src/routes/Library.svelte`, `src/routes/LibraryRecentes.svelte`, `src/routes/Mixes.svelte`, `src/lib/ipc/commands.ts` | `/library` é a hub em cinco carrosséis (Adições recentes por `library_recent_albums`; Artistas, Álbuns, Músicas e Playlists por `library_query` com `sort: added` e limite 10), cada um com setas e ver-mais do `Trilho` com título só para leitor de tela, mais link para `/library/mixes`; o `h1` fica só para leitor de tela, com o foco da rota. O ver-mais abre a listagem completa em `/library/recentes` ou `/library/:colecao/tudo` (mesma página de `/library/:colecao`). `/library/recentes` (`h1` visível no padrão da coleção, com a contagem) mostra uma grade única de álbuns com `library_recent_albums`, paginada por offset e na ordem do core; cada cartão tem pílula de selo sob a capa (`data-selo="salvo"` neutro ou `data-selo="curtidas"` em accent) e a segunda linha com a data de adição em `<time datetime>` ("Adicionado em 9 de nov. de 2025", pt-BR no fuso local, de `addedAt`); álbuns salvos abrem o detalhe completo e álbuns com faixas curtidas abrem `/library/recentes/:albumId`, que usa o cabeçalho do catálogo, só as faixas da entrada e a linha "N de M faixas curtidas" acima da lista (`itemCount` do catálogo). `/library/mixes` (sem título nem descrição visíveis, `h1` só para leitor de tela) mostra os mixes com `collection_mixes` (`limit`, `cursor`), em grade de cartões playlist por seção `mix_list`, com paginação por `next_cursor`, capas pelo esquema local e detalhe/toque existentes. `/library/historico` (`h1` só para leitor de tela) lista `library_history` por dia (`h2` com `<time>`), com play por execução pela fila na ordem do dia (`tocarLista`), bloco de álbum para 2+ execuções vizinhas do mesmo `albumId`, linhas simples para o resto, "Carregar mais" por `next_cursor`, `Esqueleto`/`Falha`/`Vazio` e mock do navegador ([spec](specs/2026-11-11-historico-completo-e-recentes-cinco-mais-um.md)). `/library/:colecao` (`h1` só para leitor de tela, sem descrição visível) lista a biblioteca real por `library_query` (`kind`, `limit`, `offset`, `sort`): Álbuns, Artistas (perfis seguidos), Faixas e Playlists, com paginação incremental por `total`, ordem do contrato e "Atualizar" (variante secundária) por `library_sync`. As ordens oferecidas seguem o TIDAL/tidalfast e só as que o `library.query` aceita: Álbuns (adição, A–Z, artista, lançamento), Artistas e Playlists (adição, A–Z) e Faixas (adição, A–Z, artista). As listas saem do SQLite local primeiro e o sync roda em segundo plano, recarregando sem esvaziar a tela. Capas usam o molde local de capa estática (`MOLDE_DE_CAPA_LOCAL`), artista sem foto cai nas iniciais, e Faixas é a tabela de colunas das playlists com ♥ de `library.save`/`library.remove` e reticências (`MenuContexto`). Abrir a Coleção sem sync anterior dispara o sync sozinho, com progresso e Cancelar; vazio honesto só depois de sync ok, e falha sem sessão vira convite de login. Tocar faixa envia `source { kind: "library", title: "Músicas" }`; Reproduzir e Aleatório em Músicas paginam `library_query` até o `total` antes de montar a fila; o Aleatório de Artistas e Álbuns resolve **só faixas curtidas** no core, sem cair para o catálogo (spec do core §10). a hub oferece play por cartão pela regra de tipo (álbum/artista/playlist/faixa/recente, [spec](specs/2026-11-16-play-uniforme-na-hub.md)), sem Aleatório em massa. Vídeos, Compras, Salvar para depois e Baixados são "Em construção", sem dado simulado ([spec](specs/2026-11-09-colecao-biblioteca.md), [hub](specs/2026-11-09-colecao-hub-e-playlists-na-barra.md), [mixes](specs/2026-11-09-mixes-pagina.md)) |
| Barra de navegação | `src/components/nav/` | histórico do browser, campo de busca sincronizado com `/search?q=`, texto local sem busca automática: Enter aplica a rota, a digitação não mexe na rolagem e o valor não é reescrito com o campo focado; a barra não tem selo de escopo: o placeholder acompanha o escopo da rota atual ("Buscar" ou "Buscar na minha biblioteca") e o Enter preserva o `escopo` no destino e descarta o `tipo`; conta sem credencial |
| Busca | `src/routes/Search.svelte`, `src/components/nav/CampoBusca.svelte` | pesquisa (`h1` só para leitor de tela, sem "Resultados para") de artistas, álbuns, playlists e faixas via `catalog_search`, com o escopo `catalog`/`library` do contrato só na página, no radiogroup acima das abas (`aria-label="Buscar em"`, rótulos "Catálogo" / "Minha biblioteca"); o escopo mora na querystring (`/search?q=...&escopo=library`, com `catalog` omitido), trocar é push que mantém `q` e `tipo`, refaz a busca com termo, só troca o convite sem termo e zera os resultados antes (esqueleto), intenção 1:1 até o `scope` do wire ([spec](specs/2026-11-11-escopo-da-busca-so-na-pagina.md)); os filtros (`Tudo`, `Artistas`, `Álbuns`, `Playlists`, `Faixas`) são abas com contagem por categoria e `tipo` na querystring (`/search?q=...&tipo=artists`), filtram a exibição sem refazer a busca, têm estado vazio por categoria, trilhos paginados de cartões e lista de faixas reproduzíveis. Pendências de contrato: o shell fixa `limit: 20` e não expõe `sort`/`reverse`/`filters`; `types` vai ao wire mas a UI não filtra por categoria no servidor (as contagens exigem todas as categorias) |
| Explorar | `src/routes/Explore.svelte`, `src/lib/ipc/commands.ts` | `/explore` é a hub de descoberta sobre `catalog_explore` (`limit`, `country`, `locale`), 1:1 com `catalog.explore`: sem cabeçalho editorial e sem fileira de pílulas, um trilho por seção na ordem do core com `h2` e subtítulo vindos do core e setas, cartões de álbum, artista, playlist e faixa, vídeo em moldura 16:9 sem capa inventada e sem ação, convite para seção que exige sessão, e estados de carregando, erro e vazio. O `h1` fica só para leitor de tela, com o foco da rota. Gêneros, humores, décadas, HiRes/Masters e "Ver tudo" são pendência de contrato, sem link morto ([spec](specs/2026-11-10-explorar-hub-de-descoberta.md)) |
| Feed | `src/routes/Feed.svelte`, `src/lib/ipc/commands.ts` | `/feed` mostra só novidades de quem o usuário segue sobre `collection_feed` (`limit`), 1:1 com `collection.feed` (wire 1.22): grupos Este mês, Mês passado e Anteriores, cartões de álbum/single/mix com selo "Novo" por entrada, sem título nem subtítulo visíveis (`h1` só para leitor de tela, com o foco da rota, e contagem de não vistos só em `aria-live`), capas pelo molde `images` do contrato, abrir/tocar pelo detalhe e pela fila existentes, convite de login sem sessão ou `unauthorized`, e estados de carregando, erro e vazio. Data inválida cai em Anteriores; a UI não pagina nem simula novidade ([spec](specs/2026-11-10-feed-novidades.md)) |
| Home com abas | `src/routes/Home.svelte`, `src/lib/ipc/commands.ts` | `For you`/`Editorial`/`Uploads` sobre `catalog_home { feed? }`; a `For you` logada traz só fontes pessoais do core (sem seções genéricas da base); herói e trilhos por aba, selo só de campo, ver-tudo só com `next_cursor` e abre `/view-all` (`catalog_more`, a partir dos itens já carregados da seção; a seção `mix_list` vai direto a `/library/mixes`), `requires_session` vira convite, `unauthorized` de `catalog_home` vira convite "Entre para ouvir" (nunca erro) e fake do shell por feed; visitante com trilhos e sem seção travada ganha o convite "Entre para ouvir" (`audience === 'guest'`), e concluir o login leva sempre a `#/` (`irAposLogin`, [spec](specs/2026-11-12-login-convite-visitante-e-redirecionamento.md); [abas](specs/2026-11-07-home-abas.md), [ver tudo](specs/2026-11-10-heroi-capa-tocador-preenchido-e-ver-tudo.md)). O cartão de faixa leva o `albumId` do contrato para o detalhe do álbum com `?faixa=` |
| Estados, herói e trilhos | `src/components/comum/`, `src/routes/`, `src/lib/ipc/falha.ts` | `Esqueleto` (shimmer só sem preferência por menos movimento), `Vazio` e `Falha` (erro com retry e offline só no `engine_unavailable` do contrato) aplicados em Home, Detalhe, Busca e Coleção; herói "Continuar" usa o primeiro item real do feed, toca na ação principal e abre o detalhe na secundária, e sempre mostra o espaço da capa, com o glifo do tipo quando não há imagem; trilho rola pela rolagem nativa do overflow, sem interceptar roda nem trackpad, e pagina por botões anterior/próximo acima da lista, à direita do título, no controle segmentado compartilhado com as abas da Home, andando exatamente um cartão por clique (passo medido no DOM pela largura do cartão mais a folga), com `scrollTo` e `smooth` só sem `prefers-reduced-motion` ([spec](specs/2026-11-09-estados-hero-trilhos.md)) |
| Páginas de álbum, artista e playlist | `src/routes/Detail.svelte`, `src/components/comum/` | `catalog_album`/`catalog_artist`/`catalog_playlist` com cabeçalhos, faixas, selo MAX oficial (`SeloQualidade`) só quando é MAX, `ano · N faixas · duração` no álbum, cabeçalho sem borda inferior, título de seção só no artista (`Músicas populares`), selo de qualidade em playlist só para o que não é lossless comum, trilhos de 5–10 colunas com passo 1 em 1, play só no hover da capa, lista de faixas sem cabeçalho de colunas (um clique seleciona, dois tocam, play em faixa já tocando alterna play/pause) e `?faixa=` que seleciona e destaca a faixa, mais coração de salvar só na playlist (`library_save`/`library_remove` via `salvos` com base no `saved` do contrato, pressionado e pendente no cabeçalho, convite de login no `unauthorized`; [spec](specs/2026-11-11-salvar-playlist.md)) |
| Discografia do artista | `src/routes/ArtistSection.svelte`, `src/lib/discografia.ts`, `src/lib/router/routes.ts`, `src/routes/Detail.svelte` | "Ver tudo" de `top_tracks`, `albums`, `singles` e `compilations` navega para `#/artist/<id>/<secao>`, com título `<seção> de <artista>`, contador de `total` do core, grade (lista em `top_tracks`), `catalog.more` com `next_cursor`, botão "Carregar mais" e `IntersectionObserver`, estados de esqueleto, erro com retry e vazio; na página do artista, "Lançamento recente" usa só a seção `latest_release` do core ao lado de "Músicas populares" (duas colunas, empilhadas em largura estreita), sem regra de data no cliente ([spec](specs/2026-11-09-discografia-do-artista.md)) |
| Painel da fila | `src/components/fila/`, `src/lib/fila/`, `src/components/player/PlayerBar.svelte` | painel lateral aberto pelo botão Fila e por Ctrl+Shift+F; `queue.get` carrega ids, índice e origem; `queue.changed` recarrega enquanto aberto; metadado por `track`; seções Histórico (execuções de `library.history`, da mais antiga para a mais recente, com cursor e evento), Tocando agora e A seguir, com a atual rolada para o topo ao abrir; título/artista/capa sem duração nem posição, link do álbum com `?faixa=`, contagem e origem; clique na faixa pula com `play { tracks, index }`; aside ancorado à direita, na terceira coluna do grid da casca só enquanto aberto (rota ao lado, acima do player), desenhado como cartão solto (borda hairline, raio, fundo misturado e `--tl-elevation-3`) que recua `--tl-space-sm` da borda da janela, desliza `--tl-space-xxl` com `transform`/`opacity` dentro de uma coluna com `overflow: clip` e vira sobreposição fixa abaixo de `64rem`; é a única fila do produto — a tela Tocando agora não desenha lista própria e o ícone da fila é o último controle da lateral do player; a coluna e o reprodutor vivem em `--tl-z-dialog`, então a fila fica visível por cima da tela cheia e abaixo da barra do player (empate resolvido pela ordem no DOM); popup do player fica acima da fila (reprodutor em `--tl-z-overlay`, fila sobreposta em `--tl-z-sticky`); botão de ações por linha abre o `MenuContexto` (tocar, mover, remover, ir ao álbum e ao artista); reordenar as próximas por arrasto (pointer events) ou Alt+↑/↓ envia `queue.set` com a nova ordem, o mesmo índice e a origem, e recarrega `queue.get`; "Limpar fila" chama `queue.set` com lista vazia depois do diálogo destrutivo e fecha o painel; "Salvar como playlist" fica fora porque o contrato não tem método; Esc, clique fora, foco preso e `aria-live` da faixa atual ([spec](specs/2026-11-09-painel-fila.md)) |
| Janela personalizada | `src/components/janela/`, `src/components/Simbolo.svelte`, `src/lib/janela/`, `src-tauri/capabilities/window.json` | no Windows: barra de título própria com hamburger, o texto "Talune", menu nativo, região de arrasto e controles de janela; o cabeçalho do rail volta a ter marca + toggle abaixo dela. No macOS a janela segue nativa com `titleBarStyle: Overlay` e `hiddenTitle`, sem `BarraTitulo`, e os semáforos ficam em `trafficLightPosition` `{ x: 22, y: 30 }` (medido no Tidal), rail com `padding-inline` de 16, toggle de 24 fixo ao lado dos semáforos (fora do fluxo do rail, igual nos dois estados), rail recolhido de 72px sem borda; a `BarraNav` é sticky dentro de `.conteudo`, que é quem rola, junto com o `main`. `emTauri` só é verdadeiro quando `client_info` responde: no navegador e no Linux a janela segue nativa. O toggle do rail troca entre `recolher` e `expandir`; recolhido, o item mantém os 40px do expandido. Sistema operacional vem de `client_info` (`std::env::consts::OS`), sem `plugin-os` |
| Deep link `tidal://` | `src-tauri/src/links.rs`, `src-tauri/src/lib.rs`, `src/App.svelte`, `src/routes/Detail.svelte` | parser puro `rota_do_link` (tipos e id restritos), entrega por `talune://link` com `talune://pronto` para a partida fria, rota `/detail/:id?tipo=`; spec `docs/specs/2026-11-06-deep-link-tidal.md` |
| Ciclo de vida do engine no Windows | `src-tauri/src/engine.rs`, `src-tauri/src/lib.rs`, `engine/src/root.rs` | watchdog de sessões no engine (`taluned-win` para o player e sai ~3 s após a última sessão do pipe cair), shell sobe sidecar filho em `Lost`/`Offline` via `talune_engine_pipe::try_start` e se autoatribui Job Object `KILL_ON_JOB_CLOSE` no `setup`; spec `docs/specs/2026-11-08-encerramento-engine.md` |
| Ponte de eventos no macOS | `src-tauri/src/engine.rs`, `src-tauri/src/lib.rs`, `engine/src/root.rs` | tarefa no `setup` assina `Player::subscribe` e `Dispatcher::subscribe_events` e reemite a mesma família Tauri do Windows, com `merge_event`/`forward_event`/`LAST_STATUS` destravados para `any(windows, macos)`; `RecvError::Lagged` refaz `status` em vez de encerrar o laço; eventos de faixa passam por `observe_player_event` em `spawn_blocking`, e `library.recentsChanged` vira `talune://library-recents-changed` com `{}` no mac e no root do Windows; `shutdown_engine` chama `player.stop()` no `RunEvent::Exit` ([spec](specs/2026-11-09-ponte-eventos-macos.md)) |
| Janela personalizada | `src/components/janela/`, `src/components/Simbolo.svelte`, `src/lib/janela/`, `src-tauri/capabilities/window.json` | no Windows: barra de título própria com hamburger, o texto "Talune", menu nativo, região de arrasto e controles de janela; o cabeçalho do rail volta a ter marca + toggle abaixo dela. No macOS a janela segue nativa com `titleBarStyle: Overlay` e `hiddenTitle`, sem `BarraTitulo`, e os semáforos ficam em `trafficLightPosition` `{ x: 22, y: 30 }` (medido no Tidal), rail com `padding-inline` de 16, toggle de 24 fixo ao lado dos semáforos (fora do fluxo do rail, igual nos dois estados), rail recolhido de 72px sem borda; ciclo de vida da janela (tamanho de 85%, `window-state`, fechar oculta no macOS) em `src-tauri/src/lib.rs`; a `BarraNav` é sticky dentro de `.conteudo`, que é quem rola, junto com o `main`. `emTauri` só é verdadeiro quando `client_info` responde: no navegador e no Linux a janela segue nativa. O toggle do rail troca entre `recolher` e `expandir`; recolhido, o item mantém os 40px do expandido. Sistema operacional vem de `client_info` (`std::env::consts::OS`), sem `plugin-os` |
| Accent do sistema | `src-tauri/src/accent.rs`, `src/lib/ipc/accent.ts`, `src/styles/theme.css` | o shell decide o modo pelo `AppleAccentColor` dos `NSUserDefaults`: no macOS com cor específica lê `NSColor.controlAccentColor`, e no automático (Multicolor) não publica nada; no Windows lê `UISettings.GetColorValue(UIColorType::Accent)`. Responde `accent_sistema` e reemite `talune://accent` quando o valor muda; a legibilidade é decidida no Rust por contraste WCAG de 3:1 contra o fundo mais claro do app, e accent ilegível vira `None`; a UI escreve `--tl-accent-sistema` e o tema deriva `--tl-accent-efetivo`, usado no trilho de navegação, nas abas segmentadas e nos filtros, com `--tl-color-accent` intacto; Linux e navegador seguem no accent do design; o interruptor "Accent do sistema" de Ajustes (`PreferenciaLocal`, `localStorage`) remove a variável e volta ao teal ([spec](specs/2026-11-09-accent-do-sistema.md)) |

## 3. Não implementado

Não afirmar que existe:

- o shell fala com o engine pelo pipe no Windows e por `dispatch` in-process no
  macOS; `client_info` é local e outra plataforma responde `engine_unavailable`.
  O fake fica atrás de `TALUNE_FAKE=1`;
- catálogo, busca e biblioteca nas telas: o shell já pede `search`,
  `catalog.home`, `catalog.album`, `catalog.artist`, `catalog.playlist`,
  `catalog.more`, `catalog.explore`, `collection.mixes`, `library.query`,
  `library.history`, `library.recentAlbums`,
  `library.stats`, `library.sync`,
  `auth.status`, `status`, `play`/`resume`, `pause`, `next`, `previous`,
  `seek`, `volume.set`, `stop`, `queue.shuffle`, `queue.unshuffle`,
  `quality.set`, `exclusive.set`, `repeat.set`, `devices.list`,
  `device.select`, `queue.get` e `queue.set` ao `taluned-win`. Home, Busca,
  Detalhe, Coleção e Explorar consomem parte disso, com `/library/mixes` sobre
  `collection.mixes`; Auth, Fila e Settings ainda são
  placeholders parciais;
- metadados de faixa na barra: o comando `track` existe e devolve só o id;
  título, artista, capa e a linha `artista · álbum` do mock seguem ausentes. O
  selo de qualidade já aparece com os campos do `status`;
- letra, seletor de dispositivo e selo bit-perfect: os três botões continuam
  desabilitados com motivo. `lyrics` existe no core e devolve payload cru, sem
  comando no shell; `devices.list` e `device.select` já estão no IPC, faltando a
  UI do seletor; `bit_perfect` do `status` é descartado no DTO do shell. O painel
  da fila saiu desta lista e abre pelo botão Fila;
- playlists do rail: lista lida de `library.query` com `kind: playlists`,
  `sort: added` e limite de 100; a barra não pagina nem busca playlists;
- Explorar sem pílulas de gênero, humor ou década: o contrato não tem item de
  link para outra página nem método de leitura de página com allowlist. Sem
  seção de HiRes/Masters (a UI não infere tier) e sem "Ver tudo" por seção
  (só `catalog.more`, que devolve página de detalhe). Vídeo aparece para
  descoberta, sem detalhe nem reprodução;
- métodos `queue.move` e `queue.remove`: o contrato não tem. A fila reordena e
  remove por `queue.set`, que substitui a fila inteira e descarta a ordem
  original do unshuffle, sem comparar-e-trocar. O histórico além da fila atual
  foi resolvido por `library.history` na wire 1.20;
- esconder volume e selo em barra estreita, como o mock: exige token de
  breakpoint do design para não escrever `rem` literal no `<style>`;
- About e Quit no menu do aplicativo: fora por decisão; o menu tem Sessão,
  Ir para, Reprodução e Ver;
- Snap Layouts do Windows: o botão maximizar é HTML e não responde a
  `HTMAXBUTTON`, então o hover não abre o layout de encaixe;
- semáforos do macOS redesenhados: com `Overlay` eles continuam nativos e o
  `Sidebar` só reserva a folga vertical;
- validação em runtime da barra de título: sem `npm run tauri dev` nesta
  entrega, cliques reais em Windows e semáforos em Mac não foram conferidos;
- throttle de `position` na ponte de eventos: o shell emite direto, como o
  caminho Windows; a UI ainda não filtra. Débito aberto pela spec da ponte;
- histórico completo ao vivo: `/library/historico` lê `library.history` ao
  abrir e não assina `talune://library-history-changed`; o critério de álbum
  inteiro ou ~50%, a origem da execução e o `image_id` da origem são gaps de
  contrato (spec `2026-11-11-historico-completo-e-recentes-cinco-mais-um.md`);
- áudio nativo de desktop ou de mobile;
- accent do sistema no Linux e no navegador: `accent_do_sistema()` devolve
  `None` e a UI fica no accent do design; no Windows a leitura existe mas o
  build e a cor real não foram validados, e a troca ao vivo com a janela em
  foco só é reemitida no próximo foco da janela principal;
- i18n, tema claro, atmosfera Mica ou glass;
- assinatura de release e ciclo ponta a ponta do updater (spec `2026-11-14-atualizacao-automatica.md`; sem secret o build local gera artefato sem assinatura e o updater o recusa). Empacotamento sem assinatura roda em GNU;
  MSVC segue em S1 sem decisão do dono.

## 4. Próximos passos

1. Ponte contínua de eventos (`playback.state`, `track.started`, `track.ended`,
   `position`) no shell: o mac já reemite a família Tauri do Windows a partir de
   `Player::subscribe`, e os dois lados registram Recentes. Falta o throttle de
   `position` e a conferência em Mac real.
2. Fase 4, fatia por tela: auth, home, busca, biblioteca, detalhe, fila e
   settings, nessa ordem, usando os wrappers de `src/lib/ipc/commands.ts`.
3. Decisão do dono sobre MSVC (S1): `tauri build` em GNU gera MSI/NSIS sem
   ferramenta pré-instalada. Sem trocar toolchain até decisão.
4. Comitar `Geist` e `Geist Mono` no `talune-design` e importar `fonts.css`
   quando as fontes existirem.
5. Decidir no `talune-design` o token nativo em `oklch()` sem fallback e o tema
   claro, se o produto tiver tema claro.
6. Trocar os ícones placeholder pelos assets do `talune-design`.
7. Validar com o app rodando: capas de álbum, playlist e mix, capa animada no
   álbum e a seção "Capas" de Configurações. A CSP já cobre o esquema local;
   `blob:` e `tauri::ipc::Response` seguem fora.
8. Empacotamento com assinatura e deep link (o updater já está no shell e nos
   workflows; falta validar o ciclo ponta a ponta com uma 1.1.1 de teste após a
   próxima release); fiação do shell ao
   caminho instalado do sidecar (o supervisor já sobe o binário irmão do
   `current_exe`; falta conferir caminho de instalação com MSI/NSIS);
   pendências de encerramento: dev-talune.ps1 deveria exportar
   `TALUNE_NO_SPAWN=1` para o shell não duplicar spawn; um método de
   encerramento cliente→engine no wire (talune-protocol + talune-core, dono)
   seria instrumento explícito antes do watchdog de 3 s.

## 5. Comandos

```powershell
npm ci
npm run check
npm run test
npm run build

cd src-tauri
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

`npm run build` antes do Cargo: `generate_context!` embute `dist/` e falha sem
ele. No Windows GNU, `dlltool` do MinGW precisa estar no `PATH`.

## 6. Invariantes

- Nenhum token, JWT, `device_code`, URL assinada ou `client_secret` no WebView.
- Nenhum comando fora da lista de `build.rs` e da capability da janela.
- CSP sem wildcard.
- Nenhum código GPL/AGPL no binário.
- UI consome contrato; não faz fork de tipo do protocolo.
- Cor e tamanho vêm de token do `talune-design`.
- Sem Tailwind, sem SSR, sem Node no runtime, sem Chromium embutido.

## 7. Armadilhas conhecidas

- `src/styles/tokens.css` e `fonts.css` são cópias geradas — não editar.
  Para atualizar, rode `npm run sync:tokens` (não há teste de lock no gate;
  a conferência é o SHA em `tokens.lock`).
- CSS global vive em `src/styles/` e é importado uma vez em `main.ts`. O
  componente usa `<style>` scoped; `@scope` só para conteúdo projetado.
- A captura do `dist/` por `generate_context!` acontece em tempo de compilação.
  Mudou a UI, rode `npm run build` antes de `cargo build`.
- O roteador usa hash: link interno é `#/rota`. Deep link do sistema deve ser
  traduzido para `push('/rota')` no handler do plugin.
- A toolchain disponível é GNU. MSVC é bloqueio de ambiente (S1).
- `windres` do MinGW quebra com espaço no caminho. O script `npm run tauri`
  já fixa `CARGO_TARGET_DIR=C:/tleng/tauri-dev` via `cross-env` — `npm run tauri dev`
  funciona direto, sem variável manual. Atalho completo (sidecar + app):
  `dev-talune.ps1` no Desktop (fora do repo) — compila o sidecar se preciso,
  sobe o pipe e abre o app.
- `tauri` está sem `common-controls-v6`: o executável de teste não recebe o
  manifesto v6 e morre em `TaskDialogIndirect`. Ver `docs/status.md`.
- O crate é `rlib` só. `cdylib` no GNU falha com `export ordinal too large`.
- `titleBarStyle` e `hiddenTitle` só têm efeito no macOS. No Windows e no Linux
  a decoração é desligada em `setup` (`set_decorations(false)` sob
  `#[cfg(windows)]`), nunca pelo `tauri.conf.json` — `decorations: false` no
  conf apagaria o frame em todas as plataformas.
- Permissão de janela e menu não entra na `capabilities/main.json`: ela é
  travada pelo teste `capability_grants_exactly_the_declared_commands`, que
  exige exatamente a lista de comandos de aplicação. `core:*` vive em
  `capabilities/window.json`.
- Página do shell não tem título nem subtítulo visíveis: `h1` com
  `tl-visualmente-oculto` e `data-focus-key="route-<nome>"`. Heading de seção
  dentro da página (`h2` do trilho do Explorar, grupos do Feed, seções de
  Mixes e de Ajustes) é conteúdo e fica visível. Cabeçalho de entidade
  (álbum, artista, playlist) também é conteúdo.
- `data-tauri-drag-region` sem `core:window:allow-start-dragging` desenha a
  região e não arrasta. O menu nativo precisa de `core:menu:default`.
- `client_info` é local e não chama o engine: agora devolve `versao` e
  `plataforma`. Falha de IPC em `plataforma.carregar()` cai em `outro`, que é
  tratado como não-macOS.
