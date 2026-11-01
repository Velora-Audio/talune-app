# 12 — Mapeamento tela × Talune × Swift

Data: 2026-11-01. Base do blueprint: `blueprint.json` (24 telas).
Esta versão substitui a leitura anterior, que usou a árvore velha
(`app/src/pages.rs`, 6 rotas, páginas vazias) e por isso marcou o Windows sem
cliente, auth, home, detalhe, biblioteca e player.

## Bases de código

| Lado | Caminho | Referência lida | Estado |
|---|---|---|---|
| Windows UI | `.../velora-wt/port/api/talune-windows/app/src` | branch `feat/library-query`, HEAD `ca79c68` | UI final, busca, sidebar, detalhe, biblioteca, fila, player, qualidade |
| Windows engine | `.../velora-wt/port/api/talune-windows/engine/src` | mesma árvore | `taluned-win`, named pipe, catálogo e biblioteca |
| Core | `.../velora-wt/port/api/talune-core/crates` | mesma árvore | Auth, catálogo, biblioteca, fila, playback, decode |
| Apple | `.../velora-wt/port/apple/talune-apple` | branch `feat/ui-port`, commit `92444be` | Port SwiftUI em código; **não compilado** |
| Blueprint | `docs/tidalfast-blueprint/` | `01..11`, `TELAS-1/2/3.json`, `blueprint.json` | Referência de comportamento |

Todos os `arquivo:linha` abaixo são relativos à raiz do lado indicado. No
Windows, `app/src` para a UI e `engine/src` para o engine. No Apple, a raiz de
`talune-apple`.

A validação manual do Windows está registrada em
`api/talune-windows/docs/specs/ui-port.md:140-155` (UI Automation em Home → álbum
→ artista, biblioteca, fila, player e qualidade). O que falta está listado em
`api/talune-windows/docs/status.md:153-159`: letras/créditos na UI,
`volume.set`, paginação da biblioteca, atalhos, tray, media keys, single
instance e MSIX.

## Como ler os status

| Status | Critério |
|---|---|
| `pronto` | Superfície principal implementada e ligada a dado real. Paridade fina pode faltar; a coluna Notas diz o quê. |
| `parcial` | Fluxo existe, mas falta parte visível do blueprint (aba, modo, ação ou dado). |
| `WIP` | Placeholder, botão inerte ou estrutura sem dado real. |
| `falta` | Não existe no código. |
| `portado` | Código Swift escrito e revisado por inspeção. **Não significa compilado nem ligado ao engine.** |

O lado Swift tem duas ressalvas globais:

1. Nenhum `swift build` ou `swift test` foi executado nesta máquina. O próprio
   repositório registra revisão estática (`README.md:13-16`).
2. Não há FFI. O serviço padrão do app macOS é `UnavailableTaluneService`
   (`macos/Sources/TaluneMac/TaluneMacApp.swift:29-36`; `README.md:47-49`).
   Logo, as telas estão desenhadas, mas não recebem dado do engine.

Por isso a contagem Swift é de **código portado**, separada da contagem
Windows. `0` superfícies Swift compiladas.

## Matriz principal — 24 telas

| # | Tela do blueprint | Windows | Evidência Windows | Swift | Evidência Swift | Notas |
|---|---|---|---|---|---|---|
| 1 | Shell e navegação | `pronto` | `shell.rs:10-44` monta login/now playing/fila; `shell.rs:67-98` grid rail + topbar + conteúdo + player; `shell.rs:100-181` rail; `shell.rs:296-377` voltar/avançar/busca/conta/settings; `route.rs:3-12` rotas tipadas | `portado` | `TaluneShell.swift:7-56`; `TaluneShell.swift:94-199` rail; `TaluneShell.swift:201-262` topbar | Rail tem 5 rotas + conta + Settings. Falta o flyout de coleção da sidebar do tidalfast. Swift idem. |
| 2 | Home | `pronto` | `home_view.rs:22-39`; `home_view.rs:41-99` abas; `home_view.rs:220-255` prateleiras; `home_view.rs:405-525` álbuns; `home_view.rs:526-585` faixas; `app.rs:294-306`; `home.rs:357-486` | `parcial` | `HomeView.swift:10-94`; `AppModel.swift:366-389` | Windows: aba Para você com catálogo real; Editores e Uploads são WIP (`home_view.rs:877-884`). Swift: feed único, sem abas. |
| 3 | Explore | `WIP` | `route.rs:3-12` não tem Explore; `home.rs:170-189` só 3 abas; `engine/src/main.rs:575-582` só `catalog.home/artist/album/playlist/more` | `falta` | `Models/Route.swift:3-12`; `HomeView.swift:10-94` | Sem gênero, humor, década, página de módulo ou shelf própria. As prateleiras da Home são o substituto parcial. |
| 4 | Busca | `pronto` | `search_view.rs:13-63`; `search_view.rs:76-283` escopo/tipos/ordenação/filtros; `search_view.rs:350-510` idle/sugestões/histórico; `search_view.rs:558-602` resultados; `search.rs:386-426`; `search.rs:446-495`; `search.rs:587-623` | `portado` | `SearchView.swift:10-32`; `SearchView.swift:44-148`; `SearchView.swift:334-396`; `AppModel.swift:487-516` | Busca em página, não em dropdown inline. Catálogo e Biblioteca, chips por tipo, sort, filtros de biblioteca, sugestões e histórico de sessão. Swift espelha a estrutura. |
| 5 | Biblioteca e Coleção | `pronto` | `library_view.rs:13-33`; `library_view.rs:35-116` 5 abas + filtro + sort; `library_view.rs:137-162`; `library.rs:9-42`; `library.rs:45-76`; `library.rs:150-191` | `portado` | `LibraryViews.swift:10-134`; `AppModel.swift:1424-1452` | 5 abas: álbuns, artistas, faixas, playlists, favoritos. Faltam mixes, vídeos, compras, salvar para depois, downloads e uploads. Uma página de 50, sem paginação (`library.rs:163-170`). |
| 6 | Detalhe | `pronto` | `detail_view.rs:13-59`; `detail_view.rs:120-160`; `detail_view.rs:162-249` hero; `detail_view.rs:343-388` faixas; `detail_view.rs:390-449` álbuns; `detail.rs:39-61` | `portado` | `CatalogDetailView.swift:3-232`; `Models/Route.swift:10-12` | Álbum, playlist e artista. Mix abre como playlist (o core detecta id de 30 hex). Faltam rádio, perfil, vídeo, bio, similares, créditos, follow e salvar. |
| 7 | Player bar | `pronto` | `shell.rs:391-612`; `shell.rs:635-670` play; `shell.rs:681-720` progresso; `quality.rs:106-182`; `playback.rs:17-187` | `portado` | `TaluneShell.swift:264-490` | Windows: capa ainda é glifo (`shell.rs:395-424`); volume só leitura (`shell.rs:550-557`). Swift: capa real, slider de volume e mute. |
| 8 | Fila — página | `parcial` | `route.rs:3-12` sem rota de fila; `queue_view.rs:10-135` só painel; sem abas Queue/Recent | `parcial` | `Models/Route.swift:3-12`; `QueueView.swift:3-173` | A função existe no painel flutuante. Página dedicada com histórico e abas não existe. |
| 9 | Fila — painel flutuante | `pronto` | `queue_view.rs:10-135`; `queue_view.rs:229-252` overlay; `shell.rs:38-42`; `shell.rs:46-64` docked | `portado` | `QueueView.swift:12-102`; `TaluneShell.swift:29`; `TaluneShell.swift:43` | Windows: 360 de largura (`theme.rs:20`), docked em janela larga. Swift: painel de 360 no shell. |
| 10 | Now playing | `pronto` | `now_playing.rs:9-31`; `now_playing.rs:33-83`; `now_playing.rs:85-144`; `now_playing.rs:174-207`; `now_playing.rs:208-260`; `shell.rs:11-17` | `portado` | `NowPlayingView.swift:11-45`; `NowPlayingView.swift:48-72`; `NowPlayingView.swift:91-150`; `NowPlayingView.swift:197-243` | Windows: takeover sem abas; capa placeholder (`now_playing.rs:95`). Swift: capa real e abas Letra/Créditos/Fila. |
| 11 | Letras | `WIP` | `engine/src/main.rs:511-517` responde `lyrics`; nenhuma referência no app | `WIP` | `NowPlayingView.swift:248-253` placeholder; `TaluneService.swift:138-206` sem método de letras | Sem painel, fullscreen, sync, follow ou estado offline. O engine já tem o dado; falta a tela. |
| 12 | Créditos | `falta` | `detail_view.rs:120-160` só faixas/álbuns; sem modelo nem wire | `WIP` | `NowPlayingView.swift:254-255`; `NowPlayingView.swift:275-311` | Windows: nada. Swift: a aba mostra `description` e IDs de artista/álbum, não créditos reais. |
| 13 | Modo compacto | `falta` | `shell.rs:392` só largura local; `app.rs:837-842` janela mínima 960×640 | `falta` | Sem ocorrência; `TaluneMacApp.swift:9-23` janela única | Sem 320×320, always-on-top, geometria lembrada ou overlay de letras. |
| 14 | Equalizador | `falta` | `main.rs:4-30` sem módulo de EQ; engine sem método | `falta` | Sem ocorrência em `shared/Sources/TaluneKit` ou `macos/Sources` | Sem DSP, bandas, presets, APO/AutoEQ, crossfeed ou bypass bit-perfect. |
| 15 | Visualizador | `falta` | `main.rs:4-30`; engine sem audio tap | `falta` | Sem ocorrência | Só existe no blueprint como plugin. |
| 16 | Fundo do player | `falta` | `now_playing.rs:13-15` fundo sólido; sem chave em settings | `falta` | `NowPlayingView.swift:45` fundo sólido | Sem Blur/Color, scrim, crossfade ou picker. |
| 17 | Volume | `WIP` | `shell.rs:550-557` ícone só leitura + `Noop`; `engine/src/main.rs:430-587` sem `volume.set` | `parcial` | `TaluneShell.swift:460-477` slider + mute; `AppModel.swift:1206-1229` | Windows mostra o volume do status, mas não controla. Swift controla de verdade. |
| 18 | Saída de áudio | `parcial` | `settings_view.rs:127-167`; `engine/src/main.rs:518-530`; `settings.rs:29-62` | `parcial` | `LibraryViews.swift:285-334`; `AppModel.swift:1454-1496` | Lista, seleção e modo exclusivo. Sem popup, formatos suportados, motivo de fallback, resample ou release device. |
| 19 | Menus de contexto | `falta` | `components.rs:110-189` linha só tem play; nenhum menu no app | `parcial` | `TrackListView.swift:24-49` | Swift: menu de faixa com tocar, tocar a seguir, fila, favorito, artista e álbum. Sem menus de álbum, playlist ou artista. |
| 20 | Diálogos | `falta` | Sem `alert`/diálogo; login é overlay (`login_view.rs:87-99`) | `falta` | Sem `alert`/`confirmationDialog`; login é overlay (`LoginView.swift:11-27`) | Sem criar/editar playlist, confirmação, atalhos, bio ou organizar upload. |
| 21 | Toasts | `falta` | Sem fila de toasts no app | `falta` | Sem ocorrência | Erros aparecem inline por página; não há toast com ação, pilha ou pausa no hover. |
| 22 | Offline e erro | `parcial` | `home_view.rs:106-165` banner/blank; `search_view.rs:20-44`; `library_view.rs:14-19`; `detail_view.rs:95-118`; `shell.rs:425-435` | `parcial` | `HomeView.swift:13-20`; `HomeView.swift:31-36`; `LibraryViews.swift:84-101` | Cobre engine offline e erro com retry. Não há modo offline, blank global nem banner persistente. |
| 23 | Uploads | `WIP` | `home.rs:170-189` aba; `home_view.rs:877-884` WIP; engine sem upload | `falta` | `Models/Route.swift:3-12` sem rota; sem ocorrência | Só placeholder de aba no Windows. Sem grade, organizar, editar ou excluir. |
| 24 | Tray e integração nativa | `WIP` | `settings_view.rs:28-46` toggle; `app.rs:760-761` grava flag local; `main.rs:4-30` sem tray | `WIP` | `AppModel.swift:123` flag; `LibraryViews.swift:336-373`; `TaluneMacApp.swift:8-27` sem `MenuBarExtra` | Sem tray, media keys, SMTC, single instance, link handler ou notificação de faixa. |

## Contagem final

| Lado | Pronto/portado | Parcial | WIP | Falta | Total |
|---|---:|---:|---:|---:|---:|
| Windows | 8 | 3 | 5 | 8 | 24 |
| Swift (código) | 7 | 6 | 3 | 8 | 24 |

Windows pronto: shell, Home (Para você), busca, biblioteca, detalhe, player
bar, fila flutuante e now playing.
Windows parcial: fila página, saída de áudio e offline/erro.
Windows WIP: Explore, letras, volume, uploads e tray.
Windows falta: créditos, compacto, EQ, visualizador, fundo do player, menus,
diálogos e toasts.

Swift portado: shell, busca, biblioteca, detalhe, player bar, fila flutuante e
now playing.
Swift parcial: Home, fila página, volume, saída de áudio, menus e offline/erro.
Swift WIP: letras, créditos e tray.
Swift falta: Explore, compacto, EQ, visualizador, fundo, diálogos, toasts e
uploads.

**Swift: 0 compilados; 16 superfícies têm código (7 portadas, 6 parciais, 3 WIP) e 8 não existem.**

## Superfícies de apoio (fora das 24)

| Superfície | Windows | Evidência Windows | Swift | Evidência Swift | Nota |
|---|---|---|---|---|---|
| Login external | `pronto` | `login_view.rs:187-340`; `app.rs:786-819`; `engine/src/auth.rs:67-86` | `portado` | `LoginView.swift:11-189`; `AppModel.swift:790-846` | Abre navegador, cola URL final, expira e cancela. Device flow TV também existe. |
| Settings básicas | `pronto` | `settings_view.rs:9-53`; `settings.rs:20-95` | `portado` | `LibraryViews.swift:230-405`; `AppModel.swift:1454-1496` | Conta, qualidade, dispositivo, exclusivo, bandeja e auto-start. |
| Settings detalhados | `parcial` | `settings_view.rs:9-53` tem 4 grupos; sem `settings.get/set` | `parcial` | `LibraryViews.swift:230-405` | Faltam os 50 registros/66 chaves, persistência, tema, idioma, downloads, proxy, updates e EQ. |
| Qualidade (TTFS no core) | `pronto` | `quality.rs:106-182`; `playback.rs:87-187`; `engine/src/main.rs:432` | `portado` | `Models/Quality.swift:85-257`; `TaluneShell.swift:452-459` | Badge mostra tier pedido, formato entregue, downgrade, modo e device. TTFS é medido no core (`talune-core/crates/talune-playback/examples/ttfs_bench.rs:17`), não exibido na UI. |
| Coleção na sidebar | `falta` | `shell.rs:149-166` só 5 rotas | `falta` | `TaluneShell.swift:94-199` só rotas primárias | O blueprint pede flyout e lista de playlists; nenhum dos dois tem. |
| Feed editorial (Editores/Uploads) | `parcial` | `home_view.rs:877-884`; `home.rs:170-189` | `falta` | `HomeView.swift:10-94` sem abas | Windows só tem a aba Para você com dado real; as outras duas são WIP. |
| Compras e salvar para depois | `falta` | `library.rs:9-16` só 5 abas; `route.rs:3-12` | `falta` | `LibraryViews.swift:23-36`; `Models/Route.swift:3-12` | Nenhum dos dois lados tem aba, rota ou modelo. |

## O que já existe e pode ser reaproveitado

| Item | Evidência | Uso |
|---|---|---|
| Cliente do engine | `engine/mod.rs:301-418`; `engine/driver.rs` | Pipe, `hello`, request/response, eventos, reconexão e supervisor |
| Rotas tipadas | `route.rs:3-12`; `route.rs:71-94` | Home, busca, biblioteca, favoritos, playlists, settings e catálogo com id |
| Histórico | `route.rs:45-95`; testes `route.rs:97-164` | Back/forward com descarte da pilha futura |
| Home | `home.rs:357-486`; `home_view.rs:220-585` | Prateleiras, atalhos, álbuns, faixas, paginação e “mais” |
| Busca | `search.rs:386-623`; `search_view.rs:76-602` | Escopo, tipos, sort, filtros, sugestões, histórico e resultados |
| Biblioteca | `library.rs:150-191`; `library_view.rs:35-162` | 5 abas, filtro, sort e estados |
| Detalhe | `detail.rs:39-61`; `detail_view.rs:162-449` | Hero, meta, play/shuffle, faixas e discografia |
| Fila | `queue.rs:41-197`; `queue_view.rs:10-252` | Shuffle, repeat, remover, topo, limpar e dock |
| Player | `playback.rs:17-187`; `shell.rs:391-720` | Status, posição, transporte, progresso e erro |
| Qualidade | `quality.rs:106-182` | Tier, formato, downgrade, modo e device |
| Componentes | `components.rs:71-301` | Cover, estado vazio, badge, linha de faixa e linha de setting |

## Desvios de token contra o tidalfast

| Token | Talune | tidalfast | Ação |
|---|---|---|---|
| Accent | `#33ffee` (`theme.rs:14`) | `#33ffee` | Igual. |
| Rail | 240 / 72 (`theme.rs:16-17`) | 240 / 72 | Igual. |
| Top bar | 56 (`theme.rs:18`) | 56 | Igual. |
| Player bar | 88 (`theme.rs:19`) | 88 | Igual. |
| Surface | `#18181b` (`theme.rs:4`) | `#18181b` | Igual. |
| Borda | branco a20 (`theme.rs:12`) | `hairline white a20` | Igual. |
| Janela mínima | 960 × 640 (`theme.rs:27-28`) | 760 × 520 | Reduzir ou justificar. |
| Coluna de conteúdo | 1440 (`theme.rs:24`) | 1500 (1540 com padding) | Alinhar. |
| Cartão | 176 (`theme.rs:26`) | 204 | Alinhar antes da biblioteca plena. |
| Padding de página | 20 (`theme.rs:21`) | 24 | Alinhar. |
| Fila | 360 (`theme.rs:20`) | 334 | Alinhar. |
| Texto secundário | `#afafb6` (`theme.rs:7`) | `#8c8c8c` secondary; `#afafb6` menu | Separar secondary de menu_secondary. |

## Lacunas por camada

### UI Windows

O casco e as telas de conteúdo principais existem. Faltam 16 superfícies ou
partes: créditos, compacto, EQ, visualizador, fundo do player, menus, diálogos,
toasts, letras, uploads, tray, Explore, fila página, volume editável, settings
detalhados e saída de áudio completa.

Prioridade dentro da UI:

1. Volume editável e letras, porque o engine já tem metade do caminho.
2. Menus, diálogos e toasts, porque destravam o uso diário de biblioteca.
3. Explore/feed editorial e abas restantes da biblioteca.
4. Créditos, downloads/offline, compras e salvar para depois.
5. Settings completos, EQ, visualizador, fundo, compacto e tray.

### Protocolo e engine

Implementado no engine (`engine/src/main.rs:430-587`): `ping`, `status`,
`play`, `pause`, `resume`, `stop`, `next`, `previous`, `seek`, `queue.get/set`,
`search`, `suggest`, `track`, `lyrics`, `devices.list`, `device.select`,
`exclusive.set`, `cache.*`, `library.stats`, `library.sync`, `library.query`,
`auth.*`, `catalog.home/artist/album/playlist/more`.

Ausente ou incompleto:

| Domínio | Falta |
|---|---|
| Settings | `settings.get`, `settings.set`, modelo e persistência |
| Volume | `volume.set`, mute |
| Biblioteca | mutações: criar/editar playlist, adicionar/remover faixa, salvar item, seguir artista |
| Coleção | mixes, vídeos, compras, salvar para depois, downloads e uploads |
| Catálogo | rádio, perfil, gênero, humor, década, shelf de Explore; mix não tem tipo próprio |
| Créditos | modelo de créditos de faixa e álbum |
| Mídia | EQ, audio tap, normalização, crossfeed |
| Sistema | tray, media keys, SMTC, single instance, link handler |

Sem esses métodos, a UI até pode ser desenhada, mas fica com dado falso.

### Core

O core é a camada mais madura. Já tem OAuth PKCE, device flow, busca
multi-entidade, sugestões, correção, faixa, álbum, faixas de álbum, top tracks
de artista, faixas de playlist, home, biblioteca SQLite, fila, shuffle, repeat,
autoplay, cache, decode FLAC/AAC e playback.

Faltam no core para o blueprint:

- Explore: shelves editoriais, gêneros, humores e décadas.
- Rádio, perfil público e vídeos; mix não tem tipo próprio.
- Créditos de faixa e de álbum.
- Mutações de biblioteca e playlist.
- Fila de download por item com progresso.
- Uploads e edição de release.
- EQ, crossfeed e tap de áudio.
- Métricas de TTFS expostas ao app.

### Swift

O port cobre shell, home, busca, biblioteca, detalhe, fila, now playing, player,
login, settings e qualidade. O que falta é diferente do Windows:

1. **Compilar.** Nenhum build foi rodado; o código pode ter erro de tipo,
   import ou disponibilidade de API.
2. **FFI.** Sem UniFFI, `UnavailableTaluneService` é o padrão. Nenhuma tela
   recebe catálogo, fila ou playback real.
3. **Paridade de superfície.** Faltam Explore, compacto, EQ, visualizador,
   fundo, diálogos, toasts, uploads e tray; letras e créditos são placeholder.
4. **Testes.** Inspeção estática não substitui `swift test` nem execução do app.

## As lacunas que mais afastam do TIDAL moderno

| # | Lacuna | Por que pesa | Camada | Depende de |
|---|---|---|---|---|
| 1 | Letras | O engine já responde `lyrics`; falta a tela e o sync. | UI | `lyrics`, eventos de posição |
| 2 | Menus, diálogos e toasts | Sem eles, biblioteca e playlist não são operáveis no dia a dia. | UI + protocolo | Mutações de playlist e favorito |
| 3 | Explore e feed editorial | É a entrada do produto; hoje só existe a Home. | UI + core + protocolo | Shelves, gêneros, módulos |
| 4 | Settings completos | Só 4 grupos; faltam 50 registros, persistência e busca. | UI + protocolo + engine | `settings.get/set` |
| 5 | Créditos | Aba existe no blueprint e não tem modelo em nenhum lado. | UI + protocolo + core | Modelo de créditos |
| 6 | Downloads e offline | Cache não é fila de download nem modo offline. | UI + protocolo + core | Fila de download, política offline |
| 7 | Volume | Botão existe, mas é só leitura e `Noop`. | UI + protocolo + engine | `volume.set`, mute |
| 8 | Biblioteca plena | Faltam mixes, vídeos, compras, salvar depois, downloads e uploads. | UI + protocolo + engine | Listagens e mutações |
| 9 | EQ e visualizador | Ausentes em todas as camadas. | Core + UI + engine | DSP, presets, audio tap |
| 10 | Tray, compacto e fundo | Fecham a experiência de desktop, mas não bloqueiam escuta. | UI + engine | Janela, tray, media keys |

Fora do top 10, mas ainda relevantes: créditos de álbum, TTFS na UI, link
handler, notificação de faixa e i18n.

## Leitura por produto

O Talune Windows deixou de ser casco. Ele já conversa com o engine, autentica,
carrega Home, busca, abre álbum/playlist/artista, lista biblioteca, enfileira,
toca, mostra now playing e selo de qualidade. A distância para o TIDAL moderno
agora é de **acabamento de superfícies e mutações**, não de fundação.

O que ainda impede a paridade: letras, menus/diálogos/toasts, Explore, settings
completos, créditos, downloads/offline e as abas profundas da biblioteca. O
volume é a menor lacuna de código e a mais visível no player.

O Swift é um port de UI, não um cliente funcional. O código existe e cobre a
maior parte das telas, mas não foi compilado e não tem FFI. A ordem correta é
compilar, ligar o serviço, rodar em macOS e só então comparar paridade.
