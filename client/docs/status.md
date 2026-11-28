# Status

Data: 2026-11-26. Monorepo, cliente `1.1.1`, wire `1.25`. O histórico abaixo é
o do cliente; caminhos de código agora são relativos a `client/`. Entradas
antigas podem citar workflows/tokens de antes do ADR 0006; a operação atual
está em `docs/github.md` e no `README.md` da raiz.

## Feito

- Lote de usabilidade v2 (2026-11-16, feat/v2-usabilidade). (1) Tocando agora: o Tab da tela cheia inclui os focáveis da `.reprodutor`, o Esc fecha com o foco na barra ou no painel da fila (o bail-out por `defaultPrevented` preserva o Esc do `Volume` e da `FolhaQualidade`) e o fundo do blur só é escrito pela capa corrente — versão no closure do `$effect` descarta `onload` atrasado e sem capa o fundo é limpo. (2) No macOS, `.arrasto-topo` ganha `z-index: var(--tl-z-toast)` para arrastar a janela com a tela cheia aberta (antes sem camada, coberta pela 200; abas começam em 32 px, sem sobreposição). (3) Coleção: `sortearColecao` consome o retorno booleano de `tocarEscopo` (nunca lança) e preenche `erroFila` com `biblioteca.erro.consulta` em `false`; `tocarRecente` e `tocarGrupo` ganham `ocupadoId` com guarda de entrada e liberação no `finally`, no padrão de `LibraryRecentes.svelte`. (4) `Trilho` recebe `ocupadoId` opcional e repassa `ocupado` ao `Cartao` (`aria-busy` + `disabled` no play), API compatível com os demais chamadores. (5) Código morto de `tocarBibliotecaEmbaralhada` removido: chave `player.biblioteca-vazia` dos 3 dicionários e `origemDaBiblioteca` de `src/lib/tocador/origem.ts` (sem chamador de produção; os testes de `linhaDaOrigem`/`destinoDaOrigem` do kind `library` continuam com literal, pois `ORIGEM_MUSICAS` em `colecaoTocar.ts` ainda produz o kind). (6) Barra de espaço alterna reprodução fora de controle que consome espaço: `button`, `a[href]` e `summary` saíram da lista de bloqueio (clicar num cartão deixava o foco nele e o espaço parava); campos de texto, roles com espaço próprio (inclusive `menuitem`) e controles dentro de `.reprodutor` — barra e folha de qualidade — continuam imunes, e o `role="dialog"` não bloqueia para a tela cheia responder; guard em `src/lib/tocador/atalhoEspaco.ts` na ordem tecla → modificadores → campo → role → `.reprodutor`. Specs `2026-11-15-tocando-agora.md` §10-11. Gate: `npm run check` (0 erros, 0 avisos), `npm run test` (149 arquivos, 1792 testes), `npm run lint:css` (73 .svelte) e `npm run build` verdes. Não rodou: app Tauri em execução.

- Tocando agora consertada em janela estreita (2026-11-16). As regras de `.aba`, `.fechar`, `.miolo` e `.capa` estavam dentro de um `@media (width >= 64rem)` aberto por engano e nunca fechado: abaixo de 1024 px o fechar colapsava a 0×0, sem `inline-size`/`block-size`, e o `.capa-imagem` ficava sem regra, saindo no tamanho intrínseco da imagem. O bloco voltou para a raiz do `<style>`. Medido no Edge headless em 760, 980, 1280 e 1530 px: o fechar fica 32×32 com `elementFromPoint` nele e a capa em 142, 230, 243 e 321 px. `TocandoAgora.test.ts` passou a conferir o equilíbrio das chaves do `<style>` e a profundidade zero dessas regras. Spec `2026-11-15-tocando-agora.md` §9. Gate: `npm run check` (0/0), `npm run test` (149 arquivos, 1787 testes), `npm run lint:css` (73 .svelte) e `npm run build`.

- Tocando agora: só a capa, abas ao lado dos botões de janela e sem faixa não abre (2026-11-16). (1) Ficou só a capa centrada; o `.painel` ganhou `grid-template-columns: minmax(0, 1fr)` para o `100%` da capa ter base definida (sem isso a coluna implícita vira `auto` e a capa colapsa para 40 px). (2) O texto "Tocando agora" saiu da tela: o diálogo usa `aria-label`. (3) As abas são texto (`Fila de reprodução` com `aria-pressed` + `Letras`) e o fechar usa `bx-minimize` — `bx-minus` era o glifo errado. (4) A faixa das abas vive 32 px abaixo do topo, logo abaixo dos botões de janela no Windows (recuando a largura deles) e no mesmo alto à direita no macOS; em `inset-block-start: 0` a faixa de arrasto da barra de título (camada 400) engolia os cliques, porque a tela cheia vive na 200. Com a fila aberta ela recua para a esquerda do painel. (5) Sem faixa tocando, `L` não abre e a tela fecha sozinha se a fila esvaziar (`temFaixa`). Gate: `check` 0/0, `test` (149 arquivos, 1786 testes), `lint:css` (73 .svelte), `build`.

- Tocando agora só com a capa, fila como texto e arrasto de janela restaurado (2026-11-16). (1) Título, artistas, álbum e links saíram da tela cheia: fica só a capa, centrada, `min(--tl-size-now-playing-cover, 63% de --altura-miolo, 100%)`. (2) As abas viraram texto: `Fila de reprodução` (`fila.painel-rotulo`) com `aria-pressed` alternando o painel, `Letras` desabilitada e o fechar com glifo `minimizar` (`bx-minus`); `player.tocando-agora.abrir-fila` saiu dos 3 dicionários. (3) Arrastar a janela voltou com a tela aberta: com `BarraTitulo` em `data-sobre`, `.marca` sai e a auto-colocação punha `.arrasto` na coluna 1 (`auto`), largura 0. Agora `.marca`/`.arrasto`/`.controles` declaram `grid-column: 1`/`2`/`3`; no Edge headless o `elementFromPoint` no topo devolve `.arrasto` com `data-tauri-drag-region`. Gate do cliente: `npm run check` (0/0), `npm run test` (149 arquivos, 1784 testes), `npm run lint:css` (73 .svelte), `npm run build`.

- Capa de Tocando agora corrigida de verdade (2026-11-16). A tentativa anterior declarava `max(var(--tl-space-none), …)` e `calc(50vi - var(--tl-space-none))`: `0` unitless não é `<length>`, então `min()` era inválida e o navegador descartava o `grid-template-columns` inteiro — sobrava uma coluna e a capa ocupava a largura toda (1162 px na janela do usuário). Agora não há mistura de tipos: `--capa-lado: min(--tl-size-now-playing-cover, calc(--altura-miolo * 0.63), 50vi)`, com `[data-fila]` subtraindo `--tl-size-queue-panel` só acima de 64rem. Medido no Edge headless com os tokens reais: 1530×845 → capa 321, duas colunas (321 + 1106); com fila 321 + 752. `.camada` passou a `overflow: clip` (a entrada desliza 12 px e criava barra de rolagem transitória): `clientWidth == offsetWidth`, sem rolagem. Gate do cliente: `npm run check` (0/0), `npm run test` (149 arquivos, 1784 testes), `npm run lint:css` (73 .svelte), `npm run build`.

- Player estável e capa do tamanho do TIDAL (2026-11-16). (1) A barra do player volta a ocupar a largura da janela nas duas variantes (`grid-column: 1 / -1`): com a fila aberta ela não desloca nem estreita, como no tidalfast, onde a barra é largura cheia e o painel fica acima dela. (2) A capa de Tocando agora passa a seguir a fórmula da referência: `min(--tl-size-now-playing-cover, 63% da altura livre, metade da janela menos a fila)`, com `--altura-miolo` descontando barra de título, barra do player e respiros — acaba a capa gigante e a rolagem em janela pequena. (3) O empilhamento virou `@media (width < 40rem)` em vez de container query, então abrir a fila não empilha a capa no desktop. Gate do cliente: `npm run check` (0/0), `npm run test` (149 arquivos, 1782 testes), `npm run lint:css` (73 .svelte), `npm run build`.

- Filas e letras na posição do TIDAL: a fila sobrevive à tela cheia (2026-11-16). (1) A coluna da fila sobe para `--tl-z-dialog` e o `.reprodutor` também, com o empate resolvido pela ordem no DOM — a fila fica visível e clicável por cima do blur de Tocando agora, e a barra/popup de volume continuam acima dela. (2) Com a fila aberta, `.painel[data-fila]` da tela cheia reserva `calc(var(--tl-size-queue-panel) + var(--tl-space-xl))` à direita, no molde do `page_reserve` do tidalfast (`right = floating_rect.left - 8`), e a capa recentraliza. (3) O cabeçalho voltou a ter abas: pílula `Letras` desabilitada e botão de fila com `aria-pressed`, sem fechar a tela. (4) Teclado: o Tab do diálogo alcança `[data-fila-painel]`; Esc só fecha a tela cheia com o foco dentro dela. Spec `2026-11-09-painel-fila.md` §13 e `2026-11-15-tocando-agora.md` §8. Gate do cliente: `npm run check` (0/0), `npm run test` (149 arquivos, 1781 testes), `npm run lint:css` (73 .svelte), `npm run build`.

- Fila única: o `aside` da barra é a única fila, e vira cartão (2026-11-16). (1) `FilaEmbutida.svelte` foi removido e, com ele, `exibir()`/`ocultarExibicao()` do `FilaPainel`: a tela "Tocando agora" não desenha mais uma segunda lista com outra ordem. (2) As abas dão lugar a um botão "Abrir fila" no cabeçalho da tela cheia, que fecha a tela e abre o painel da barra (`player.tocando-agora.abrir-fila`; as chaves `abas`, `fila`, `letras`, `letras-em-breve` e `fila-texto` saíram dos 3 dicionários). (3) O ícone da fila passa a ser o último controle da lateral na `PlayerBar` e na `PlayerPill`, para ele não andar com a largura do selo de qualidade. (4) O painel é cartão em qualquer largura (borda hairline, `--tl-radius-lg`, fundo misturado, `--tl-elevation-3`), recua `--tl-space-sm` da borda da janela, termina acima da pill pela variável `--fila-recuo-inferior` da casca e entra deslizando `--tl-space-xxl`. Specs `2026-11-09-painel-fila.md` (§3 e §12) e `2026-11-15-tocando-agora.md` (§8) revisadas. Gate do cliente: `npm run check` (0/0), `npm run test` (149 arquivos, 1778 testes), `npm run lint:css` (73 .svelte), `npm run build`.

- Histórico tocável, coleções só com curtidas, selos de recentes e Tocando agora refeita (2026-11-16). (1) `/library/historico` ganha play por execução (`tocador.tocarLista` na ordem do dia, origem de seção), com o mesmo padrão de revelação da barra. (2) Shuffle de álbum/artista nas coleções resolve **só favoritos** no core (`scope.rs`), sem queda para o catálogo; contêiner sem curtidas vira `not_found` (spec do core §10). (3) `recent_albums.rs` devolve `tracks` também em álbum salvo, e a grade mostra os dois selos quando há salvamento e curtidas. (4) Dono da playlist: sync de favoritos grava `subtitle` com `playlist_owner` (`talune-api` exposto), então a coleção mostra o criador. (5) Configurações: conteúdo deixa de ter `max-inline-size: 50ch`. (6) Tocando agora: backdrop cobre a janela inteira (inclusive atrás do player), pill/barra ficam transparentes sobre o blur, barra de título sobe de camada (X/□/— clicáveis; no mac semáforos com blur atrás), slide em 400ms, capa grande à esquerda com coluna à direita e abas Fila (abre o painel existente) e Letras (desabilitada até existir). Sidecar reconstruído para o dev pegar o core. Gate do cliente: `npm run check` (0/0), `npm run test` (149 arquivos, 1778 testes), `npm run lint:css` (73 .svelte), `npm run build`. Gate do core: `talune-api`/`talune-library`/`talune-engine-dispatch` com `cargo fmt --check`, `clippy -D warnings` e `cargo test` verdes.

- Play uniforme na hub, erro de fila unificado e kit sem `tier` fantasma (2026-11-16). Três planejadores GLM-5.3 Flash (esforço máximo, só leitura) viraram implementação em fatias, só no cliente. (1) Hub: os cinco carrosséis oferecem play por cartão pela regra de tipo (`tocarItemDeColecao`/`tocarEntradaDeRecentes` em `src/lib/tocarCartao.ts`; `Library.svelte` sem `catalog*`, travado por teste), com fallback abrindo o destino; spec nova `2026-11-16-play-uniforme-na-hub.md`. (2) Erro de fila unificado: falha ou lista vazia vira alerta inline na barra e nos recentes (`mensagemFilaVazia`/`mensagemDeFila` em `colecaoTocar.ts`, chaves `comum.fila-montagem-vazia/falha` + `falha.engine` nos 3 dicionários; `descreverErroBiblioteca`/`rotuloTotal` extraídos para `src/lib/colecaoTexto.ts`), sem navegação silenciosa; acabou o pt-BR hardcoded. (3) Barra: alvo de toque de 48px em `pointer: coarse` via `::before`, roving por setas inclui os plays, `title` do botão removido. (4) `/library/recentes`: `h1` visível com contagem, play com `ocupado` (`disabled` + `aria-busy` no `Cartao`), selo de curtidas em tint com contorno, grade com container e fallback de 2 colunas, `verTudo` nos estados de erro/vazio, cópia de vazio própria. (5) `Trilho`: medidas com leitura antes da escrita, scroll com rAF coalescido e listener passivo. (6) `tier` fantasma removido do `Cartao`, do `ItemTrilho` e de todos os mappers (contrato `qualityTier` intacto; selos reais do player não mexidos). Specs revisadas (`2026-11-14-play-nos-tocados-recentes.md` §1/§4-5, `2026-11-11-recentes-tocavel.md` §10-12, `2026-11-09-colecao-hub-e-playlists-na-barra.md` §2/§8, `2026-11-09-recentes-sidebar.md` §10). Gate: `npm run check` (0 erros, 0 avisos), `npm run test` (149 arquivos, 1776 testes), `npm run lint:css` (73 .svelte) e `npm run build` verdes. Não rodou: app Tauri em execução (validar toque, D-pad, 2 colunas em janela estreita e o play por grupo na hub).

- Bandeja e "fechar continua tocando" desde o boot (2026-11-15, feat/v2-tray, fatia 1 do briefing de usabilidade v2). Dois problemas do mesmo fluxo: a flag `janela.fechar` nascia desligada a cada boot (só era sincronizada quando Configurações abria) e, com a janela escondida, não havia ícone para voltar nem para sair. Agora o shell é dono da preferência: `src-tauri/src/janela.rs` grava `janela.json` em `app_config_dir` (padrão do `updater.json`), `commands::restaurar_fechar_oculta` carrega no `setup` antes da janela abrir (arquivo ausente ou corrompido → `false`), `janela_fechar_oculta_set` grava estado e arquivo e o comando novo `janela_fechar_oculta_get` devolve `{ oculta }` para a UI. O store `fecharContinuaTocando` lê o shell ao iniciar (`main.ts`), migra uma vez o valor antigo do `localStorage` e apaga a chave; `sincronizar()` relê o shell em vez de empurrar a escolha. `src-tauri/src/tray.rs` monta o `TrayIconBuilder` do Tauri 2 (feature `tray-icon` do crate já usado, sem dependência nova) com o ícone do app, tooltip `Talune` e menu `Mostrar Talune`/`Tocar/Pausar`/`Próxima`/`Anterior`/`Sair`: clique esquerdo reexibe e foca a janela, o menu abre no botão direito, `Sair` usa `app.exit(0)` e passa por `RunEvent::Exit` → `shutdown_engine`, e os itens de reprodução chamam `queue_status`/`queue_pause`/`queue_play`/`queue_next`/`queue_previous` sem duplicar regra (erro do engine no menu é ignorado). Rótulos em pt-BR/en/es pelo idioma do sistema (`Win32_Globalization` no `windows`, `LC_ALL`/`LC_MESSAGES`/`LANG` nos demais; desconhecido cai em pt-BR). Texto de `ajustes.janela.fechar.descricao` nos três dicionários cita a bandeja e o `Sair`. Spec `docs/specs/2026-11-15-bandeja-e-fechar.md`; gaps: rótulo de Tocar/Pausar não reflete o estado, idioma da bandeja no macOS aberto pelo Finder cai em pt-BR, menu sem separador antes de Sair. Gate: ver abaixo. Não rodou: app Tauri em execução (validar §Fronteiras: ícone na bandeja, clique esquerdo, menu, Sair com áudio parando, fechar com a opção ligada após reiniciar).
- Busca e layout das Configurações (2026-11-15, feat/v2-settings). O índice da busca deixou de ser pt-BR fixo: `CATALOGO_CONFIGURACAO` guarda chaves de i18n e palavras por idioma e `itensConfiguracao(dicio, idioma)` resolve título, descrição e seção no idioma ativo (en: `window`, `update`, `account`; es: `ventana`, `actualización`, `cuenta`). `normalizarConfiguracao` dobra `-`, `_`, `.` e `/` em espaço e colapsa espaços, então `bit perfect` casa `bit-perfect` e `last fm` casa `last.fm`, mantendo a remoção de acento. O termo vive em `src/lib/configuracoes/buscaTermo.svelte.ts` e sobrevive à troca de seção e ao deep link; o efeito de scroll não rola enquanto a busca filtra; Esc com o campo vazio tira o foco (`SettingsSearch`). O índice lateral lista todas as seções com contagem por seção, seção com zero resultados fica `aria-disabled` e fora da ordem de tab, e um `role="status"` com `aria-live` anuncia "N resultados". `sobre.versao` entra no filtro como as demais; a seção Integrações não some mais com `scrobble.disponivel = false` — a linha `scrobble.lastfm` fica desabilitada com a nota "Indisponível no contrato atual." e segue achável; `SettingsEmpty` repete o termo digitado. Layout: título visível no topo com a busca à direita, seções em cards como antes, só tokens. Sem id de seção ou linha alterado, sem comando novo, sem tocar em `janela.fechar` nem em `src-tauri`. Spec `2026-11-15-configuracoes-busca.md`. Gate: `npm run check` (0 erros, 0 avisos), `npm run test` (145 arquivos, 1715 testes), `npm run lint:css` (72 .svelte), `npm run build` e `src-tauri` com `cargo fmt --all --check`, `clippy --all-targets -- -D warnings` e `cargo test` verdes. Não rodou: app Tauri em execução (validar a busca em en/es e os contadores do índice).
- Tocando agora em tela cheia (2026-11-15, feat/v2-tocando). A capa da barra vira botão ("Abrir Tocando agora", desabilitado sem faixa) que abre um overlay `role="dialog"` com a capa em 640 (ou o maior tamanho do molde via `capaGrande` no `FotoFaixa`, calculado no `Tocador` a partir do mesmo `TrackRef`), título, artistas e álbum pelos mesmos links da barra (helper `linksDaFaixa`) e `Controles`/`Progresso` reutilizados, sem regra de reprodução nova. Fundo é a própria capa duplicada com `blur(var(--tl-size-player-blur)) saturate(1.3)`, `scale` e véu em `--tl-color-scrim`/`--tl-color-now-playing-tint`; entrada, revelação da capa e deriva do fundo só dentro de `prefers-reduced-motion: no-preference`. Store `tocandoAgora` guarda e devolve o foco (só se o alvo seguir na árvore); Esc, botão fechar e `pointerdown` fora do painel fecham, e a tecla L alterna fora de campo de texto no mesmo `keydown` da barra de espaço. Nenhum comando Tauri novo, nenhum campo novo no core, nenhuma rota nova. Lacunas de token registradas na spec (blur de tela cheia, crossfade longo, escala e gradiente). Vermelho primeiro em `tocandoAgora.test.ts`, `atalhoTocandoAgora.test.ts`, `TocandoAgora.test.ts`, `FaixaAtual.test.ts`, `Tocador.test.ts` e `App.test.ts`. Gate: `npm run check` (0 erros, 0 avisos), `npm run test` (147 arquivos, 1727 testes), `npm run lint:css` (73 .svelte), `npm run build`, `cargo fmt --all --check`, `clippy --all-targets -- -D warnings` e `cargo test` (173) verdes. Não rodou: app Tauri em execução (validar §7 da spec: clique e L para abrir, Esc/fundo/botão para fechar, foco de volta na capa, troca de faixa com a tela aberta e movimento reduzido).

- Dono da playlist no cabeçalho (2026-11-14, feat/settings-scrobble-colecao, item 5 do briefing). O dono existe no contrato: `CatalogDetailItem.subtitle` vem do core via `playlist_owner` (`talune-api/src/catalog.rs:1701` e `:1878`; nome do criador, "TIDAL" em editorial, `null` sem criador) e o cabeçalho de `Detail.svelte` já o renderizava; o errado era o fallback inventado "Vários Artistas" quando o wire manda `null` (inferência, R1) e o rodapé de copyright usando o dono (ou "Talune") como holder em página de playlist. Agora `artistaDoCabecalho` exibe só o que o wire manda e nada quando não manda; `.linha-artista` do `CabecalhoAlbum` não monta sem dono; copyright fica só no álbum. Sem texto novo de i18n (dono é dado do wire; sem dono, nada aparece). Vermelho primeiro em `CabecalhoAlbum.test.ts` (render) e `Detail.test.ts` (tripwire). Aba Playlists da Coleção já exibia `item.subtitle` na linha; gap do core registrado (somente leitura): o sync de favoritos grava `subtitle` vazio para playlist (`talune-library/src/lib.rs:1618` descarta `creator.name`), proposta na spec `2026-11-14-dono-da-playlist.md` — preencher com `playlist_owner` no sync, sem bump de wire. Gate: ver abaixo. Não rodou: app Tauri em execução e Cargo (Rust não tocado).

- Configurações com Janela, scrobble ao vivo e idioma instantâneo (2026-11-14, feat/settings-scrobble-colecao). Seção Janela nova (`janela.fechar`) com a preferência local opt-in "Fechar continua tocando" (desligada por padrão): ligada, fechar a janela no Windows/Linux esconde com `prevent_close()` + `hide()` e o áudio segue; comando novo do shell `janela_fechar_oculta_set` com estado gerenciado que nasce desligado, `sincronizar()` repõe o flag quando as Configurações abrem, recusa do shell reverte a escolha. Sem tray nesta fatia (Fase 5 do GOALS): reabrir é por novo processo, via single instance. Seção Integrações ganha "Ouvindo agora" (faixa atual do Tocador, com título, artista e marca de pausado) e a contagem de pendentes refresca a cada troca de faixa (`scrobble.atualizarStatus()` num efeito sobre `tocador.faixaId`); o envio do now-playing ao Last.fm no `track.started` é gap de protocolo/core (`track.updateNowPlaying` existe no core, sem método no wire para o cliente disparar por início de faixa) e está registrado na spec. Idioma: corrigida a fuga de "Sistema" — `resolverIdiomaSistema()` resolve a etiqueta do navegador sem ler a preferência gravada e `definirPreferenciaIdioma` grava o valor bruto por último, então voltar ao sistema sobrevive ao reinício. Ordem de seções trava em conta, áudio, aparência, idioma, janela, integrações, sobre, com ids anteriores intactos e deep link `#/settings/janela`. Inspirado no comportamento de `keep_playing_when_closed` do tidalfast (labs, somente leitura). A spec pedida `tasks/spec-settings-ia.md` não existe; a spec da fatia é `docs/specs/2026-11-14-settings-janela-scrobble-ao-vivo.md`. Gate: `npm run check` (0 erros, 0 avisos), `npm run test` (141 arquivos, 1672 testes), `npm run lint:css` (72 .svelte), `cargo fmt --all --check`, `clippy --all-targets -- -D warnings` e `cargo test` (167) verdes no `src-tauri` (sidecar copiado do checkout principal e `CARGO_TARGET_DIR` fora de caminho com espaço; pré-requisitos de ambiente, sem relação com a mudança). Não rodou: app Tauri em execução (validar §6 da spec: idioma instantâneo, fechar com áudio seguindo, "Ouvindo agora" na troca de faixa).
- Atualização automática assinada (2026-11-14, feat/updater). Shell conduz via `tauri-plugin-updater` (30 s após abrir, a cada 6 h, manual em Sobre): estado `ocioso/verificando/disponivel/baixando/pronto/reiniciar/erro/atualizado` por `talune://updater-status`, comandos `updater_estado/verificar/baixar_instalar/instalar/reiniciar/adiar/auto_get/auto_set`; o modo automático só baixa (guarda os bytes, `pronto`) com toggle ligado (padrão, em `updater.json`) e sem reprodução; instalar exige "Instalar e reiniciar" e, no macOS, relançar exige "Reiniciar agora" (o shell encerra o sidecar antes de instalar); endpoint sem `latest.json` ou plataforma ausente vira `atualizado` silencioso. `tauri.conf.json` com endpoint do `talune-app`, `pubkey`, `windows.installMode: passive`, `bundle.windows.nsis.installMode: currentUser` (padrões declarados) e `createUpdaterArtifacts`; sem permissão de updater na capability e sem toque na CSP (WebView só usa comandos). UI em Sobre (`sobre.atualizacao`, i18n pt-BR/en/es). Workflows assinam (`TAURI_SIGNING_PRIVATE_KEY*`), publicam `.sig` + fragmentos por plataforma (`latest-windows.json`, `latest-darwin.json`) e `updater-manifest.yml` funde em `latest.json` sem corrida. Spec `2026-11-14-atualizacao-automatica.md`, ADR `0003-atualizacao-automatica-assinada.md`, checklist em `docs/distribuicao.md`. Gate: `npm run check` (0 erros, 0 avisos), `npm run test` (141 arquivos, 1650 testes), `npm run lint:css` (72 .svelte) e `npm run build` verdes; `src-tauri` com `cargo fmt --all --check`, `clippy --all-targets -- -D warnings` e `cargo test` (170) verdes. Não rodou: app Tauri em execução, assinatura real e ciclo ponta a ponta (plano: publicar 1.1.1 de teste após a próxima release).

- Scrobble Last.fm nas Configurações (2026-11-14, feat/lastfm-scrobble, wire 1.25). Seção Integrações com interruptor `scrobble.enabled`, estado (conectado como, faixas na fila), Conectar (o engine abre o navegador do sistema; a `verification_uri` nunca cruza para o WebView), Já autorizei e Desconectar. Comandos novos `scrobble_status/login/complete/logout/enabled_get/enabled_set`; sem credencial no engine a seção some (`unsupported_method`). Composition root injeta `with_scrobble` no Windows e no macOS; workflows de release passam `TALUNE_LASTFM_API_KEY`/`TALUNE_LASTFM_API_SECRET` de `secrets.*` (o dono cria os segredos). i18n pt-BR/en/es. Gate: `npm run check`, `npm run test` (137 arquivos, 1624 testes), `npm run lint:css` e `npm run build` verdes; `engine` e `src-tauri` com `cargo fmt --check`, `clippy -D warnings` e `cargo test` verdes. Não rodou: app Tauri em execução com conta Last.fm real.

- Saída no padrão do sistema (2026-11-14, feat/audio-default-device). Com o modo exclusivo desligado, o áudio toca sempre no padrão do sistema e desconectar o fone não gera erro: o `write` do compartilhado reabre sozinho no novo padrão (`talune-audio`, com `write_recovery()` + `reopen_shared_default`, preservando os frames) e o composition root observa o `DefaultWatcher` com `decide()` e re-seleciona o padrão em `DefaultChanged`/`DeviceGone` (`engine/src/root.rs`, retomando a posição via `player.set_device(None)`). A UI ganha "Padrão do sistema" como primeira opção do seletor (padrão inicial, envia `device: null`; `deviceSelect` e o comando `device_select` aceitam nulo) e nunca adota o id do padrão antigo sem escolha explícita (`seguirPadrao`, textos `ajustes.saida.sistema` nos 3 dicionários). A ponte de eventos passa a encaminhar `device.lost` (sem erro, sem parar) e `device.recovered` (atualiza dispositivo e modo) no Windows e no shell, com `device` na subscrição do pipe. Gate: `npm run check` (0 erros, 0 avisos), `npm run test` (136 arquivos, 1617 testes), `npm run lint:css` (72 .svelte) e `npm run build` verdes; `engine` com `cargo fmt --all --check`, `clippy --all-targets -- -D warnings` e `cargo test` verdes; `src-tauri` com `cargo fmt --all --check`, `clippy --all-targets -- -D warnings` e `cargo test` (162) verdes. Não rodou: app Tauri em execução (validar: tocar no compartilhado, desconectar o fone e ver o áudio seguir no novo padrão sem erro; trocar o padrão no Windows com a UI em "Padrão do sistema").
- Shuffle de artista no detalhe (2026-11-14, wire 1.24). O botão Aleatório do cabeçalho do artista chama `tocador.tocarArtistaEmbaralhado` (`play { tracks: [], shuffle: true, scope: { kind: 'artists', container? } }`, comando novo `queue_play_scope`; `container` só com id numérico). `queue_shuffle` aceita `scope?`. O botão de Aleatório do player segue refletindo o `shuffled` do core. Gate: `npm run check`, `npm run test` (135 arquivos, 1580 testes), `npm run lint:css` e `npm run build` verdes; `src-tauri` com `cargo fmt --check` verde e `clippy`/`test` bloqueados pelo binário `taluned-win` ausente (pré-existente, sem relação com a mudança).
- Play em "Tocados recentes" e Adições recentes (2026-11-14, release/v1). Cada linha da seção da barra ganha botão de play com nome acessível (`Reproduzir {título}`, foco visível, some recolhida e aparece no toque), que toca pela fila existente: `catalogAlbum`/`catalogArtist`/`catalogPlaylist` + `tocarLista` com a origem da coleção, caindo no detalhe em falha. `ItemRecente` passa a carregar o `itemId` do core (antes só a chave composta e a rota). Cada cartão de `/library/recentes` ganha o play do `Cartao`: salvo toca o álbum completo pelo catálogo, parcial toca só as faixas curtidas da entrada. Sem `tocarEmbaralhado` e sem Reproduzir/Aleatório em massa: a trava de escopo do shuffle (G1–G3) segue valendo. Mix viaja como playlist no contrato, então nenhuma intenção nova foi necessária; `itemType` fora de álbum/artista/playlist segue descartado na barra (sem inferência na UI). Spec `2026-11-14-play-nos-tocados-recentes.md`. Gate: `npm run check` (0 erros, 0 avisos), `npm run test` (135 arquivos, 1594 testes), `npm run lint:css` e `npm run build` verdes. Não rodou: app Tauri em execução e Cargo (Rust não tocado).
- Sem sessão em toda rota (2026-11-14, release/v1). Causa raiz: só Home e Feed convertiam `unauthorized` em convite; Explore, listagem e hub da Coleção, Adições recentes, Histórico, Mixes e Busca (escopo library) mostravam falha técnica, esqueleto ou vazio — nos três cenários (boot sem token, logout, sessão expirada). Agora a consulta sem sessão marca `codigo === 'unauthorized'` (`RecentesAlbum`, `HistoricoCompleto`, `sessaoHub`/`exigeLoginLista` na Coleção, `exigeLogin` em Explore/Mixes/busca) e cada rota desenha o convite com `#/auth` em vez de erro; a sessão expirada chama `sessaoAuth.encerrar()`, então barra e contagens voltam ao estado deslogado e a hub esvazia os carrosséis obsoletos (`esvaziarHub` no logout do `App`). Textos novos (`mixes.convite.*`, `biblioteca.historico.convite.texto`) nos 3 dicionários, com paridade travada em teste. Login segue no device code de `/auth` com volta para `#/`. De quebra: `Mixes.test.ts` não fechava o `describe` na release e quebrava o parse — fechado. Spec `2026-11-14-sessao-expirada-e-convite-de-login.md`. Gate: `npm run check` (0 erros, 0 avisos), `npm run test` (135 arquivos, 1590 testes), `npm run lint:css` e `npm run build` verdes. Não rodou: app Tauri em execução e Cargo (Rust não tocado).
- Rótulo honesto na Coleção e tocar/embaralhar por cartão nos recentes (2026-11-14). Bug "faixa recém-adicionada com o id no lugar do título": a causa é do core — `talune-library/src/lib.rs` (`mark_saved`) grava `title = entity_id` no `library.save` e o título real só volta no sync seguinte; registrada como gap (spec `2026-11-11-recentes-tocavel.md` §11) e tratada no cliente com fallback honesto `rotuloDeTitulo` (`src/lib/rotulo.ts`): título vazio ou igual ao id vira "Título indisponível", sem inferir campo, aplicado na lista e na grade da Coleção (incluindo menu de contexto), na hub (`itemDaBiblioteca`) e nos recentes (`itemDoRecente`, cartão e `/library/recentes/:albumId`). Vermelho primeiro (`rotulo.test.ts`, `Library.test.ts`, `LibraryRecentes.test.ts`, `LibraryRecenteAlbum.test.ts`). No mesmo pacote, os cartões de `/library/recentes` ganham Tocar e Embaralhar (`reproduzirEntradaRecente` em `colecaoTocar.ts`): álbum salvo busca `catalogAlbum` e envia os ids da seção de faixas, álbum só com curtidas envia exatamente `entry.tracks`; base vazia não chama o tocador, cartão ocupado mostra "Preparando…" e ignora segunda chamada, falha de fila vai para o topo da grade sem esvaziar; origem da fila `{ kind: 'album', title, itemType: 'album', itemId }` com o mesmo rótulo honesto. A seção de discografia (`ArtistSection`) agora manda `origemDaSecao` ao tocar a lista, então a pill mostra "Tocando de". Sem `Math.random` nem `.sort(` no caminho da fila (travas em `colecaoTocar.test.ts`, `LibraryRecentes.test.ts`, `LibraryRecenteAlbum.test.ts` e `ArtistSection.test.ts`). Gaps de contrato registrados na spec de escopo §5 (atualizada): `play`/`queue.shuffle` com `scope` sem comando no shell, `seed` descartado pelo DTO do shell (FolhaEmbaralhar sem semente) e favoritas por artista exigindo consulta do core. Gate: `npm run check` (0 erros, 0 avisos), `npm run test` (133 arquivos, 1551 testes) e `npm run lint:css` (72 .svelte) verdes. Não rodou: app Tauri em execução e Cargo (Rust não tocado); sem commit.

- Configurações reorganizadas (2026-11-13, feat/settings-fix). Só UI, sem mudar comportamento nem ação. Cinco seções com índice lateral: Conta, Áudio (qualidade, saída, modo exclusivo), Aparência (transparência, accent, selo, modo do tocador, capas animadas), Idioma e Sobre. O modo exclusivo deixou de morar dentro da linha "Saída de áudio" e virou linha própria (`audio.exclusivo`, buscável); Capas deixou de ser seção de uma linha e entrou em Aparência, com `#/settings/capas` ainda resolvendo para Aparência. Linhas de uma seção ganham divisor; classes duplicadas de nota viraram `.nota`/`.bloco`. Chaves `ajustes.secao.capas` e `ajustes.capas.secao` removidas dos três dicionários; descrições de Áudio e Saída ajustadas. Teste novo trava ordem das seções, partição item↔seção e render de todo id. Gate: `npm run check`, `npm run test` (135 arquivos, 1580 testes), `npm run lint:css`, `npm run build`, `cargo fmt/clippy/test` verdes. Não rodou: app Tauri em execução.
- Sair derruba a sessão global; álbum sem artista não inventa artista fake.
- Coleção com abas (2026-11-13, feat/colecao). Páginas Artistas, Álbuns, Músicas e Playlists ganham `tablist` (Artistas, Álbuns, Músicas, Playlists) com contagem de `library_sync` e, na aba aberta, o `total` da consulta; navegação por hash, setas/Home/End e `tabpanel` ligado por `aria-labelledby`. Álbuns mostram "Artista · ano" (ano de `releaseDate`, formatação pura em `src/lib/abasColecao.ts`). Painel é container de consulta: grade de 2 colunas abaixo de 30rem. Artistas já eram avatar circular; Músicas já tinham Reproduzir/Aleatório, esqueleto, vazio, erro e convite de login. Sem virtualização (não há padrão no repo; a lista pagina de 50 em 50 com "Carregar mais"). Propostas ao core: ver CHANGELOG. Não rodou: app Tauri em execução.
- Release Windows por dispatch (2026-11-12). `release-windows.yml` espelha o macOS: runner `windows-2022`, checkout dos quatro repos, gate, build `msi,nsis`, artifact e `gh release upload` no `talune-app` com `--clobber`. Trava na `main`, sem tag trigger, sem MSIX. Falta o dono criar `TALUNE_RELEASE_TOKEN` (escrita no `talune-app`; `TALUNE_REPOS_TOKEN` só lê) e promover a `main` antes do primeiro dispatch.
- Repo de binários vira `talune-app` (2026-11-12). `Velora-Audio/homebrew-talune` renomeado para `Velora-Audio/talune-app`: mesmo repo, release `v1.0.0` e DMG seguiram; agora é a casa pública de todos os binários (MSI/NSIS/MSIX entram no release daqui quando forem gerados). Fora do padrão `homebrew-*`, o tap usa URL explícita (`brew tap velora-audio/talune-app https://github.com/Velora-Audio/talune-app`, com `brew trust` antes); `brew audit` limpo e `brew fetch` provado sem token neste Mac. `talune-client` não muda. Spec, `distribuicao-macos.md`, `distribuicao.md`, `github.md`, README, modelo do cask e README do tap alinhados.
- Release 1.0.0 macOS no tap público (2026-11-12). Tag `v1.0.0` na `main` (`f39fe81`) e release `v1.0.0` no `Velora-Audio/homebrew-talune` com o `Talune_1.0.0_aarch64.dmg` anexado (digest igual ao `sha256` do cask, `brew audit` limpo). Instalação sem token: `brew tap velora-audio/talune && brew install --cask talune`; Gatekeeper via `xattr -dr` no `postflight` (build ad-hoc, sem notarização). Spec `2026-11-12-release-1-0-0-tap-publico.md`; `docs/distribuicao-macos.md`, `packaging/homebrew/talune.rb` e README do tap alinhados ao executado. Docs na `develop`, fora da tag; sobem no próximo ciclo.
- Visitante com convite e pós-login sempre na Música (2026-11-12, release/v1). Só UI. (1) A Home de visitante com credencial de serviço mostrava trilhos sem caminho para entrar: o convite só nascia de seção com `requiresSession`, que o core nunca fabrica; agora `!logada` e `audience === 'guest'` mostram os trilhos e o convite "Entre para ouvir" (snippet `conviteDeLogin`, um convite só). Sem `TIDAL_CLIENT_SECRET` no engine segue só o convite por `unauthorized`; o conteúdo de visitante depende desse segredo (pendência de configuração, registrada na spec §4). (2) `destinoAposLogin()` devolve sempre `/` (antes só saía de `/auth`) e `irAposLogin(ir)` navega sem olhar a rota; `entradas` segue contando só `signedIn`, então abrir já logado não redireciona. As Configurações não têm login próprio (só o link `#/auth`), travado em `settings.test.ts`. Vermelho primeiro em `Home.convidado.test.ts`, `aposLogin.test.ts` e `App.test.ts`. Gate: `npm run check` (0 erros, 0 avisos), `npm run test` (134 arquivos, 1556 testes), `npm run lint:css` (72 .svelte) e `npm run build` verdes. Não rodou: app Tauri em execução, sessão TIDAL real e Cargo (Rust não tocado). Fora do escopo, anotado na spec §5: `sair()` das Configurações não atualiza `sessaoAuth`.
- Login sem erro e com redirecionamento (2026-11-12, release/v1). Três bugs do fluxo de login, só na UI. (1) e (2): sem sessão e sem credencial de serviço no core, `catalog.home` responde `unauthorized` e a Home desenhava `Falha`; agora `EstadoHome.exigeLogin` mostra o convite "Entre para ouvir" (`#/auth`) com as três abas, e `engine_unavailable`/`internal` seguem erro com tentar de novo; `auth_status` que falha já era engolido e não era a causa. (3): `sessaoAuth.concluirLogin` (usado nos três caminhos de `Auth.svelte`) soma `entradas` só com `signedIn` e o `App` chama `irAposLogin`: em `/auth` vai para `#/`, em rota de conteúdo fica; o status lido na abertura não redireciona. Spec `2026-11-12-login-convite-visitante-e-redirecionamento.md`. Vermelho primeiro em `Home.convidado.test.ts`, `sessaoAuth.test.ts`, `aposLogin.test.ts`, `auth.test.ts` e `App.test.ts`. Pendência: o shell não reemite `auth.changed`; o conteúdo de visitante depende de `client_secret` no engine. Gate: `npm run check` (0 erros, 0 avisos), `npm run test` (134 arquivos, 1565 testes), `npm run lint:css` (72 .svelte) e `npm run build` verdes. Não rodou: app Tauri em execução e Cargo (Rust não tocado).
- Distribuição desktop (2026-11-12). Matriz em `docs/distribuicao.md`: macOS `.app`/`.dmg`/Homebrew; Windows MSI/NSIS nativos (`npx tauri build --bundles msi,nsis`); MSIX fora do Tauri, via `scripts/build-msix.ps1` + Windows SDK + assinatura; Flatpak adiado porque o cliente Linux não tem engine (`engine_unavailable`). `scripts/build-windows.ps1` roda o gate e o build e usa `CARGO_TARGET_DIR=C:/tleng/tauri-build` quando o caminho tem espaço. `src-tauri/tauri.microsoftstore.conf.json` força o WebView2 offline para a Microsoft Store. MSIX não validado nesta máquina (sem Windows SDK).

- Capa do mix em "Tocados recentemente" (2026-11-11, release/v1). O bug (Daily Mix com a capa da faixa 1) era do core, que gravava a capa da faixa em `recent_origins.image_id` para origem `playlist`; o core agora grava a capa da coleção (spec `core/docs/specs/2026-11-11-capa-da-colecao-nos-recentes.md`). O cliente não muda: exibe o `imageId` de `library_recents` (id público ou ticket `t:`) e cai no glífo do tipo quando o core não manda (ticket expirado vira ausente no core). Trava nova em `src/lib/ipc/recentes.test.ts`: mix leva ticket, id público ou `null` intactos. Validar no app: tocar um mix e ver a capa do mix no topo dos recentes.
- Escopo da busca só na página (2026-11-11, release/v1). O escopo `catalog`/`library` sai do estado compartilhado entre barra e página (`estadoEscopoBusca`, `alternarEscopo`, `proximoEscopo` removidos) e mora na querystring (`/search?q=…&tipo=…&escopo=library`, `catalog` omitido); radiogroup `aria-label="Buscar em"` com rótulos "Catálogo" / "Minha biblioteca"; trocar escopo é push mantendo `q` e `tipo`, refaz a busca com termo, só troca o convite sem termo e zera resultados antes (esqueleto); a barra fica campo, atalho e lupa, com placeholder dinâmico ("Buscar" / "Buscar na minha biblioteca") e Enter que preserva o escopo e descarta o tipo. Vermelho primeiro em `barra.test.ts`, `escopoBusca.test.ts` e `Search.test.ts`. Spec `2026-11-11-escopo-da-busca-so-na-pagina.md`. Gate: `npm run check` (0 erros, 0 avisos), `npm run test` (132 arquivos, 1531 testes), `npm run lint:css` (72 .svelte) e `npm run build` verdes. Não rodou: app Tauri em execução e Cargo (Rust não tocado).
- Travas sem Reproduzir/Aleatório (2026-11-11, release/v1). Só testes, sem mudança de produção: hub da Coleção sem os botões (com Adições recentes na tela), fonte da Coleção sem `catalogAlbum`/`catalogPlaylist`/`catalogArtist`, `/library/recentes` sem `Reproduzir`/`Aleatório`/`tocarEmbaralhado` e detalhe com `aoEmbaralhar` nos dois cabeçalhos e fila por `tocarEmbaralhado` na origem da página. Vermelho provado com regressão temporária revertida em seguida. Grupos G1 a G3 registrados em `2026-11-11-escopo-do-shuffle.md` §9, nota no §5 de `2026-11-11-ordens-da-colecao.md`. Gate rodado junto com o item acima: check, test, lint:css e build verdes.
- Ordens da Coleção por grupo, menu de reticências, Reproduzir/Aleatório e placeholder da pill (2026-11-11, release/v1). Cabeçalho da listagem com `h1` visível, total e ações, sem a linha de estatísticas do sync; `h2` do grupo segue visível na hub em todo estado. Menu de ordem por reticências com a atual marcada (`menuitemradio` via `selecionado` no `MenuContexto`); regra por grupo na spec `2026-11-11-ordens-da-colecao.md` (só sorts de `library_sorts`, ordem fora do tipo cai em `added` como o core). Músicas com Reproduzir/Aleatório por `reproduzirFaixas` (`tocarLista` do índice 0 / `tocarEmbaralhado`, origem Músicas, sem sortear na UI). Pill com placeholder até o metadado chegar (título apagado, barra no lugar do artista, `min-block-size: 1lh`, animação só sem `prefers-reduced-motion`). `colecaoTocar.ts` novo com teste trava (pendente = placeholder, nunca vazio). Gate: ver abaixo. Não rodou: app Tauri em execução e Cargo (Rust não tocado).
- Pill sem álbum redundante: só artista na linha secundária, disco na origem.
- Salvar playlist no detalhe (2026-11-11, release/v1). Faltava a UI: protocolo, core e shell resolvem uuid pela coleção v2. O cabeçalho chama library_save e library_remove via salvos, com convite de login no unauthorized. Spec em docs/specs/2026-11-11-salvar-playlist.md. Gate: check, test (131 arquivos, 1491 testes), lint:css e build verdes. Não rodou: app Tauri em execução e Cargo do src-tauri (Rust não tocado).

- Recentes 5+1, histórico completo, origem na pill e capas dos Recentes (2026-11-11, release/v1). Capas: além do traço já normalizado, a causa era do core — o `Player` só preenche título, artista, álbum e `image_id` do `track.started` com um `TrackMetadata` instalado e nenhum composition root instalava um, então `recent_origins.image_id` ficava nulo e `play_history` gravava sem título (o `library.history` descarta linha sem título, deixando o histórico da fila vazio no app real). `Dispatcher::observe_player_event` agora completa o metadado em segundo plano por `client.track` (timeout de 5 s, falha preserva o comportamento anterior) e refaz o agregado de Recentes; no cliente, sem `imageId` a linha cai em glifo ou, para artista, iniciais. Pill: `FaixaAtual` deixa de suprimir a linha de origem em modo LCD; barra e pill usam o mesmo componente e `linhaDaOrigem`. Sidebar: 5 itens + link "Ver histórico completo" para `/library/historico`, nova rota com `library_history` (já exposto 1:1, nenhum comando novo), grupos por dia, bloco de álbum para 2+ execuções vizinhas do mesmo `albumId`, "Carregar mais" por `next_cursor`, `Esqueleto`/`Falha`/`Vazio` e mock. Gap de contrato: "álbum inteiro ou ~50%" (falta total de faixas do álbum), origem da execução e `image_id` da origem; ver spec `2026-11-11-historico-completo-e-recentes-cinco-mais-um.md`. Gate: `npm run check` (0 erros, 0 avisos), `npm run test` (131 arquivos, 1486 testes), `npm run lint:css` e `npm run build` verdes; no core `cargo fmt --all --check`, `clippy -p talune-engine-dispatch --all-targets -D warnings` e `cargo test --workspace` verdes. Não rodou: app Tauri em execução (validar: tocar um álbum e ver a capa em Recentes e o histórico em `/library/historico`; a pill com a linha de origem não foi vista), Cargo do `src-tauri` e do `engine` (Rust do cliente não tocado) e compilação Windows.

- Selo em pílula e data de adição nas Adições recentes (2026-11-11, release/v1). O selo de cada álbum da grade de `/library/recentes` virou pílula sob a capa, com duas variantes: `data-selo="salvo"` neutra (superfície e borda) e `data-selo="curtidas"` em accent, no molde do `.selo-novo` do Feed mas estática. A segunda linha mostra "Adicionado em 9 de nov. de 2025" em `<time datetime>`, com `Intl` em pt-BR (dia, mês curto e ano) no fuso local e o ISO de `addedAt` no atributo; sem data relativa. Os textos do selo seguem os do core ("Álbum salvo", "1 faixa curtida", "N faixas curtidas"). A rota parcial `/library/recentes/:albumId` ganhou a linha "N de M faixas curtidas" acima da lista, com `itemCount` do catálogo e fallback "N faixas curtidas" sem ele. A grade continua única e na ordem do core: a UI não ordena, agrupa nem filtra. O vazio honesto agora aponta Artistas seguidos para Coleção › Artistas. Spec de coleção-hub, seção 7.12. Gate: `npm run check` (0 erros, 0 avisos), `npm run test` (128 arquivos, 1439 testes) e `npm run lint:css` verdes. Não rodou: app Tauri em execução (validar: abrir Adições recentes e ver pílula, data e o resumo da rota parcial) e Cargo (Rust não tocado).

- Barra de rolagem da sidebar não tampa o conteúdo (2026-11-11). Causa: a `.navegacao` é o único elemento com overflow da sidebar (cabeçalho e ajustes ficam fixos) e carregava `scrollbar-gutter: stable` incondicional, que o WebKit do WKWebView ignora — no macOS com overlay scrollbars a barra flutuava por cima de contagem, título e capa. Agora o `stable` liga só com overflow (`data-rolagem`, medido por `scrollHeight > clientHeight` com `ResizeObserver` e releitura a cada mudança de sessão, listas ou recolhimento), e onde não há `scrollbar-gutter` o `padding-inline-end` de `var(--tl-space-sm)` (a largura da barra WebKit global) compensa, também só com overflow. Sem rolagem não há gutter, sem barra própria no componente e sem transição em scroll; a fila não muda. Testes tripwire em `Sidebar.test.ts`. Spec de coleção-hub, seção 7.11. Gate: `npm run check` (0 erros), `npm run test` (128 arquivos, 1431 testes), `npm run lint:css` e `npm run build` verdes. Não rodou: app Tauri em execução no Mac (validar: abrir a sidebar com overflow e ver que nada é tapado pela barra) e Cargo (Rust não tocado).
- Coração segue a faixa salva (2026-11-11, wire 1.23). `QueueStatus.saved?` do `status`/`track.started` vira `Tocador.salvaFaixa` e base do `BotaoSalvarFaixa` na pill e na barra; sem o campo (engine antiga) o botão mantém o comportamento atual. `dispatcher.wire_event` enriquece nas pontes do engine (macOS validada; `root.rs` do Windows só por revisão, sem compilador Windows aqui). Toggle continua 1:1 com `library_save`/`library_remove`. Spec em `docs/specs/2026-11-11-coracao-segue-faixa-salva.md`. Gate: `npm run check` (0 erros), `npm run test` (128 arquivos, 1424 testes), `npm run lint:css`, `npm run build`, `cargo fmt --check`, `clippy -D warnings`, `cargo test` (160) e `cargo build --release` verdes no `src-tauri`. Não rodou: app Tauri em execução (validar: tocar faixa da biblioteca e ver o ♥ filled) e compilação Windows do `engine`.
- Ressalvas do review na release/v1 (2026-11-10). `lancamentoDoCore` vira
  `secaoLancamento` em `src/lib/discografia.ts` (só seleciona a seção
  `latest_release` do core, não infere campo), com usos em `Detail.svelte`,
  testes e spec acompanhando. A spec da coleção (§7.9) registra a exceção: a
  normalização traço→barra é do core (`cover_image_id`), e o `replace` em
  `src/lib/ipc/capas.ts` é só tolerância de fronteira. O teste do `Volume`
  trava `aria-valuenow` dentro do popup sem leitura numérica, e
  `Tocador.test.ts` ganhou teste de tempestade do throttle de 75 ms (rajada de
  40 eventos → um envio por janela, último valor vence). Gate: `npm run check`
  (0 erros, 0 avisos), `npm run test` (128 arquivos, 1422 testes),
  `npm run lint:css` e `npm run build` verdes. Não rodou: Cargo do `src-tauri`
  (Rust não tocado) e o app Tauri em execução.
- Build e distribuição macOS (2026-11-11). `tauri.windows.conf.json` isola `externalBin` e `beforeBundleCommand` do sidecar; a base e o bundle mac não exigem `taluned-win`, e `dev-talune.sh` deixa de compilá-lo. `scripts/build-mac.sh` roda `npm ci`, `check`, `test` e `npx tauri build` (nativo, alvo explícito ou universal), localiza `.app`/`.dmg`, calcula o SHA-256 e gera `dist/homebrew/talune.rb`; `packaging/homebrew/talune.rb` é o modelo de tap e `docs/distribuicao-macos.md` tem o passo a passo. `.github/workflows/release-macos.yml` builda em `macos-14` só por dispatch na `main`, sem build em tag; o DMG sai como artifact. Os checkouts irmãos default para `main` e usam `persist-credentials: false`. Não validado nesta máquina (Windows): build macOS, instalação do cask e assinatura/notarização ficam com o dono.

- Tocados recentemente atualiza com o play (2026-11-10). A sidebar já assinava `talune://library-recents-changed` no `App.svelte` (coberta só por teste de texto do fonte); a lógica foi para `src/lib/tocadosRecentemente.svelte.ts` (`iniciar`/`parar`, dependências injetadas) e ganhou teste de comportamento em `tocadosRecentemente.test.ts`: lê 7 dias e 12 entradas, refaz a leitura a cada evento, mostra o item recém tocado no topo, esvazia e desfaz a assinatura sem sessão, ignora evento depois de parar, não deixa resposta antiga sobrescrever a nova e mantém a lista se a leitura falha. O core passou a publicar o evento no `track.started` (toque sem contar play; spec `recents-by-origin` §14 do core), então a origem sobe em segundos. Nenhuma contagem é derivada na UI. Gate: `npm run check`, `npm run test` (128 arquivos, 1421 testes), `npm run lint:css` e `npm run build` verdes. Não rodou: Cargo do `src-tauri` (Rust não tocado) e o app Tauri em execução (validar: tocar uma faixa e ver a origem no topo da sidebar em segundos).
- Histórico da fila com capa e `image_id` da biblioteca no molde do contrato (2026-11-10). No cliente, as execuções de `library.history` passam `MOLDE_DE_CAPA_LOCAL` em `filaPainel.svelte.ts` — a página do histórico não carrega molde e a seção inteira ficava sem imagem. No core, `Library::query`, `Library::search` e `library.recentAlbums` normalizam o id cru do `cover_path` na leitura (traço vira barra, validado por `image_limits::is_template_id`), então a busca com escopo `library` devolve capa válida para `image.get` sem depender da UI; o banco segue guardando o cru. A normalização traço→barra continua em `urlDaCapa` como tolerância de fronteira, sem regra nova (a dona mora no core). Testes: `filaPainel.test.ts`, `capas.test.ts` e, no core, banco temporário sem rede (`query_normalizes_raw_cover_id_to_the_contract_shape`, `search_returns_the_cover_in_the_contract_shape`). Gap: sync descarta capa em forma de URL; validar com o dono em runtime.

- Capas da sidebar e ordem dos recentes (2026-11-10). Causa contra o app real: `library_query` (playlists, hub da Coleção) e `library_recents` devolvem `imageId` com traço (`aa-bb-cc`, forma crua de `cover`/`squareImage`/`picture` gravada no SQLite sem normalização), e o esquema `talune-cover` só aceita ticket `t:` ou id com barras — todo pedido com traço caía em 400, então a sidebar ficava sem imagem nenhuma mesmo com `imageId` presente. `urlDaCapa`/`urlDoVideoDaCapa` normalizam traço para barra (espelha o `image_id_with_ratio` do contrato); o molde segue `MOLDE_DE_CAPA_LOCAL`. Segundo elo: com a imagem quebrada a linha ficava vazia — o glifo do tipo agora fica sob a capa e aparece na falha (sem imagem real: placeholder/iniciais, nunca quebrado). "Tocados recentemente" desce para abaixo do grupo Coleção e acima das Playlists. Testes em `capas.test.ts` e `Sidebar.test.ts`. Spec de coleção-hub, seção 7.9.
- Fila de volta a aside ancorado, sem solavanco, e popup de volume acima dela (2026-11-10). Fila: terceira coluna do grid da casca só enquanto aberta, rota ao lado, acima do player; `div.coluna` com `overflow: clip` recorta a entrada (`transform`/`opacity`, sem animação com `reduce`) e não vira contêiner de rolagem. Causa do rail empurrado, lida no código: `scrollIntoView` da rolagem inicial rolava a `.casca` na horizontal com o painel em `translateX(100%)`; agora `rolarAreaParaOTopo` escreve só o `scrollTop` da área da fila. Decisão sobre reserva: só aberta (sempre reservada tira `21.875rem` da rota; coluna no `animationend` só muda o reflow de lugar). Abaixo de `64rem` o aside vira sobreposição fixa. No macOS a coluna começa abaixo da faixa de arrasto. Popup: o reprodutor sobe para `--tl-z-overlay` e a fila sobreposta desce para `--tl-z-sticky` (popup do player > fila > conteúdo), escala na spec e em `camadas.test.ts`. Testes em `PainelFila.test.ts`, `App.test.ts`, `posicionarFila.test.ts` e `camadas.test.ts`. Gate: `npm run check`, `npm run test` (126 arquivos, 1383 testes), `npm run lint:css` e `npm run build` verdes. Não rodou: app Tauri em execução (frame, rail e popup não foram observados; roteiro na seção 11 da spec) e Cargo (sem Rust tocado).
- Coleção: capas, tabela de Músicas, ♥ real e barra (2026-11-10). Causa das capas ausentes: `Cartao`/`Trilho`/`LinhaFaixa` só desenham imagem com o molde `images`, que a Coleção não passava (`urlDaCapa(null, …)` → `null`); agora passa `MOLDE_DE_CAPA_LOCAL` (capa estática), e artista sem foto cai nas iniciais. Músicas vira tabela de colunas com ♥ de `saved` e reticências; Álbum e Data de adição ficam fora porque `library.query` não devolve título do álbum nem `added_at` por faixa (gap registrado na spec, seção 7.2). ♥ chama `library_save`/`library_remove` (novos, 1:1 com o wire, `allow-*` na capability) e o pill/barra ganham `BotaoSalvarFaixa`. Ordens por tipo conforme o `library.query`; "Ver todas as coleções" sai de Adições recentes; "Atualizar" explícito como secundário; "Tocados recentemente" na barra (até 6, só com sessão). Local-first: listas já vinham do SQLite e capas do cache de disco, mas a UI esperava o sync antes de consultar; agora consulta primeiro e recarrega depois. Gate: `npm run check`, `npm run test` (124 arquivos, 1367 testes), `npm run lint:css`, `npm run build`, `cargo fmt --check`, `clippy -D warnings`, `cargo test` (158) e `cargo build --release` verdes. Não rodou: app Tauri em execução, sync real contra o TIDAL, `engine/src/root.rs` (Windows).
- Id do usuário no `library.sync` (2026-11-10). Causa do `404` em `users//favorites/tracks` e das contagens zeradas: `engine/src/root.rs` e `engine/src/mac.rs` chamavam `with_api(client, "")`. Os dois roots usam `with_session_api(client)` e o core lê o `uid` do token vivo; sem sessão, `library.sync` responde `unauthorized` antes da rede e a Coleção mostra o convite de login (`colecaoSync` já tratava o código). Sem mudança de UI nem de contrato. Gate Cargo (`fmt`, `clippy`, `test`, `build --release`) verde no `src-tauri`; `root.rs` (Windows) não compila neste Mac. Sync real contra o TIDAL fica com o dono. Spec no core: `2026-11-10-usuario-da-sessao-na-biblioteca.md`.
- Fila sem solavanco, Explorar sem pílulas e Home logada sem genérico (2026-11-11). Fila: a casca volta a duas colunas e o painel vira sobreposição fixa nos dois modos, deslizando por cima com `transform`/`opacity` — abrir não refaz o layout da rota nem do rail; causa do solavanco era a coluna assumindo a largura final no primeiro frame. Explorar: sai a fileira de pílulas-âncora ("nesta página"); ficam trilhos com `h2`, subtítulo, setas e "ver tudo" quando o contrato permitir. Home: a `for_you` logada usa só fontes pessoais no core (`resolve_for_you_sections` com fetchers injetáveis nos testes), sem filtro por título na UI; as genéricas vinham de `pages/home` concatenada no `for_you`, não do editorial. Testes em `PainelFila.test.ts`, `App.test.ts`, `explore.test.ts` e, no core, `catalog.rs`. Specs do painel, do Explorar e da Home, rota, CHANGELOG e status atualizados. Sem conferência visual no app em execução.
- Herói sem capa do mix e popup de volume (2026-11-10). Herói: o mix chega como `playlist` com ticket `t:` e a cadeia `library_recents` → `itemDoUltimoOuvido` → `urlDaCapa` já o aceitava; o herói do histórico dependia do molde `images` da página do catálogo e ficava sem capa quando ele era nulo, então a Home passa `imagens ?? MOLDE_DE_CAPA_LOCAL`. Volume: o popup fecha ao sair com o ponteiro (mouse e caneta, sem botão apertado; faixa invisível na folga do ícone), perde a porcentagem e anima só `opacity` e `transform` por CSS, sem movimento com `prefers-reduced-motion: reduce`; `animarPainel` segue exportada porque `FolhaQualidade` a usa. Testes em `Home.test.ts`, `HeroContinuar.test.ts`, `recentes.test.ts`, `capas.test.ts` e `Volume.test.ts`. Sem conferência visual no app em execução: o `image_id` real do mix e o `pointerleave` no WebView não foram observados.
- Coleção com auto-sync e fim do loading eterno (2026-11-10). Causas contra o app real: (a) Feed tem rota, barra, menu, comando, fake e mock — nada ausente no registro; sem sessão ou com engine anterior à wire 1.22, mostrava convite ou falha crua, e `unsupported_method` agora orienta a atualizar o app. (b) A hub religava a carga em loop a cada falha (`$effect` relia o estado dos recentes): prepara uma vez por visita, retry só por grupo. (c) Sem auto-sync, o banco vazio devolvia zero itens: `src/lib/colecaoSync.svelte.ts` guarda o estado da sessão com single-flight e dispara `library_sync` ao abrir a Coleção, com progresso e Cancelar; vazio honesto só após sync ok, falha sem sessão vira convite de login. Botão Sincronizar vira Atualizar (secundário). Testes: `colecaoSync.test.ts` (13), `Library.test.ts`, `LibraryRecentes.test.ts`, `falha.test.ts` e `navegacao.test.ts` novos/atualizados. Gate: `npm run check`, `npm run test` (120 arquivos, 1293 testes), `npm run lint:css` e `npm run build` verdes. Cargo e app Tauri em execução não rodaram (ficam com o dono).
- Volume em tempo real com popup só de trilho (2026-11-10). Descoberta: o valor já chegava ao core durante o gesto — `Trilho` chama `aoArrastar` no `pointerdown`/`pointermove`, `Tocador.definirVolume` atualiza o visual na hora e envia `player_volume` com throttle de 75 ms por tempo (`INTERVALO_ENVIO_VOLUME_MS`, último valor vence no flush), sem esperar soltar; throttle por tempo, não por pixel, para não inundar o IPC. Mudo segue via `mute_set`, e descer o trilho até zero muta pelo status do core, como antes. Mudança: sai o botão de silenciar de dentro do popup (só o trilho, com porcentagem, motivo e erro); clicar no ícone do player com o popup aberto alterna o mudo. Trilho segue com `role="slider"`, nome, `aria-valuetext`, teclado e foco visível. Testes em `Volume.test.ts`. Gate: `npm run check`, `npm run test` (119 arquivos, 1263 testes), `npm run lint:css` e `npm run build` verdes. Cargo e app Tauri em execução não rodaram.
- Regra de título das páginas do shell (2026-11-10). Explorar volta a ter `h2`
  e subtítulo do core em cada seção (a retirada total foi bug), mantendo `h1`
  só para leitor de tela, fileira única de pílulas e setas por trilho; sem
  "Ver tudo" até haver página de seção no contrato. Feed, Adições recentes,
  listagem da Coleção, Busca, Auth e Ajustes passam a `h1` só para leitor de
  tela com `data-focus-key`, sem sobretítulo, chamada, descrição nem "Resultados
  para"; Home, Mixes, hub da Coleção, Ver tudo e Detalhe já estavam certos.
  Testes em `explore.test.ts`, `Feed.test.ts`, `LibraryRecentes.test.ts`,
  `Library.test.ts`, `Search.test.ts`, `auth.test.ts` e `settings.test.ts`. Sem
  conferência visual no app em execução. Specs
  [explorar](specs/2026-11-10-explorar-hub-de-descoberta.md) (seção 10) e
  [feed](specs/2026-11-10-feed-novidades.md).
- Animação de entrada do painel da fila corrigida (2026-11-10). A causa era
  `inline-size` animado na coluna `auto` do grid do shell (layout da rota e das
  linhas a cada frame). Agora só `transform: translateX(100%)` e `opacity`, uma
  animação para os dois modos, nenhuma com `prefers-reduced-motion: reduce`, e
  `contain: layout style` no `aside` e na linha. Testes em
  `PainelFila.test.ts` travam as propriedades animadas e a ausência de blur.
  Sem medida de frame: validar no Mac real (Web Inspector › Layout & Rendering,
  Layers) conforme a seção 9 de
  [specs/2026-11-09-painel-fila.md](specs/2026-11-09-painel-fila.md).
- Interruptores "Accent do sistema" e "Selo de qualidade" em Ajustes ›
  Aparência (2026-11-10). Preferências locais em `localStorage`
  (`PreferenciaLocal`), ligadas por padrão, sem comando Tauri e sem Rust.
  Accent desligado remove `--tl-accent-sistema` e volta ao teal; selo desligado
  faz `SeloQualidade` não renderizar. Spec em
  [specs/2026-11-09-accent-do-sistema.md](specs/2026-11-09-accent-do-sistema.md).
  - Player e selo no accent do sistema (2026-11-10): `Trilho`, tier `lossless`
    de `PlayerBar`, `PlayerPill` e `SeloQualidade`, e a opção marcada da
    `FolhaQualidade` usam `--tl-accent-efetivo`; `lossy`, `hi_res` e
    `hi_res_192` mantêm a cor do tier. O contraste segue no filtro 3:1 do
    shell. Sem validação visual em Mac real.
- Capa do herói, glifos preenchidos do tocador e "Ver tudo" da Home
  (2026-11-10). Spec em
  [specs/2026-11-10-heroi-capa-tocador-preenchido-e-ver-tudo.md](specs/2026-11-10-heroi-capa-tocador-preenchido-e-ver-tudo.md).
  - `HeroContinuar` recebe `tipo` e sempre desenha o bloco da capa; sem
    imagem, sem molde `images` ou com a imagem falhando, o glifo do tipo
    (álbum, artista, playlist, faixa, vídeo) ocupa o lugar. A Home passa o tipo
    do último ouvido e do destaque.
  - `BotaoIcone` e `Volume` desenham glifo preenchido (`bxf`) em todos os
    botões de transporte e ação; nenhum glifo ficou em outline (todos têm
    variante na fonte preenchida, conferido por teste).
  - "Ver tudo" da Home deixou de apontar para `#/search`: `/view-all` continua
    a seção com `catalog_more` a partir dos itens já carregados, e a seção
    `mix_list` vai direto a `/library/mixes`. A listagem não tem botão de
    tocar.
  - `/library/mixes` e `/view-all` sem título nem descrição visíveis; `h1`
    invisível com `data-focus-key`.
  - Gate: `npm run check`, `npm run test` (118 arquivos, 1211 testes),
    `npm run lint:css` e `npm run build` verdes. Cargo e runtime no Tauri não
    rodaram.
- Explorar sem cabeçalho e trilhos de um cartão (2026-11-10, revisão da entrega
  do mesmo dia). Spec em
  [specs/2026-11-10-explorar-hub-de-descoberta.md](specs/2026-11-10-explorar-hub-de-descoberta.md).
  - `/explore`: saem o sobretítulo, o `h1` visível, o texto introdutório e os
    `h2`/subtítulos de cada seção; ficam uma única fileira de pílulas como
    navegação/âncora e os cartões logo abaixo. O `h1` continua no DOM só para
    leitor de tela, com `data-focus-key="route-explore"`.
  - "Ver tudo" virou link no `VerTudo` compartilhado: sem padding nem borda,
    sublinhado só no hover, menor que as setas e com nome acessível por seção.
    Home aponta para `#/search` quando o core manda `next_cursor`; no Detalhe,
    a discografia e "Ver todos" das mais tocadas apontam para a rota da seção.
  - Setas dos trilhos andam exatamente um cartão por clique: passo medido no
    DOM (largura do cartão mais `columnGap`), recalculado em resize, travado
    nas bordas nos dois sentidos e `auto` em vez de `smooth` com
    `prefers-reduced-motion: reduce`.
  - Conferido por `svelte-check`, `vitest` (1162 testes), `lint:css` e
    `vite build`; app Tauri em execução e página real do TIDAL não foram
    validados nesta revisão.

- Feed de novidades (2026-11-10). Spec em
  [specs/2026-11-10-feed-novidades.md](specs/2026-11-10-feed-novidades.md).
  - Shell: comando `collection_feed` (`limit`), 1:1 com `collection.feed`
    (wire 1.22, crate 0.20.0), DTO `CollectionFeedPage` com `entries`,
    `unseenTotal` e `images`, fake na forma da fixture e capability
    `allow-collection-feed`.
  - `/feed`: só novidades de quem o usuário segue, agrupadas em Este mês, Mês
    passado e Anteriores, com selo "Novo" e contagem de não vistos; sem
    sessão ou `unauthorized` vira convite de login. Cada mês é um `Trilho` de
    `Cartao`, capas pelo molde do contrato, abrir/tocar usam o detalhe e a fila
    existentes; `Esqueleto`/`Falha`/`Vazio` cobrem os estados.
  - Mock do navegador com datas relativas ao mês atual. Conferido por
    `svelte-check`, `vitest`, `lint:css`, `vite build`, `fmt`, `clippy` e
    `cargo test`; app Tauri em execução e página real do TIDAL não foram
    validados nesta etapa.
- Explorar como hub de descoberta (2026-11-10). Spec em
  [specs/2026-11-10-explorar-hub-de-descoberta.md](specs/2026-11-10-explorar-hub-de-descoberta.md).
  - Shell: comando `catalog_explore` (`limit`, `country`, `locale`), 1:1 com
    `catalog.explore`, DTO `CatalogHomePage`, fake com `new_releases`,
    `top_hits` e `videos`, capability `allow-catalog-explore` e erro de
    contrato com o nome do método. Sem bump de wire: a `1.19` já tinha o
    método.
  - `/explore`: cabeçalho editorial com a fronteira do Feed, pílulas com o
    título de cada seção do core para rolar na página, um trilho por seção na
    ordem do core e cartões de álbum, artista, playlist e faixa. Vídeo aparece
    em moldura 16:9 com selo "Vídeo", sem capa inventada e sem ação, porque
    `catalog.video` não está no shell e playback de vídeo segue fora do
    contrato do cliente. Seção travada para visitante vira convite; com sessão,
    entra na lista de trilhos.
  - Pendência de contrato: gêneros, humores e décadas exigem tipo de item de
    link de página e método de leitura de página com allowlist; HiRes/Masters
    exige seção publicada pelo core; "Ver tudo" exige página de seção. Sem
    link morto até lá.
  - Mock do navegador com as três seções. Conferido por `svelte-check`,
    `vitest`, `lint:css`, `vite build`, `fmt`, `clippy` e `cargo test`; app
    Tauri em execução e página real do TIDAL não foram validados nesta etapa.

- Accent do sistema (2026-11-10, revisão da entrega de 2026-11-09). Spec em
  [specs/2026-11-09-accent-do-sistema.md](specs/2026-11-09-accent-do-sistema.md).
  - Shell: `accent.rs` lê `NSColor.controlAccentColor` (sRGB), decide o modo
    por `AppleAccentColor` nos `NSUserDefaults` e aplica o limiar de contraste
    WCAG de 3:1 contra `#303036`. Sem a chave (Multicolor/automático) nada é
    publicado e o app fica no teal; com cor específica a cor é herdada. O
    comando `accent_sistema` (`Option<"#RRGGBB">`) e o evento
    `talune://accent` seguem iguais, com reemissão no foco da janela principal
    e leitura só na main thread; capability `allow-accent-sistema`.
  - Windows: leitura real por `UISettings.GetColorValue(UIColorType::Accent)`
    (`windows` 0.62, feature `UI_ViewManagement`), com o mesmo limiar e
    fallback; `None` só quando a chamada WinRT falha.
  - UI: `--tl-accent-sistema` na raiz do documento e `--tl-accent-efetivo`
    derivado em `theme.css`, com fallback para `--tl-color-accent`; uma
    reemissão `null` remove a variável. Trilho de navegação, `BotaoSegmentado`
    e `Filtros` optam pela variável; `Icone` segue em `currentColor`.
  - Causa do bug relatado: no Multicolor `controlAccentColor` devolve o
    fallback `#007AFF` da cor de catálogo `System controlAccentColor`, que não
    é o teal nem o azul atual do sistema (`#0091FF` no macOS 27).
  - Validado nesta máquina (macOS 27.0.1, Multicolor): `AppleAccentColor`
    ausente, `controlAccentColor` em `#007AFF`, `systemBlue` em `#0091FF` e
    `accent_atual()` em `None`. Gate: `fmt`, `clippy`, `cargo test`,
    `svelte-check`, `vitest`, `lint:css` e `vite build` verdes.
  - Não validado: accent específico em Mac real, troca ao vivo com o app em
    foco, build e leitura no Windows.
- Wire 1.21: página de mixes (2026-11-09).
  - Shell com `collection_mixes`, 1:1 com `collection.mixes` (`limit`, `cursor`), DTO `CatalogDetailPage` na ordem do core, fake na forma da fixture (seção `mix_list`, item `playlist` com capa em ticket `t:`, cursor `cur-mixes-2`) e capability `allow-collection-mixes`. Pins em `talune-protocol` 0.19.0; o `hello` confere só o `major`, sem ajuste para a minor 21.
  - `/library/mixes` com grade de cartões playlist por seção, "Carregar mais" por cursor opaco com mescla sem duplicar, `Esqueleto`/`Falha`/`Vazio`, capa por `urlDaCapa` e detalhe/toque existentes (`#/detail/<id>?tipo=playlist`, `catalogPlaylist` + fila). A hub linka a página nova; `mixes` sai do WIP de `Library.svelte`; a barra segue com as quatro áreas. Mock do navegador no formato do contrato.
  - Spec [mixes](specs/2026-11-09-mixes-pagina.md). Título "Mixes" até decisão do dono; sem seção de rádio.
- Wire 1.20: histórico e adições por álbum (2026-11-09).
  - Shell com `library_history` e `library_recent_albums`, DTOs validados pelo
    contrato, fake vazio, capabilities e `talune://library-history-changed` no
    pipe e na ponte do macOS. Locks em `talune-protocol` 0.18.0; o `hello` usa a
    minor 20 de `ProtocolVersion::CURRENT`.
  - Fila com execuções do core, da mais antiga para a mais recente, `playId`,
    cursor ao rolar ao topo e recarga pelo evento. Atual e próximas seguem em
    `queue.get`. Sem ação de artista no histórico porque a wire não devolve id.
  - `/library/recentes` com uma grade de álbuns na ordem do core, selo de salvo
    ou contagem de curtidas e paginação por offset. `/library/recentes/:albumId`
    mostra o cabeçalho do catálogo e só as faixas curtidas da entrada, com
    corações e origem tipada; acesso direto recupera a entrada pelo id.
  - Specs [fila](specs/2026-11-09-painel-fila.md) e
    [adições](specs/2026-11-09-colecao-hub-e-playlists-na-barra.md). Grade,
    detalhe parcial e fila conferidos no Chrome headless com mock, sem exceções;
    engine real e app Tauri não foram validados nesta etapa.
- Painel da fila: histórico, reordenar e menu de ações (2026-11-09). Spec em
  [specs/2026-11-09-painel-fila.md](specs/2026-11-09-painel-fila.md).
  - Seções Histórico, Tocando agora e A seguir; ao abrir, a atual rola para o
    topo. Sem borda, sem duração e sem número de posição. Botão
    `bx-dots-horizontal-rounded` por linha abre o `MenuContexto` com tocar,
    mover, remover e ir ao álbum/artista.
  - Reordenar as próximas por arrasto (pointer events) ou Alt+↑/↓, com aviso
    `aria-live`; envia `queue.set` (ordem nova, mesmo índice, origem) e
    recarrega `queue.get`. A faixa atual não para de tocar, pois o core não
    reinicia a faixa que já toca. Confirmar "Limpar fila" fecha o painel.
  - Barra compacta do player em linha própria do grid; saem as compensações por
    margem e padding ([specs/2026-11-09-player-pill.md](specs/2026-11-09-player-pill.md),
    seção 11). Setas dos trilhos reaproveitam `SetaNavegacao`, igual à barra de
    navegação.
  - O histórico além da fila atual foi resolvido depois pela wire 1.20, descrita
    na entrada acima. Pendem `queue.move`/`queue.remove`, porque `queue.set`
    descarta a ordem original do unshuffle e não compara-e-troca.
  - Não validado com o app Tauri em execução; arrasto, Alt+Seta, menu, rolagem e
    layout foram vistos só no Chrome headless com `mockIPC`.
- Coleção em hub e playlists na barra (2026-11-09). Spec em
  [specs/2026-11-09-colecao-hub-e-playlists-na-barra.md](specs/2026-11-09-colecao-hub-e-playlists-na-barra.md).
  - `/library` vira hub de atalhos para todas as coleções, com contagem de
    `library.stats` quando existe; as áreas sem método continuam em "Em
    construção".
  - A seção "Coleção" da barra lista só Adições recentes, Artistas, Álbuns e
    Músicas; o título leva à hub. O botão "Ver mais opções", o grupo expansível
    e `colecaoExpandida` foram removidos.
  - Playlists ganham seção própria com capa quadrada (`urlDaCapa` + `imageId`),
    placeholder sem imagem e só a capa no modo recolhido, com nome acessível.
  - `/library/recentes` começou com uma seção por tipo; na wire 1.20 passou à
    grade única de álbuns descrita na entrada acima, sem consulta mista simulada.
  - O molde de capa da biblioteca usa o esquema local `talune-cover`, porque
    `library.query` não devolve `CatalogImageTemplate`; sem template no DTO, a
    barra usa as medidas fixas do esquema e cai no placeholder sem `imageId`.

- Modo navegador de desenvolvimento (2026-11-09). Spec em
  [specs/2026-11-09-modo-navegador-dev.md](specs/2026-11-09-modo-navegador-dev.md).
  - `npm run dev` + `http://localhost:1420` abre a UI no Chrome com `mockIPC`
    (`@tauri-apps/api/mocks`) respondendo aos comandos com dados de teste e
    `listen`/`emit` simulados.
  - Ativa só em DEV e sem `window.__TAURI_INTERNALS__`; import dinâmico e
    dados ficam fora do bundle de produção.
  - Dados em `src/lib/ipc/navegador/{dados,respostas,fila}.ts`, derivados das
    fixtures do protocolo e do fake do shell; sem token, JWT ou URL assinada.
  - Limites: capas seguem o esquema `talune-cover://` e caem no placeholder;
    eventos não são emitidos sozinhos; sem áudio real.
- Herói com o último ouvido e janela em Retina (2026-11-09).
  - `library_recents` no shell; o herói da Home lê o histórico do core e cai no
    item do TIDAL quando está vazio. Spec `2026-11-09-hero-ultimo-ouvido.md`.
  - Teto inicial da janela em pontos (1280×800), convertido pela escala.
  - Pendente: atualizar o herói pelo evento `library-recents-changed`.
- Revisão do player e layout (2026-11-09).
  - Player padrão (`compacta`) restaurado ao estado anterior à pill; a pill
    virou `PlayerPill`, mais baixa (cerca de 3,75rem), com transporte à
    esquerda, LCD central e volume, fila e selo à direita. O ramo `completa`
    da `PlayerBar` ficou sem uso e será removido numa limpeza.
  - Volume: clique no ícone abre o popup na hora; dentro do popup o mudo é
    só ícone. Duplo clique e atraso de 220 ms removidos.
  - Roda e trackpad: passo de volume e seek proporcional ao delta e só em
    gesto vertical; trilhos de cartões seguem nativos, com testes de guarda.
  - Fila vira `<aside>` na terceira coluna do shell, sem foco preso; abaixo de
    `64rem` vira sobreposição. Estado aberto em `talune.fila-aberta`.
  - Artista: lançamento recente ao lado de Músicas populares, só quando o core
    emite `latest_release` (último ano); regra de 90 dias do cliente removida.
  - Pendente: no boot, pedir `status`/`queue.get` e exibir a faixa restaurada
    pausada pelo core. A lista de execuções usa `library.history` desde a wire
    1.20, na entrada mais recente acima.
  - Tokens pendentes: largura máxima da pill, limiares `44rem`/`64rem`, capa
    menor que `cover-row`, largura do slider horizontal de volume.

- Player pill central (2026-11-09). Spec em
  [specs/2026-11-09-player-pill.md](specs/2026-11-09-player-pill.md).
  - `PlayerBar` variante `completa` vira pill de três zonas: transporte à
    esquerda, LCD no centro (capa, título, artista, álbum e origem) e selo,
    fila, volume e ações à direita. O progresso fino fica na borda inferior e
    os tempos aparecem no hover ou foco do trilho.
  - Três larguras por container query nomeada `tocador-pill`, sem tocar a barra
    compacta: largo (`>= 56rem`, tudo visível), médio (`< 56rem`, saem ações de
    faixa, letra e dispositivo) e estreito (`< 45rem`, mini-pill com LCD, tocar,
    próxima e selo; fila e volume seguem no painel da fila, no atalho
    Ctrl+Shift+F e nas telas dedicadas).
  - Selo sempre presente com faixa nas três larguras, com nome acessível
    "Qualidade do áudio: <rótulo>" e `aria-expanded` do painel. Fila expõe
    `aria-expanded` além de `aria-pressed`.
  - Escolhas para as perguntas abertas da spec, pela opção mais conservadora:
    transporte à esquerda com ordem de DOM igual à ordem visual; tempos só no
    hover/foco; mute por toque mantém o botão textual "Silenciar" dentro do
    popup (o duplo clique no ícone continua alternando o mudo); sem tecla `M`
    global — o teclado usa o botão do popup; selo da mini-pill fica à direita
    do transporte, não sobre a capa; no médio cortam primeiro as ações de faixa,
    letra e dispositivo; favoritar e reticências continuam na pill apenas no
    largo.
  - O `region` "Reprodutor" continua no `section` do `App`; a pill não duplica
    o papel, só carrega estado (`data-variante`, `data-estado`, `data-tier`,
    `aria-busy`).
  - Regressões cobertas: testes de `src/components/player` e `src/lib/tocador`
    seguem verdes, incluindo selo sempre visível, duplo clique no volume,
    volume persistido e glifo `queue`.
  - Gate: `npm run check` 0 erros/0 avisos, `npm run test` 955 testes,
    `npm run build` ok, `npm run lint:css` limpo (61 `.svelte`).
  - Pedidos ao `talune-design`, sem token inventado: largura máxima da pill e
    respiro/altura/raio do progresso embutido; limiares de container da pill
    (hoje `56rem` e `45rem` marcados `token-pendente`); largura do slider
    horizontal de volume como `size`; alvo de toque da ação do transporte;
    fundo/elevação da pill para contraste de selo e tempos; posição canônica do
    selo na mini-pill; confirmação do glifo `queue` do Boxicons.
- Barra do player, ícone da fila (2026-11-09, fix): o botão Fila usa o glifo
  `bx-queue` do Boxicons.
- Barra do player, volume (2026-11-09, fix): duplo clique no ícone alterna o
  mudo, com janela de espera para o clique simples não duplicar; o painel
  vertical perde o ícone de volume e mantém o botão textual de silenciar.
- Barra do player, selo de qualidade (2026-11-09, fix): o selo não some mais
  em barra estreita; evento parcial sem qualidade preserva o último selo da
  mesma faixa e a faixa nova usa apenas o selo que o core mandar.
- Barra do player, volume entre sessões (2026-11-09, fix): o último volume e o
  mudo ficam em `talune.volume` (mesmo padrão de Aparência) e são reaplicados
  uma vez quando o engine responde, sem tocar no volume travado.
- Barra do player, hidratação de faixa (2026-11-09, fix): o evento parcial de
  `talune://queue-status` com faixa nova atualiza faixa, capa, título, artista,
  duração, posição e selo; campo ausente preserva o valor conhecido, inclusive
  a trava de volume, e a capa remonta por URL para não herdar a imagem anterior.
- Ponte de eventos no macOS (2026-11-09). Spec em
  [specs/2026-11-09-ponte-eventos-macos.md](specs/2026-11-09-ponte-eventos-macos.md).
  - O `setup` do shell sobe uma tarefa que assina `Player::subscribe` e
    `Dispatcher::subscribe_events` e emite os mesmos eventos Tauri do caminho
    Windows (`talune://queue-status`, `talune://queue-changed`), reutilizando
    `merge_event`/`apply_event`/`forward_event`/`LAST_STATUS`; `Lagged` refaz o
    `status`, `Closed` encerra o laço.
  - `observe_player_event` passou a ter chamador em produção: no mac dentro da
    tarefa da ponte e no root do Windows (`engine/src/root.rs`), sempre em
    `spawn_blocking` por causa do SQLite síncrono. `library.recentsChanged`
    vira `talune://library-recents-changed` com payload `{}`.
  - `shutdown_engine` no mac chama `player.stop()` no `RunEvent::Exit`, então
    `Cmd+Q` solta o device em vez de deixar o hog.
  - O trace do shell no mac passa a cair em
    `~/Library/Application Support/Talune/trace`, como o banco do engine, em
    vez de `$TMPDIR`.
  - Pendências: throttle de `position`, UI que assine o evento de Recentes e a
    família `library` no sidecar do Windows (Fatia 0 do wire 1.19).

- Capa do artista não carrega (2026-11-09, corrigido no core em `5cd1002`): a causa está no core,
  não no cliente. A wire 1.19 fez `ImageGetParams::size()` devolver sempre
  `image_limits::MAX_SIZE` (`protocol/src/lib.rs:1405-1408`), e
  `ImageService::get` usa esse valor (`core/crates/talune-api/src/images.rs:466`),
  montando `{id}/1280x1280.jpg` (`:476-482`) e ignorando o `size` pedido. A
  escada do artista termina em 750 (`core/crates/talune-api/src/catalog.rs:24`,
  `[160, 320, 480, 750]`), então a origem responde 403 e o core converte para
  `not_found`. Medido em 2026-11-09 com ids de artista reais: 480 e 750
  respondem 200; 1080 e 1280 respondem 403. Um id de álbum responde 200 em
  1280, por isso o fallback `selectedAlbumCoverFallback` às vezes carrega e a
  foto própria do artista nunca carrega.
  - O cliente está correto: `CabecalhoArtista.svelte:52` pede 1280,
    `src/lib/ipc/capas.ts:32-38` escolhe o menor degrau que cobre o pedido na
    escada da página (750) e o shell repassa `size` a `image.get`
    (`src-tauri/src/capas.rs:264-270`). O core descarta o valor.
  - Consequência visível: `capaFalha` esconde a imagem e `recargaDeCapas` pede
    uma recarga da página; como a falha é determinística, a foto segue oculta.
  - Corrigir no core: honrar `size` para id de molde ou cair para o maior degrau
    da escada da imagem quando a origem recusar. Playlist tem o mesmo risco
    (escada até 1080). Nenhum código deste repo muda; teste novo em
    `CabecalhoArtista.test.ts` fixa que o cliente pede 750 e não inventa URL sem
    `image_id` (R8).
- Revisão da wire 1.19 (2026-11-09, fix): código morto de qualidade de capa
  saiu do shell, da permissão e do IPC (`cover_quality_get`/`cover_quality_set`,
  `CoverQuality`, `CoverQualityId`); `SettingSelect` saiu por não ter
  consumidor. O `aria-controls` do grupo de extras da sidebar usa id único por
  instância, e o teste cobre "Ver menos" e a reabertura ao navegar. O
  `BotaoSegmentado` exige `rotulo` no tipo. O trilho usa
  `scrollTo({ left, behavior })` derivado de `prefers-reduced-motion`.
- Coleção compacta na sidebar (2026-11-09). Spec em
  [specs/2026-11-09-colecao-biblioteca.md](specs/2026-11-09-colecao-biblioteca.md).
  - A ordem passou a ser Mixes e rádios, Playlists, Álbuns, Faixas, Vídeos,
    Artistas, Compras, Salvar para depois e Baixados, cada área com ícone
    próprio do Boxicons.
  - Mixes e rádios, Playlists, Álbuns e Faixas ficam visíveis por padrão. As
    outras cinco abrem em "Ver mais opções"/"Ver menos" no próprio grupo, com
    `aria-expanded`, `aria-controls`, foco visível e preferência local em
    `localStorage` (`talune.colecao-expandida`).
  - Rota ativa numa área oculta abre o grupo sozinha, sem gravar a preferência;
    a navegação seguinte volta ao estado gravado. Recolhida, a barra mantém o
    comportamento dos itens e o botão vira só ícone com `aria-label`.
  - Contagens de `library.stats` continuam nos itens que já as tinham.

- Estados, herói e trilhos (2026-11-09). Spec em
  [specs/2026-11-09-estados-hero-trilhos.md](specs/2026-11-09-estados-hero-trilhos.md).
  - `Esqueleto` reúne os esqueletos de Home, Detalhe, Busca e Coleção, com
    shimmer só em `prefers-reduced-motion: no-preference`. `Falha` reúne erro
    com "Tentar de novo" e o estado offline, que só aparece com o código
    `engine_unavailable` devolvido pelo shell; `Vazio` segue como vazio.
  - O herói "Continuar" usa o primeiro item real da primeira seção do feed e
    envia play na ação principal; "Ver detalhe" abre a página do item. Sem item
    real, o herói não aparece.
  - O trilho da Home rola na horizontal pela rolagem nativa do overflow e não
    intercepta roda nem trackpad. Os botões anterior e próximo ficam acima do
    trilho, à direita do título, no controle segmentado compartilhado com as
    abas For you, Editorial e Uploads; ficam desabilitados nos extremos e
    paginam com `scrollTo({ left, behavior })`, com `smooth` só sem preferência
    por menos movimento.
- Configurações por hierarquia (2026-11-09). Spec em
  [specs/2026-11-09-configuracoes.md](specs/2026-11-09-configuracoes.md).
  - Componentes base em `src/components/configuracoes/`: `SettingsSection`,
    `SettingRow`, `SettingToggle`, `SettingSegmented`, `SettingSlider`,
    `DeviceList`, `DangerAction`, `SettingsSearch` e os estados vazio e
    esqueleto, com `role`/`aria`, teclado itinerante e foco visível.
  - A tela usa ids estáveis (`conta`, `audio.qualidade`, `audio.saida`,
    `capas`, `capas.qualidade`, `capas.animadas`, `aparencia`,
    `aparencia.transparencia`, `aparencia.tocador`, `sobre`, `sobre.versao`),
    busca por id, título, descrição, seção e palavras, e deep link
    `#/settings/<secao>`. `capas.armazenamento` não entra no DOM enquanto a wire
    1.19 não for aprovada.
  - Só entram controles do contrato: `auth.logout`, `quality.set`,
    `devices.list`, `device.select`, `exclusive.set`, `cover.animated` e
    `client_info`. Reprodução, janela, conteúdo, equalizador e armazenamento de
    capas ficam ocultos (R8).
  - Aparência entra como preferência local do cliente pelo ADR 0005:
    interruptor de transparência ligado a `efeitos` (aplica ou remove
    `data-material` pela plataforma) e segmentado do modo do tocador ligado a
    `modoTocador` (`Pill flutuante` / `Barra no rodapé`). A escolha fica em
    `localStorage`; sem material confirmado, a linha mostra nota e o interruptor
    segue ativo.
  - Áudio › Saída lista dispositivos com recarregar, seleciona por intenção,
    liga o modo exclusivo e mostra a trava de volume (`volume_lock_reason`) e o
    fallback (`output.fallback`). O shell passou a expor `mode`, `device_id` e
    `fallback` no DTO da fila e assina a família `output`.
- Capa em qualidade máxima (2026-11-09, fix): Configurações/Capas perde o
  seletor de `cover.quality`; fica só o interruptor `capas.animadas`
  (`cover.animated`). A UI e o store não chamam mais `cover_quality_get` nem
  `cover_quality_set`, e `OPCOES_QUALIDADE_CAPA` saiu. Os dois comandos, o DTO
  `CoverQuality` e as permissões saíram do shell e da capability; o core ainda
  aceita a chave, depreciada na wire 1.19.
- Regressão da reorganização de Configurações (2026-11-09, fix): a seção
  Aparência volta com os dois controles reais que a branch
  `feat/configuracoes-ia` classificou como sem contrato. Transparência
  (`efeitos.ligado`/`efeitos.definir`, chave `talune.efeitos-transparencia`)
  atualiza `data-material` por `plataforma.aplicarMaterial` e chega ao
  `data-efeito` do `PlayerBar`; modo do tocador (`modoTocador`,
  `VARIANTES_TOCADOR`, chave `talune.modo-tocador`) volta ao segmentado com
  `Pill flutuante` e `Barra no rodapé`. Ambos são preferência local de
  aparência, pelo ADR 0005, e entram na busca e no deep link
  `#/settings/aparencia`.
- Uploads do trilho (2026-11-08, fix): o item de faixa de "Spotlighted Uploads"
  mantém o `album_id` do contrato no DTO do shell, no tipo do IPC e no mapeamento
  do cartão. Abrir leva a `#/detail/<albumId>?tipo=album&faixa=<trackId>`; antes
  o id da faixa ia sem álbum para o detalhe, que caía no fallback
  álbum→artista→playlist e mostrava "Não foi possível carregar a página".
  Testes: `catalog_home_track_item_keeps_the_album_id` no shell e
  `itemDoTrilho` no `Home.test.ts`.
- Origem da fila na barra do player (2026-11-08, wire 1.18). Spec em
  [specs/2026-11-08-origem-da-fila-na-barra.md](specs/2026-11-08-origem-da-fila-na-barra.md).
  - Shell: `QueueStatus` e `QueueView` trocam `source_title` pelo `QueueSource`
    tipado (`kind`, `title`, `itemType`, `itemId`); `queue_play`,
    `queue_play_list`, `queue_play_shuffled` e `queue_set` aceitam `source` e
    repassam 1:1 para `play`/`queue.set`.
  - UI: `linhaDaOrigem` mapeia `kind` para `♪ Músicas`, `♪ Busca`, `◉ <título>`
    ou `♪ <título>`; sem `source`, kind desconhecido ou título vazio não há
    linha. A linha fica abaixo do artista, com glifo `aria-hidden`, texto
    acessível `Tocando de:` e link para a página quando há `item_type` e
    `item_id`.
  - Intenção: Home (trilho e cartão), Detalhe (cabeçalho, faixas e seções),
    Busca (lista e cartões) e Biblioteca (embaralhar) enviam a origem.
- Discografia do artista (2026-11-09, wire 1.18). Spec em
  [specs/2026-11-09-discografia-do-artista.md](specs/2026-11-09-discografia-do-artista.md).
  - Rota `/artist/:id/:secao` e página `ArtistSection.svelte`: "Ver tudo" de
    `top_tracks`, `albums`, `singles` e `compilations` navega para a página
    dedicada, com título, contador de `total`, grade ou lista, `catalog.more`
    por `next_cursor`, botão "Carregar mais" e `IntersectionObserver`.
  - Comando `catalog_more` no shell e na capability, 1:1 com `catalog.more`;
    `CatalogDetailSection` ganhou `total`.
  - "Lançamento recente" destacava o primeiro item de `albums` ou `singles`
    com `release_date` nos últimos 90 dias; substituído em 2026-11-09 pela
    seção `latest_release` do core (R1).
  - Seguir artista não existe no contrato: nenhum controle foi criado (R8).
  - Não verificado: paginação e carregamento incremental no app em execução com
    o core real.
- Escopo da busca (2026-11-09): controle segmentado "Tudo" / "Minha biblioteca"
  (`radiogroup`, roving tabindex e setas) envia `scope` 1:1 ao `search` do core;
  `catalog_search` repassa o campo e o fake devolve só faixas no escopo
  `library`. Convite, vazio e erro têm texto próprio por escopo.
- Filtros da busca (2026-11-09): abas (`tablist`, roving tabindex, setas e
  Home/End) com contagem por categoria, `aria-controls` para o painel e estado
  vazio por categoria. O filtro vive em `?tipo=` e o clique só troca a
  exibição; a busca já traz todas as categorias, sem nova ida ao core.
- Coleção real na biblioteca (2026-11-09). Spec em
  [specs/2026-11-09-colecao-biblioteca.md](specs/2026-11-09-colecao-biblioteca.md).
  - Shell: `library_query` (`kind`, `limit?`, `offset?`, `sort?`), `library_stats`
    e `library_sync` (`mode?`, padrão `full`), cada um 1:1 com o wire e com
    `allow-*` na capability. DTOs `LibraryPage`, `LibraryItem`, `LibraryStats` e
    `LibrarySync`, sem segredo nem URL. `queue_play_list` aceita o `QueueSource`
    tipado e repassa `source` ao `play`.
  - UI: `/library/:colecao` com Álbuns, Artistas (perfis seguidos), Faixas e
    Playlists; paginação incremental por `offset`/`total`, ordenação pelos quatro
    `sort` do contrato, estados de carregando/erro/vazio e "Sincronizar" com as
    contagens devolvidas. Tocar faixa envia `source { kind: "library", title:
    "Músicas" }`. Sidebar lista as nove áreas na ordem do dono e mostra as
    contagens de `library_stats`.
  - Em construção, sem dado simulado: Mixes e rádios, Vídeos, Compras, Salvar
    para depois e Baixados.
  - Fora da entrega: template de imagem em `library.query`, aba de favoritos,
    faixas internas de playlist e filtros de download/qualidade/rótulo.
- Painel da fila (2026-11-09). Spec em
  [specs/2026-11-09-painel-fila.md](specs/2026-11-09-painel-fila.md).
  - O botão Fila do player deixou de ser desabilitado e abre o painel lateral;
    Ctrl+Shift+F alterna, e Esc, clique fora ou o botão de fechar encerram. O
    foco volta ao gatilho, Tab fica preso no painel e a faixa atual é anunciada
    por `aria-live`.
  - A lista vem de `queue.get` e recarrega em `queue.changed` (evento novo
    `talune://queue-changed` no shell, com `length` e `index`). O metadado de cada
    id vem de `track`, com `durationMs` incluído no `TrackRef`.
  - Cabeçalho mostra contagem e `QueueSource`; `QueueView` passou a carregar
    `sourceKind`, `sourceItemType` e `sourceItemId`, sem token nem URL.
  - Clicar numa faixa pula com `queue_play_list` (`play { tracks, index }`). O
    link do álbum usa `?tipo=album&faixa=` com `albumId` e o id do item.
  - "Limpar fila" chama `queue_set` com lista vazia depois do diálogo de
    confirmação; "Salvar como playlist" não aparece porque o contrato não tem
    método. Arrastar para reordenar ficou fora porque não há método de mover e
    `queue.set` substitui a fila inteira.
  - Verificado por `npm run check`, `npm run test`, `npm run build`,
    `npm run lint:css`, `cargo fmt`, `cargo clippy` e `cargo test`. Não
    verificado em app real: foco com teclado no WebView2, foco na janela nativa,
    posição do painel em telas estreitas e áudio real.

- Capas por esquema local e capa animada do álbum (2026-11-08, wire 1.18,
  `talune-protocol` 0.16.0). Spec em
  [specs/2026-11-08-capas-por-esquema-local.md](specs/2026-11-08-capas-por-esquema-local.md).
  - Shell: esquema de URI `talune-cover` (`src-tauri/src/capas.rs`, registrado
    com `register_asynchronous_uri_scheme_protocol`). Aceita só
    `image/{size}/{image_id}` (molde ou ticket, `size` da escada) e
    `video/{video_id}`; valida com `image_limits`/`video_limits` do protocolo,
    chama `image.get`/`video.get`, decodifica o base64 e responde bytes com
    `Content-Type` de lista fechada. Vídeo aceita `Range` (206/416); erro do
    engine vira status sem corpo (`not_found` 404 inclui `ticket_expired`);
    4 pedidos simultâneos ao engine; último vídeo em memória para os pedidos de
    faixa do WebView; fake devolve PNG sintético e 404 para vídeo.
  - Dois comandos, 1:1 com `settings.get`/`settings.set` de `cover.animated`:
    `cover_animated_get` e `cover_animated_set`, com `allow-*` na capability.
    `CatalogDetailItem` ganha `videoCoverId`.
  - CSP: `img-src 'self' data: talune-cover://localhost
    http://talune-cover.localhost` e `media-src` com as mesmas duas origens;
    nada de host do TIDAL, `https:`, wildcard ou `blob:`.
  - Composition root: `engine/src/media.rs` liga `Dispatcher::with_images`
    (`%LOCALAPPDATA%\Talune\cache\covers` no Windows, `~/Library/Caches/Talune/covers`
    no macOS) e `with_settings` (`settings.sqlite` ao lado dos dados do app), nos
    dois roots. `Cargo.toml`: `talune-protocol` 0.16.0 e `base64` 0.22 (direto
    no shell, já no grafo; MIT OR Apache-2.0) para decodificar o resultado do
    engine.
  - UI: `urlDaCapa` monta a URL local (o campo `url` do molde não é lido) e
    `urlDoVideoDaCapa` a do vídeo. Capa que falha some e a página recarrega os
    dados uma vez (`recargaDeCapas`, na Home e no detalhe), reabilitado a cada
    navegação. `CabecalhoAlbum` sobrepõe o `<video>` à capa estática, só com
    id, interruptor ligado e `prefers-reduced-motion: no-preference`; pausa
    fora da tela e com a aba oculta; volta à estática no erro. Configurações
    ganha "Capas" (interruptor e quatro qualidades com peso estimado);
    sem resposta do core os controles ficam desabilitados.
  - Não verificado: rede real, `videoCover` real, reprodução do `<video>` no
    WebView2 e no WKWebView, `Range` com o WebView real, app em execução.
- Ajustes de UI de rail, home, busca, player e configurações (2026-11-08):
  - Configurações/Capas perde o seletor visual de cache (1/10/30 GB, slider e
    "Limpar cache"), que não enviava intenção ao core; fica só o interruptor
    real de capas animadas (R8).
  - Home sem o título e o subtítulo visíveis no topo; as abas `For you`,
    `Editorial` e `Uploads` viram tablist com roving tabindex, setas/Home/End,
    `aria-selected` e foco visível por token.
  - Campo de busca guarda o rascunho e só aplica no Enter; digitar não altera a
    rota nem refaz a lista, então o `.conteudo` não clampa mais o `scrollTop`.
  - Espaço alterna play/pause fora de input, textarea, select, contenteditable,
    botão, link e role interativo, com `preventDefault` só quando age.
  - Item `Biblioteca` da coleção vira `Álbuns` (rótulo e aria).
  - Filtros de busca mandam `types` plurais de `search_types` do protocolo;
    antes o core descartava as seções.
- Ajustes de player e listas (2026-11-08, segundo lote):
  - Volume horizontal só a partir de 720px na lateral; mudo troca o ícone para
    `bx-volume-mute` e leva o trilho e o número a 0 só visualmente; abaixo de
    50% `bx-volume-low`, a partir de 50% `bx-volume-full`.
  - Ícone Master (hi_res e hi_res_192, cor do tier) volta às listas, cartões,
    trilhos e à linha `ano · faixas · duração` do álbum, junto do explícito; fora
    do player. Selo de texto do player mantém a cor do tier (CSS de
    `SeloQualidade` cobre lossy, lossless, hi_res e hi_res_192).
  - Selo do player com mais respiro e escondido quando o container é estreito.
  - Rolagem ao topo só quando muda a rota, não quando muda só `?q=`.
  - Play sobre a capa no cabeçalho do álbum; nas linhas o play fica na primeira
    célula da faixa. Artista clicável na coluna Artista (`artistId`).
  - Player: link do artista usa `TrackDetail.artists` e cai para `artist_id` +
    nome quando a lista vem vazia.
  - Causa do aleatório sempre na mesma faixa e do selo sem cor de tier: o
    `taluned-win.exe` em execução (PID 38904, iniciado às 12:02, em
    `C:	leng	auri-dev\debug`) é anterior aos commits do core 9c4f8c7 e
    8ac1ebb. O sidecar de `/d/tgt-talune/release` e `src-tauri/binaries` já está
    atual; é preciso encerrar o processo antigo e reabrir o app.
- Lote de bugs de UI (2026-11-08):
  - Volume: com a barra horizontal visível o ícone só alterna mudo; o painel
    vertical só existe quando não cabe e tem largura compacta.
  - Selo de qualidade volta à tipografia de badge (o botão não reseta mais a
    fonte). Selos de texto saíram de listas e cartões; o ícone Master (glifo
    `master`, arte própria, `currentColor`) aparece só para hi_res e hi_res_192,
    no player ao lado do selo com `quality_label` e no cabeçalho do álbum.
  - Busca: debounce de 650 ms e `data-focus-key` no campo, para o
    `restoreFocus` do roteador devolver o foco ao campo em vez de outro alvo.
  - Painel de qualidade sempre com as quatro opções; o core faz o fallback.
  - Área rolável da variante compacta termina acima do player
    (`margin-block-end` com a altura medida), com a barra de rolagem visível.
  - Playlist, mix e artista sem número de faixa, com colunas Música, Artista,
    Álbum e Duração; cabeçalho de colunas só em playlist e mix; álbum mantém
    numeração e não mostra cabeçalho.
  - Dependente do core: o item de catálogo não traz título do álbum, então a
    coluna Álbum de playlist e mix fica vazia; e o selo AAC do player depende
    de `quality_label` e `quality_tier` lossy no `status` (o fake do shell já
    os devolve por `quality.set`).
- Ajustes de busca, player e páginas de detalhe (2026-11-08):
  - Busca com texto local, debounce de 300 ms e Enter imediato; o input não é
    reescrito com foco.
  - Volume horizontal com trilho de 6rem derivado de tokens e valor numérico;
    `cabeVolumeHorizontal` pede 420px na lateral para não estourar a barra.
  - Shuffle, repetir, volume e trilho herdam `--trilho-cor` do tier; novo tier
    `hi_res_192` (24/192) com tom próprio em player, linha de faixa, cabeçalho
    de álbum e opção da folha.
  - `FolhaQualidade` virou painel ancorado acima do selo, sem scrim, com um
    selo por opção (`AAC 96 kbps`, `AAC 320 kbps`, `16-bit 44.1 kHz`,
    `24-bit 192 kHz`).
  - Cabeçalho do álbum com o selo MAX oficial e `ano · N faixas · duração`;
    sem borda inferior; página do artista só com `Músicas mais populares`;
    `LinhaFaixa` em playlist só mostra lossy, hi-res e 24/192.
  - Wire 1.17 consumida: `qualityTier` tipado nos itens de catálogo
    (`lossy`, `lossless`, `hi_res`) alimenta `LinhaFaixa`, `Cartao` e
    `CabecalhoAlbum`; o player usa `quality_tier` do status, incluindo
    `hi_res_192` (24/192, só na faixa em reprodução). Derivação por string do
    cliente removida. Item de catálogo não distingue 24/192.
  - `tocarEmbaralhado` faz uma chamada só: `play { tracks, shuffle: true }`
    (comando `queue_play_shuffled`, 1:1 com o wire). O core embaralha sem pivô
    e toca a primeira; o cliente não monta fila nem sorteia. O shuffle do botão
    do player segue em `queue.shuffle`.
  - Player: título leva ao álbum com a faixa selecionada (`album_id`) e cada
    artista de `TrackDetail.artists` vira um link separado por vírgula; sem
    `album_id` ou sem `artists` o texto fica sem link, sem inferir id.
  - `quality_label` AAC do core aparece como vem no `SeloQualidade`. Cabeçalho
    do álbum mostra `56min`; o rodapé mantém `56 min`.
  - Capas e contagem de rádio e mix: o cliente já lê `imageId`/`images`
    (`urlDaCapa`) e `itemCount` como o core manda.
- Home com abas `For you`, `Editorial` e `Uploads` sobre
  `catalog_home { feed? }` (wire 1.15). O wrapper repassa `feed` 1:1, o fake do
  shell responde por feed e o core decide o feed desconhecido. Herói e trilhos
  vêm da aba ativa; selo só do campo `quality`, ver-tudo só com `next_cursor` e
  `requires_session` vira convite. `Uploads` segue visível e cai em vazio
  neutro, sem pedir o feed ao core, enquanto o catálogo não publicar a aba.
  Spec em [specs/2026-11-07-home-abas.md](specs/2026-11-07-home-abas.md).
- Repositório criado com `git init -b develop`, versão `0.1.0`.
- Frontend Vite 8.3.5 com Svelte 5.57.3, TypeScript 6.0.3 e `svelte-check`
  4.7.8.
- `svelte-spa-router` 5.1.1 com roteamento por hash e versão fixa.
- Sete rotas vazias em `src/routes/`, tabela tipada em
  `src/lib/router/routes.ts`.
- Focus manager por `data-focus-key` em `src/lib/router/focus.ts`.
- Tokens do `talune-design` sincronizados por `scripts/sync-tokens.mjs`, com
  `src/styles/tokens.lock` em SHA-256.
- Base CSS em `src/styles/`: tokens em `@layer`, `theme.css` com os dois
  derivados que têm consumidor (`--tl-size-focus-offset` e
  `--tl-size-hairline`), reset em `base.css`, utilitário de acessibilidade em
  `utilities.css` e import único em `index.css`.
- Shell e rotas com `<style>` scoped mínimo sobre token: `casca`, `cabecalho`,
  `marca`, `navegacao`, `rodape` no `App.svelte`; `rota` e `nota-rota` em cada
  rota.
- Skill local `talune-css` em `.agents/skills/talune-css/SKILL.md`, registrada
  no `skills-lock.json` com SHA-256 dos bytes do `SKILL.md`.
- Hub `/library` em carrosséis (2026-11-10): a grade de atalhos sai e entram
  cinco `Trilho` (Adições recentes por `library_recent_albums`; Artistas,
  Álbuns, Músicas e Playlists por `library_query` com `sort: "added"` e
  limite 10, em paralelo e com falha isolada por grupo), cada um com setas e
  ver-mais do `VerTudo` e título só para leitor de tela; `h1` só para leitor
  de tela, sem hero nem abas. O ver-mais abre `#/library/recentes` ou
  `#/library/<grupo>/tudo` (rota nova `/library/:colecao/tudo`, mesma página
  de `/library/:colecao`). Mixes e rádios viram link para `/library/mixes`;
  Vídeos, Compras, Salvar para depois e Baixados ficam fora dos carrosséis,
  sem dado simulado. `colecoesDaHub` e `COLECAO_HUB` saem de
  `src/lib/navegacao.ts` com os testes que travavam a grade antiga.
  Spec em [specs/2026-11-09-colecao-hub-e-playlists-na-barra.md](specs/2026-11-09-colecao-hub-e-playlists-na-barra.md).
- Shell Tauri 2.12.5 com `frontendDist` em `../dist`, CSP declarada e
  capability por comando.
- Comando `client_info`, único exposto, sem campo de segredo.
- Tripwire de segredo e contrato de rota cobertos por teste; lock de token
  gerado por script.
- Ícones do app (`src-tauri/icons`) e favicon do navegador (`public/`) gerados
  do brandkit, variante sem `-geist`: macOS com squircle de 824px no canvas de
  1024px, Windows e Store do SVG próprio. `icon.icns` entra em `bundle.icon`.
  O cargo não monitora `icons/`: depois de trocar ícone, `touch
  src-tauri/src/lib.rs` força a recompilação.
- Filtro da barra e settle do volume (2026-11-11). Filtro: o selo "Tudo" ao lado do campo de busca era texto estático e nunca enviava intenção — trocar ali não filtrava nada. Agora é botão que alterna Tudo/Minha biblioteca no estado compartilhado `lib/busca/escopoBusca.svelte.ts`, o mesmo da página de Busca; na `/search` com termo, a troca refaz `catalog_search` com o `scope` do contrato (o shell já repassava `scope`/`types`, confirmado em `catalog_search`). Categorias seguem como filtro de exibição; shell fixa `limit: 20` e não expõe `sort`/`reverse`/`filters` (pendência registrada na rota, sem simulação). Volume: o gesto já enviava durante (`aoArrastar` por movimento + throttle de 75 ms), mas o soltar não assentava nada e o último valor pendente caía no temporizador — agora `Volume` liga `aoSoltar` em `confirmarVolume`, que descarrega o pendente na hora (espelha `Dragging`/`Committed` + `PreviewVolume`/`SetVolume` da referência tidalfast, só comportamento; comparação na spec de playback). Testes em `escopoBusca.test.ts`, `barra.test.ts`, `Tocador.test.ts` e `Volume.test.ts`. Gate: `npm run check`, `npm run test`, `npm run lint:css` e `npm run build` verdes. Não rodou: app Tauri em execução e Cargo (shell intacto).
- Trilho do volume com bolinha e fill concordando (2026-11-10). Causa no código: o polegar era irmão da `.via` com containing block no `.trilho` (incluía o `padding-block` do alvo de toque) enquanto o preenchimento media 100% da via, então na orientação vertical os dois viajavam em caixas diferentes. Correção: polegar dentro da `.via`, via como caixa de referência sem recorte e clique medido na via; centro do polegar coincide com a ponta do preenchimento em 0%, 50% e 100%. Tempo real no gesto com throttle de 75 ms, `prefers-reduced-motion`, `role="slider"`, teclado e foco visível mantidos. Testes em `Trilho.test.ts` e `Volume.test.ts`.

## Gate

Executado em Windows, toolchain `stable-x86_64-pc-windows-gnu` (rustc 1.99.1).

```text
cargo fmt --check                              ok, sem saída
cargo clippy --all-targets -- -D warnings      ok
cargo test                                     ok, 4 tests (tests/root.rs)
cargo build --release                          ok, C:\tleng\release\taluned-win.exe
```

`cargo fmt --all` não é usado no `engine/`: o flag formata também as
dependências por caminho (`talune-core`, `talune-audio`, `talune-protocol`) e
o gate passaria a exigir árvore limpa de outro repo. O gate usa `cargo fmt`
sem `--all`, que cobre só o crate.

## Task 1 — composition root Windows (2026-11-04)

Branch `feat/TAURI-SVELTE-sidecar-root`, mergeada em PR #5.

- Crate `engine/taluned-win`, binário `taluned-win.exe`, target separado do
  shell: `src-tauri` não foi tocado e não há `tauri-build` no grafo do root.
- Liga `Dispatcher` ao `serve()` pela porta `DomainHandler` (`DispatchPort`) e
  o snapshot pela porta `SnapshotSource` (`EngineSnapshot`); o cofre abre em
  thread dedicada e o handle é guardado pelo tempo de vida do processo.
- Lock por primeira instância do pipe (`create_pipe` com `first = true`),
  loop de aceitação com reposição da instância e encerramento limpo por
  `ctrl_c` com `shutdown` nas sessões ativas.
- Adapters porta a porta, sem regra: `WasapiPort` traduz `Output`/`OutputFactory`
  do player para WASAPI e `DispatchPort` converte `ProtocolError` em
  `DomainError` por campo. Nenhum `match` em nome de método, nenhuma validação
  de parâmetro de domínio.

Dívida, caminho relativo:

- `engine/src/root.rs`: `DispatchPort::handle` usa `block_in_place` porque a
  porta do áudio é síncrona e o dispatch é assíncrono; exige runtime
  multi-thread (o binário usa `#[tokio::main]` padrão, os testes usam
  `flavor = "multi_thread"`).
- Empacotamento via `externalBin` no `tauri.conf.json` não foi feito; o exe
  prova o disco, não o bundle.
- Bombeamento de evento (`PlayerEvent` para `engine://`) não foi feito; exige
  decidir o dono da tradução (Q3 do plano de dispatch).
- `src-tauri` não consome o pipe: nenhum comando Tauri novo, nenhuma capability
  nova.

## Task 2 — composition root com Player real (2026-11-05)

Branch `feat/TAURI-SVELTE-root-real-player`, mergeada em PR #7.

- `engine/src/root.rs`: `VaultBridge` adapta o cofre DPAPI
  (`talune-audio-secret`) para `talune-api::SecretStore` (`Secret`↔`String`,
  erro opaco). `Auth` com `Config::from_env`, sessão via `valid_tokens`
  (mesmo formato do CLI), `V1Client` com `Auth` como `TokenSource`,
  `TidalResolver` (sem legado) injetado no `Player`. `ClosedResolver` removido.
- Sem sessão válida o binário recusa subir; sem `unwrap`/`panic` novo em
  produção; sem segredo em código, log ou fixture.
- Play 14234195 pelo pipe, volume zerado, resolvido nas quatro qualidades com
  cache evitado (re-download pelo engine): LOW e HIGH 44100/16/2 `lossy`,
  LOSSLESS 44100/16/2 `lossless`, HI_RES_LOSSLESS 192000/32 (24 válidos)/2
  `hi_res`; `status` com `error` nulo e posição avançando. HI_RES falhou uma
  vez com erro transitório de segmento DASH e passou na repetição.
- `engine/Cargo.toml`: dependências `talune-api` e `talune-playback` por
  caminho, mesmo estilo das existentes.

```text
cargo fmt --check                            ok
cargo clippy --all-targets -- -D warnings    ok
cargo test                                   ok, 4 tests (tests/root.rs)
cargo build --release                        ok, C:\tleng\release\taluned-win.exe (15532840 bytes)
```

`cargo fmt` sem `--all`, como no Task 1: o flag formataria as dependências por
caminho de outro repo.

Executado em Windows, toolchain `stable-x86_64-pc-windows-gnu` (rustc 1.99.1).

```text
npm ci                                     ok, 68 pacotes, 2 low severity
npm run check                              ok, 0 errors and 0 warnings
npm run test                               ok, 3 files, 14 tests
npm run build                              ok, 134 modules, dist/ em 286 ms
cargo fmt --all --check                    ok, sem saída
cargo clippy --all-targets -- -D warnings  ok
cargo test                                 ok, 2 tests (lib), 0 (bin)
cargo build --release                       ok
```

`npm run build` não está nos oito comandos do gate da raiz, mas precede os
comandos Cargo: `tauri::generate_context!` embute `dist/` e falha sem ele.

O `cargo build --release` da árvore limpa levou 4m59s; as execuções seguintes
foram incrementais e reaproveitaram o cache.

## Task 3 — shell Tauri com pipe real (2026-11-05)

Branch `feat/TAURI-SVELTE-shell-real`, mergeada em PR #8.

- `src-tauri/src/engine.rs`: conexão por comando ao pipe do `taluned-win`
  (hello, request id 1, timeout de 5 s no hello e 10 s no request), erro
  tipado `EngineError` (`engine_unavailable`, `engine_timeout`,
  `engine_protocol`, mais `code`/`message`/`retryable` do wire) e mapeamento
  de `status`, `search`, `library.query` e `auth.status` para os DTOs.
- `src-tauri/src/commands/mod.rs`: os 8 comandos pedem o pipe;
  `queue_play` aceita `trackId` opcional (`play` com ele, `resume` sem ele) e
  `queue_play`/`queue_pause`/`queue_next` reemitem `talune://queue-status`
  com o `status` do pipe. Fake só com `TALUNE_FAKE=1`.
- `src-tauri/Cargo.toml`: `serde_json`, `tokio`, `talune-protocol` e
  `talune-engine-pipe` (só Windows) por caminho. Mesma dívida do `engine/`:
  quebra se a wire mudar sem bump; fora do Windows o pipe responde
  `engine_unavailable`.
- `src/lib/ipc/commands.ts` + `types.ts`: wrappers dos 8 comandos e
  `onQueueStatus` para o evento do pipe.
- Teste live `#[ignore]`: silencia o volume, toca 14234195 em LOSSLESS,
  lê `status` sem erro, para e restaura o volume.
- Play 14234195 pelo pipe real resolveu sem erro; `status` com `position_ms`
  presente. Prova audível é do dono.

```text
cargo fmt --all --check                ok, sem saída
cargo clippy --all-targets -- -D warnings  ok
cargo test                             ok, 9 passed, 1 ignored (live)
cargo test --lib -- --ignored live_engine  ok, 1 passed
cargo check                            ok
```

Executado em Windows, toolchain `stable-x86_64-pc-windows-gnu` (rustc 1.99.1),
`CARGO_TARGET_DIR=C:\tleng`, via `rustup.exe run` com `RUSTC`/`RUSTDOC`
apontando para o binário real (receita da Task 2: o `rustc` do PATH resolve
para shim e um `cargo test` sem `RUSTC` explícito compilou `urlpattern` com o
toolchain 1.87.0 contra rmeta de outro compilador, erro E0514).

## Task 4 — externalBin do sidecar e `tauri build` (2026-11-05)

Branch `feat/TAURI-SVELTE-externalbin-build`, mergeada em PR #9.

- `src-tauri/tauri.conf.json`: `bundle.externalBin` com `binaries/taluned-win`
  e `build.beforeBundleCommand` com `npm run build:sidecar`.
- `scripts/build-sidecar.mjs` (com `build:sidecar` no `package.json`): compila
  `engine/` em release, resolve o triple por `TAURI_ENV_TARGET_TRIPLE`,
  `rustc -vV` ou fallback GNU, e copia o exe para
  `src-tauri/binaries/taluned-win-<triple>.exe`. `binaries/` é artefato local,
  nunca commitado; o hook regenera a cada `tauri build`.
- `npm run build` ok (134 módulos). `npx tauri build` ok em
  `stable-x86_64-pc-windows-gnu` com `CARGO_TARGET_DIR=C:\tleng`: o
  `beforeBundleCommand` rodou dentro do build e recopiou o sidecar
  (sha256 `01e9dd53…7171`, 19294898 bytes, bate com `C:\tleng\release`).
- WiX 3.14.1 e NSIS 3.13 baixados pelo bundler; nenhuma ferramenta instalada à
  mão.
- Saída em `C:\tleng\release`: `talune-client.exe` (3619328 bytes),
  `bundle/msi/Talune_0.1.0_x64_en-US.msi` (8.64 MiB),
  `bundle/nsis/Talune_0.1.0_x64-setup.exe` (5.83 MiB).
- `npm run check` 0 erros, `npm run test` 14 passed.
- Efeito colateral revertido: o build atualizou `engine/Cargo.lock` (+151
  linhas, lock commitado defasado); revertido para manter o escopo, regenera a
  cada build.

Não verificado: conteúdo interno dos instaladores (sidecar dentro do MSI/NSIS
só inferido pelo sucesso do bundler, que falha com binário ausente); execução
do app instalado; fiação do shell ao caminho instalado do sidecar.

## Task 13 — composition root macOS in-process (2026-11-05)

Branch `feat/TAURI-SVELTE-mac-root`, mergeada em PR #10.

- `engine/src/mac.rs` (só `cfg(target_os = "macos")`): `MacEngine` guarda
  `Arc<Player>` + `Arc<Dispatcher>` pelo tempo de vida do shell. `start()`
  espelha o `run()` do Windows (env, `Auth`, `valid_tokens`, `V1Client` com
  `TokenSource`, `TidalResolver`, `Player`, `Dispatcher`) sem pipe, sem
  daemon e sem spawn. `with_factory` é a costura de teste e o ponto de
  injeção do shell. `dispatch` repassa ao `Dispatcher` sem `block_in_place`.
- `CoreAudioPort`/`CoreAudioOutputPort`: mesma tradução porta a porta do
  `WasapiPort` (PCM, modo, erro, fallback, dispositivo); sem `match` em nome
  de método, sem validação de domínio.
- Cofre via `talune_api::secret::default_store()`: Keychain no macOS,
  arquivo com `0o600` fora dele. Sem `VaultBridge` DPAPI no Mac.
- `engine/src/lib.rs`: exporta `MacEngine` só no macOS; plataforma fora de
  Windows/macOS recusa compilar. `engine/src/main.rs`: binário segue
  Windows-only; no macOS recusa executar com erro.
- `engine/Cargo.toml`: `talune-audio-apple` + `talune-audio-interface` só em
  `cfg(target_os = "macos")`. `engine/tests/mac.rs`: dispatch sem pipe com
  stubs (`status`, `queue.get`, método ausente, dispatcher compartilhado).
- Spec em `docs/specs/2026-11-05-mac-root.md`.

Só o Mac valida: `cargo check`/`clippy`/`test` em macOS, `start()` com
sessão real, primeira saída audível e `devices` via CoreAudio. Fiação no
`src-tauri` (`manage(MacEngine)` + comandos via `dispatch`) fica para a
próxima fatia, fora deste escopo.

## Trilho lateral logada/deslogada (2026-11-05)

Spec em `docs/specs/2026-11-05-trilho-logada-deslogada.md`.

- `Sidebar.svelte` reescrito: marca, principal (Música, Explorar, Fila),
  Coleção em `<details>` só logada, rodapé com Entrar (só deslogada) e Ajustes.
  Hover da variante A, item atual com barra accent, CSS só com token.
- `Icone.svelte`: ícones de traço inline, desenhados no repositório.
- `stylelint.config.js` + `npm run lint:css` sobre `src/styles/*.css`; `base.css`
  corrigido para `dvb` e `block flow`. `<style>` de `.svelte` fica sem lint.
- Fora: contagem, lista de playlists, topo, tocador, bloqueio de `/library`
  deslogada.

```text
npm run check     ok, 0 errors
npm run test      ok, 15 tests
npm run lint:css  ok
npm run build     ok
```

## Fatia 1 — máquinas puras da barra (2026-11-05)

Branch `feat/TAURI-SVELTE-barra-maquinas`, a partir de
`feat/TAURI-SVELTE-trilho-identico`. Spec em
`docs/specs/2026-11-05-barra-do-player.md` (não versionada nesta fatia: spec
ainda em revisão).

- `src/lib/tocador/`: `maquinaSeek.ts`, `geometriaSeek.ts`, `maquinaVolume.ts`,
  `ponteiro.ts`, `tempo.ts`, `index.ts`. Módulos puros, relógio por `agoraMs`,
  sem DOM, sem Tauri. Constantes da spec exportadas (`PASSO_SEEK`,
  `ECO_FRACAO`, `ACOMODACAO_MS`, `TEMPO_SEEK_MS`, `INTERVALO_ENVIO_SEEK_MS`,
  `INTERVALO_ENVIO_VOLUME_MS`, passos de volume).
- `formatarTempoMs` mora em `tempo.ts`; `geometriaSeek.ts` reexporta.
- Divergências da spec registradas no commit: `nivelSobTrava` recebe
  `(nivel, travado)`; `fracaoDeX` aceita `polegarPx` opcional (medido no DOM,
  sem literal); `PASSO_VOLUME_PAGINA = 0.1` novo; `selecionarExibicaoMs`
  limita a `[0, duracao]` com duração conhecida; corte de ícone baixo/alto em
  0.5.

```text
npm run check     ok, 0 errors
npm run test      ok, 44 tests (29 novos do tocador)
npm run lint:css  ok
npm run build     ok
```

## Barra de navegação (2026-11-05)

Branch `feat/TAURI-SVELTE-nav`, a partir de `fix/TAURI-SVELTE-sidebar-nav-lint`.

- `BarraNav` fica acima do `Router`, com `aria-label` vindo de `rotulo`.
- Histórico é `history.back`/`history.forward`. Não há segundo histórico no trilho.
- Busca não chama comando de catálogo. Submit só faz `push('/search')`.
- Escopo "Tudo" é texto, não filtro. Conta não inventa iniciais nem leva segredo.

## Fatias 2 e 3 — comandos, estado e componentes da barra (2026-11-05)

Branch `feat/TAURI-SVELTE-barra-componentes`, a partir de `origin/develop`.

- Shell: comandos novos 1:1 com métodos já vivos no dispatch. Cada um entra em
  `commands.rs`, no `invoke_handler` e em `allow-*` de `capabilities/main.json`.
  O shell traduz e emite `talune://queue-status` depois do comando. Não combina
  chamadas e não decide regra.
- `queue_track` chama `track` e devolve `{ trackId }` do id pedido. O corpo não
  cruza para o WebView. Teste cobre o descarte de título e de campo `url`.
- `QueueStatus` repassa `volume`, `volume_forced`, `repeat`, `quality_label`,
  `source.title`, `error` e `buffering` só quando o JSON traz o campo. Sem
  campo, `null`. `bit_perfect` não entra no DTO.
- `Tocador` mora em `Tocador.svelte.ts` (rune não compila em `.ts` puro neste
  `tsconfig`). Usa as máquinas da fatia 1, `$derived` para exibição e fração,
  contexto `createContext`, e assina `onQueueStatus`. Sem `$effect` para
  calcular valor.
- UI: `PlayerBar` na linha de baixo, ao lado do trilho. O trilho continua com
  altura total e recolhimento. Seek e volume são `<input type="range">`. Roda
  do mouse no volume usa listener não passivo. Sem popup. `SeloQualidade` só
  renderiza com rótulo; a barra passa `null`. Sem faixa: "Nada tocando". Com
  faixa: `trackId`. Favoritar, repetir, letra, fila e dispositivo nascem
  desabilitados com `title` honesto.
- Pin `talune-protocol` do shell: `0.10.0` para `0.11.0`, porque o checkout
  irmão já é esse crate. A UI não trata isso como metadado tipado.

Divergências da spec, código vence:

- Nome do componente é `PlayerBar`, não `TocadorBarra`.
- Sem `aberto`/`aoAbrir`/`aoFechar`: a tarefa proíbe popup.
- Sem prop `bitPerfeito`. Sem selo nesta entrega, mesmo se `quality_label`
  vier no status.
- Fila e dispositivo ficam desabilitados: o comando existe, o painel não entrou
  nesta fatia. A spec 2.2 os marca habilitados.
- Sem colapso mobile por container query: a condição de largura exige literal
  `rem`/`px` ou `var()` que o CSS não resolve na query. O container está
  declarado e o `gap` usa `cqi`. Pedido ao `talune-design`: token de limiar de
  container, ou exceção sancionada.
- Ponte contínua de `playback.state`, `track.started`, `track.ended` e
  `position` não entrou. É a fatia 4 da spec. O pipe atual é uma conexão por
  comando; reencaminhar o `Value` cru violaria a fronteira.
- Otimismo visual de tocar/pausar não entrou: a spec não fixa o prazo desse
  controle. Seek e volume usam as máquinas, que já expiram.
- `stop` tem comando e não tem botão: a anatomia não inclui parar.

Pedidos ao `talune-design`, sem token inventado: limiar de container da barra,
série neutra de capa sem arte (hoje `--tl-color-surface-raised`), texto curto
de selo, anel de foco por alvo.

```text
npm run check          ok, 0 errors
npm run test           ok, 54 tests
npm run lint:css       ok
npm run build          ok
cargo fmt --all --check                    ok
cargo clippy --all-targets -- -D warnings  ok
cargo test                                 ok, 13 passed, 1 ignored
cargo build --release                      ok, 1m 51s
```

## Condições de ambiente do gate

1. **Toolchain.** O `rustc` e o `cargo` de `.cargo/bin` são links simbólicos
   criados fora do Windows e não executam (`Os error 448`). Todo comando Cargo
   rodou via `rustup.exe run stable-x86_64-pc-windows-gnu`, com `RUSTC` e
   `RUSTDOC` apontando para o binário real do toolchain.
2. **Espaço no caminho.** `windres` do MinGW quebra com espaço no caminho do
   `target`: `cc1.exe: fatal error: Audio\talune-client\...`. O gate usa
   `CARGO_TARGET_DIR` em caminho sem espaço. Sem essa variável, o build para no
   `tauri-winres`.
3. **`common-controls-v6` desligado.** Com a feature padrão, `muda` importa
   `TaskDialogIndirect` do `comctl32.dll` v6. O binário do app recebe o
   manifesto e carrega; o executável de teste não recebe, cai no `comctl32` v5 e
   morre com `0xC0000139` (`STATUS_ENTRYPOINT_NOT_FOUND`). A feature ficou
   desligada: `tauri` usa `default-features = false` com `wry`, `compression` e
   `dynamic-acl`. Nenhuma tela usa diálogo nativo do sistema.
4. **`crate-type` só `rlib`.** Com `cdylib`, o linker GNU falha com
   `error: export ordinal too large: 90847`. `staticlib`/`cdylib` voltam quando o
   projeto mobile entrar, que depende do MSVC (S1).

## Shell auth L1+L2 (2026-11-06)

- `auth_login` (device + external) com fake atrás de `TALUNE_FAKE=1` e DTO sem segredo.
- `auth_complete({login_id, callback_url})` pede `auth.complete` e devolve `signedIn` via `auth_of`; vazio rejeitado com `invalid_request`.
- `auth_logout()` idempotente: pede `auth.logout` e devolve deslogado; sem evento.
- Capabilities `allow-auth-login`, `allow-auth-complete` e `allow-auth-logout` no mesmo commit; lista fechada em `src-tauri/commands.rs`.
- `displayName` segue `None` até o core entregar campo tipado (P3).
- Gate: `npm run test` 61 passed, `cargo fmt` ok, `cargo clippy` ok, `cargo test` 20 passed + 1 ignored (protocolo em develop 0.11; P1 0.12 em branch própria).

## Telas auth L3+L4 (2026-11-06)

- Wrappers IPC em `src/lib/ipc`: `AuthChallenge/AuthLoginParams/AuthCompleteParams` + `authLogin/authComplete/authLogout` só invoke tipado; tripwire proíbe `email` no WebView (`user_code`/`verification_uri` permitidos como texto).
- `Auth.svelte`: só Entrar com TIDAL — device (código + verificar via `authStatus`, core faz polling) e external (URL + colar callback → `authComplete`); estados idle/carregando/pendente/logado/erro/expirado; campo ausente desabilita; sem segredo, sem {@html}, sem Criar conta (core não cadastra).
- `ContaNav`: deslogada só Entrar; logada avatar com inicial + nome, sem nome desabilita com texto neutro; `aria-label="Conta"` estático; nome vem de `authStatus` via `App.svelte` → `BarraNav`.
- Gate: `npm run check` 0 erros, `npm run test` 63 passed, `npm run build` ok, `npm run lint:css` limpo.

## Telas auth L3+L4 — porte visual e estados (2026-11-06)

- `Auth.svelte` reescrita sobre um único CTA `Entrar com TIDAL`: seletor de modo
  (código/navegador), estados ocioso/carregando/pendente/logado/erro/expirado,
  contagem regressiva derivada de `expiresIn`, cópia com retorno vivo e
  mensagem amigável para `invalid_request`, `unsupported_capability` e
  `engine_timeout`.
- R8 aplicada: `callbackUrl`, `loginId`, `verificationUri` e `userCode` ausentes
  desabilitam o controle; `Completar login` só habilita com URL não vazia e
  desafio vivo.
- Idempotência: toda ação checa `ocupada` e a liberação derivada antes de
  chamar o shell; duplo clique não abre dois logins.
- Lógica pura em `src/lib/ipc/authFluxo.ts` (prazo, expiração, habilitação e
  mensagem de erro) coberta por `authFluxo.test.ts`.
- `ContaNav` sem ícone genérico: deslogada só `Entrar`; logada, inicial em mono
  sobre `surface-raised` mais o nome; sem `displayName`, botão neutro
  desabilitado. `aria-label="Conta"` literal preservado e email nunca lido.
- `sessaoAuth.svelte.ts` guarda o último `authStatus` tipado e faz a barra
  reagir na hora ao login e ao logout; `App` injeta o estado em `BarraNav`.
- Tripwire em `src/lib/ipc/boundary.test.ts` passa a varrer todo `src/`, cobre
  camelCase (`deviceCode`, `accessToken`, …), `code_verifier` e proíbe rede no
  WebView.
- Gate: `npm run check` 0 erros, `npm run test` 100 passed, `npm run build` ok,
  `npm run lint:css` limpo.

## Lint de CSS em componentes (2026-11-06)

- `lint:css` agora cobre `.svelte`: `scripts/lint-svelte-css.mjs` extrai `<style>`, roda `stylelint-config-modern` + bans talune-css (oklch/px/em/rem fora de clamp).
- Escape documentado `token-pendente:` por linha, só com motivo + pedido ao design.
- Pendente ao design: token de largura do campo de busca (`CampoBusca` ainda com `20rem` literal anotado).

## Auth external — abrir navegador e colar em 1 clique (2026-11-06)

- `auth_login` external passa a abrir a `verification_uri` no navegador do sistema
  assim que o core devolve o desafio, usando `tauri-plugin-opener` (MIT/Apache).
- Regra dura no shell: só abre URL com esquema `https` e host terminado em
  `tidal.com`; `verification_uri` vem do core, nunca de campo digitável.
  Validação fica em `verification_uri_valida`, coberta por teste que recusa
  `http`, host fora do domínio e host que só termina em `tidal.com`.
- `auth_complete_colado(login_id)` lê a área de transferência do lado Rust via
  `tauri-plugin-clipboard-manager` (MIT/Apache) e reaproveita o caminho exato de
  `auth_complete` (`auth_complete_impl`): mesma validação de não-vazio, mesmo DTO
  e sem segredo. Capability `allow-auth-complete-colado` no mesmo commit.
- `Auth.svelte` (external): após Gerar, navegador abre sozinho; cartão mostra a
  URI como texto e ganha botões "Colar e completar" (primário) e
  "Completar login" (manual), mantendo "Copiar endereço", campo de retorno,
  estados, erro, prazo e R8 inalterados. Sem `{@html}`, sem email, sem cor literal.
- Loopback e deep link seguem fora de escopo (decisão do dono).

## Auth embutido e espera automática (2026-11-06)

- `auth_autorizar_embutido(login_id, verification_uri, expires_in)` abre uma
  `WebviewWindow` com label `talune-auth` (“Entrar com TIDAL”, 480x640, com foco)
  na URI recebida, faz poll de ~900ms da URL da própria janela e completa pelo
  caminho exato de `auth_complete` (`auth_complete_impl`) assim que a navegação
  traz `code` no query. A janela é fechada ao concluir.
- Validação no shell antes de abrir qualquer janela: `login_id` não vazio,
  `verification_uri` https no domínio `tidal.com` (validador existente) e
  `expires_in` na faixa 60..=3600. Fora disso, `invalid_request`.
- Desfechos: `code` encontrado → sessão; janela fechada → `auth_cancelled`;
  prazo estourado → `engine_timeout` (com a janela fechada); falha ao criar a
  janela → `window_unavailable`. Nenhum DTO carrega segredo: o `code` só existe
  dentro do shell, entre a URL e o `auth.complete`.
- Decisões puras cobertas por teste em `src-tauri/src/commands/mod.rs`:
  `url_tem_code` (matcher de `code`), `prazo_embutido_valido` (faixa) e
  `desfecho_autorizacao` (continuar/concluir/cancelado/esgotado).
- Capability `allow-auth-autorizar-embutido` no mesmo commit. A janela
  `talune-auth` fica fora da capability `main`, então não alcança comando algum.
- `Auth.svelte` external: “Autorizar aqui mesmo” é o primário do modo navegador;
  enquanto a janela está aberta o cartão mostra “Aguardando autorização…” e
  “Cancelar”. “Colar e completar”, o campo manual e “Copiar endereço” seguem.
  Cancelar só encerra a espera local, porque não há comando de janela no wire; se
  a sessão chegar depois, o estado logado é aplicado.
- Abrir o navegador continua sendo o auto-open que `auth_login` external já faz:
  não existe método de wire 1:1 para abrir URL a partir do WebView, e a lista
  fechada de comandos e a capability exata foram mantidas.
- Device: depois de Gerar, o frontend consulta `authStatus` no `interval` do
  desafio com piso de 2s (`src/lib/ipc/authPoll.ts`, testado com timers falsos),
  para em logado, expirado, erro, novo Gerar, troca de fluxo, unmount e logout.
  “Já autorizei — verificar” continua manual.
- `TALUNE_FAKE=1`: `auth_autorizar_embutido` curto-circuita para logado antes
  de validar a URI, então o desafio external fake (`login.example`, host fora do
  domínio permitido) não é mais recusado por esse caminho. O validador continua
  coberto por `desafio_external_do_fake_e_recusado_pelo_validador`.
- Loopback, deep link e parse de `code` no WebView seguem fora de escopo: o shell
  só repassa a URL de retorno ao core.
- Gate: `npm run check` 0 erros, `npm run test` 114 passed, `npm run build` ok,
  `npm run lint:css` limpo, `cargo fmt --all --check` ok,
  `cargo clippy --all-targets -- -D warnings` ok, `cargo test` 30 passed + 1
  ignored.

## Auth embutido por padrão (2026-11-06)

- `auth_login` external não abre mais o navegador. `tauri-plugin-opener` saiu do
  `Cargo.toml`, do `lib.rs` e do código; o shell não tem caminho para abrir URL.
- `auth_cancelar_embutido()` fecha a janela `talune-auth` e é idempotente: sem
  janela, devolve `Ok`. Capability `allow-auth-cancelar-embutido` no mesmo commit.
- `fechar_janela_auth` é o único fechamento da janela embutida; abrir, concluir,
  esgotar e cancelar passam por ele. Coberto com `tauri::test::mock_app`: janela
  aberta fecha, ausência de janela não falha.
- `Auth.svelte` external: “Entrar com TIDAL” gera o desafio e abre a janela
  escura em sequência; a espera mostra “Aguardando autorização…” e “Cancelar”, que
  chama o comando e encerra a espera. O navegador vira a alternativa secundária
  “Prefere o navegador?”, em `<details>`, com endereço, Copiar, campo de retorno,
  “Colar e completar” e “Completar login”. “Abrir a janela de novo” reaproveita o
  mesmo desafio, sem gerar outro login.
- R8 mantida: sem endereço ou sem desafio vivo, os controles continuam
  desabilitados; `email`, `{@html}` e cor literal seguem fora.
- Device intocado: código, `authStatus` no intervalo e “Já autorizei”.
- Testes novos: `login_external_devolve_desafio_sem_janela_nem_navegador`,
  `shell_nao_embarca_plugin_de_navegador`, `cancelar_embutido_sem_janela_e_idempotente`,
  `cancelar_embutido_fecha_a_janela_aberta`, wrapper `authCancelarEmbutido` e
  tripwire do fallback em `src/routes/auth.test.ts`.
- Gate: `npm run check` 0 erros, `npm run test` 117 passed, `npm run build` ok,
  `npm run lint:css` limpo, `cargo fmt --all --check` ok,
  `cargo clippy --all-targets -- -D warnings` ok, `cargo test` 34 passed + 1
  ignored.

## Device flow removido da UI (2026-11-07)

- O TIDAL recusa nosso `client_id` no device flow (`invalid_request`, `Client is not a Limited Input Device client`, verificado com e sem `scope`); core cobre o fluxo com 18 testes, mas sem credencial entitulada ele nunca completa.
- UI agora só oferece external (janela embutida + navegador manual). Shell aceita `device` como dormência (contrato intacto); padrão virou `external`.
- Para reativar um dia: prover `TIDAL_CLIENT_ID` de cliente Limited Input Device (o core já lê do env, sem código novo) e religar a aba.

## Componentes comuns: diálogo e estado vazio (2026-11-06)

Branch `feat/client-dialogo-vazio`, a partir de `origin/develop`. Primeiros
dois componentes de `src/components/comum/`.

- `Dialogo.svelte`: `role="dialog"`, `aria-modal="true"`, rótulo e descrição
  ligados por id gerado com `$props.id()`; nada de id global fixo. Foco
  inicial no cancelar por `bind:this` mais `.focus()`; Escape cancela por
  `<svelte:window onkeydown>`; clique fora não fecha, porque ação destrutiva
  exige gesto explícito no botão.
- Confirmar nasce em `perigo` e aceita `primario`; cancelar é sempre
  secundário. Rótulos por prop. Texto entra como texto: sem `{@html}`.
- Campo opcional ausente, `null` ou só espaço não gera elemento vazio nem
  `aria-describedby` órfão. A consequência só aparece quando tem título ou
  texto.
- `Vazio.svelte`: glifo do `Icone` do repositório, título, corpo opcional e
  ação opcional. A ação só nasce com rótulo e callback: sem um dos dois o
  botão é omitido, nunca se simula ação (R5 do ADR 0005).
- `tom="erro"` marca `data-tom` e pinta glifo e ação em perigo; o neutro usa
  ação secundária. Hoje o glifo é `buscar` nos dois tons porque o `Icone` não
  tem glifo de aviso.
- CSS só com token: `ch` como medida de leitura, `calc()` sobre espaço,
  `color-mix()` sobre token, zero `px`/`rem`/`em`/hex, sem `@scope` e sem
  `:global`. Transição só em `prefers-reduced-motion: no-preference`.
- Teste por `svelte/server` para papel, ids, omissões e tom; contrato de
  fonte para o que o SSR não executa: ligação dos `onclick`, `Escape`, foco
  inicial e ausência de clique no fundo.

Fora desta fatia: armadilha de foco (Tab não fica preso), restauração do foco
ao fechar, `<dialog>` nativo ou portal, glifo de aviso no `Icone` e o botão
compartilhado entre os dois componentes, hoje duplicado no `<style>` scoped.

```text
npm run check     ok, 0 errors and 0 warnings
npm run test      ok, 20 files, 140 tests (17 novos)
npm run build     ok, 240 modules
npm run lint:css  ok, 26 .svelte
```
## Menu de contexto (2026-11-07)

- `src/components/comum/MenuContexto.svelte`: menu de contexto do produto, com
  `role="menu"`, `role="menuitem"` e `role="separator"`, `aria-label` vindo de
  `rotulo`, cabeçalho capa + título + subtítulo, atalho em texto mono, item
  perigoso com `data-danger="true"` e item desabilitado com `disabled` +
  `title=motivo` (R8).
- Svelte 5 direto: `$props`, `$state` para o item ativo, `{@attach}` para focar
  o primeiro item habilitado na montagem e `<svelte:window onclick>` com
  `closest('[data-menu-contexto]')` para fechar ao clicar fora. Setas cima/baixo
  movem o foco com wrap e pulando desabilitados; Enter aciona; Escape e clique
  fora chamam `aoFechar`. Todo rótulo entra como texto, sem `{@html}`.
- Contrato do item testável fora do DOM, exportado no `<script module>`:
  `ItemMenu`, `AcaoMenu`, `primeiroHabilitado`, `vizinhoHabilitado`,
  `acaoDaTecla` e `estaDentroDoMenu`. `icone` e `separador` são campos
  opcionais do item para cobrir ícone e separador sem SVG inline novo; ícone usa
  o `Icone` existente.
- `src/components/comum/MenuContexto.test.ts`: 15 testes de cabeçalho, itens,
  perigo, desabilitado, escape de texto, navegação com wrap nas bordas, Enter,
  Escape e clique fora. O ambiente do vitest é `node`: a interação é verificada
  pelas funções puras do `<script module>` e o markup pelo `svelte/server`.
- Gate: `npm run check` 0 erros e 0 avisos, `npm run test` 140 passed em 20
  arquivos, `npm run build` ok, `npm run lint:css` limpo (26 `.svelte`).

## Revisão de diálogo, vazio e menu (2026-11-06)

Aplica os itens Required/Critical da revisão sobre a fatia anterior. Nada aqui é
opcional: `role`/`aria-modal` manuais, Escape por `<svelte:window>`, índice
fantasma no menu e glifo fixo no vazio saíram.

- **`Dialogo` sobre `<dialog>` nativo.** `showModal()` no `{@attach}` dá
  contenção de foco, `inert` do resto e top layer sem código. Saíram
  `role="dialog"`, `aria-modal="true"`, `<svelte:window onkeydown>` e o
  `$effect` de foco. Escape chega pelo evento `cancel` do próprio elemento, que
  chama `aoCancelar` uma vez só. `<dialog>` é baseline nos três WebViews do
  produto (WebView2, WKWebView, System WebView), então não há fallback.
- **Foco.** `autofocus` no botão cancelar (ação segura em confirmação
  destrutiva). `document.activeElement` é guardado na montagem e devolvido no
  `close`; a devolução é idempotente e só toca elemento ainda conectado.
- **Nunca perde ação (R2).** A camada do diálogo é o próprio `<dialog>`: rola
  com `overflow: auto`, centraliza com `place-items: safe center` e o painel tem
  `max-block-size: 100%`. `overscroll-behavior: contain` na camada e no
  `::backdrop` impede a rolagem de vazar para a página; nada de `overflow:
  hidden` em `html`/`body`. Clique fora continua não fechando: sem
  `closedby="any"` e sem `onclick` na camada.
- **`Botao.svelte` (R7).** Componente comum com
  `variante: 'secundario' | 'primario' | 'perigo'` exposta em `data-variante`,
  `autofocus` opcional e `children` como snippet. `Dialogo` e `Vazio` consomem
  o mesmo botão e o CSS duplicado saiu dos dois `<style>`.
- **Menu com entrada autônoma (R3).** `EntradaMenu` é união discriminada:
  `{ tipo: 'separador', id }` ou `{ tipo: 'item', id, rotulo, ... }`. As funções
  puras filtram por tipo com `apenasItens`, então separador não conta como item
  e não sobra índice fantasma. `primeiroHabilitado`, `vizinhoHabilitado` e
  `acaoDaTecla` trabalham com `id`, não com posição. No DOM, cada botão carrega
  `data-id` e um `Map` de refs preenchido por `{@attach}`; não existe mais
  `querySelectorAll` casado com o array.
- **Acionar fecha (R4).** `acionar(id)` chama `aoAcionar(id)` e, em sequência,
  `aoFechar?.()`. Vale para clique e para Enter. Escape do menu faz
  `preventDefault()` e `stopPropagation()` antes de fechar, então o menu dentro
  de um diálogo não derruba os dois (R5).
- **Posição (C2).** Props de âncora `x`/`y`, `position: fixed`, medição no
  `{@attach}` com `getBoundingClientRect()` contra `visualViewport` (com queda
  para `innerWidth`/`innerHeight`). `posicionarMenu()` é pura e testável: inverte
  na vertical e na horizontal quando não cabe, desliza para dentro quando nem
  invertido cabe e devolve `alturaMaxima` para o `max-block-size` inline, com
  `overflow: auto` no menu. A margem de 8px é matemática de posicionamento em
  JS, não declaração visual de CSS; não existe token para ela.
- **Glifo de aviso (R6, R10).** `Icone` ganhou `aviso`
  (`triangle-exclamation-point` do Lucide). `Vazio` usa `buscar` no neutro e
  `aviso` no erro, e o tom também escolhe a variante do botão.
- **Testes (R8, R9).** O que o SSR não executa virou tripwire declarado no nome
  do teste (`tripwire: ...`): `showModal()`, `autofocus`,
  `document.activeElement`, `onclose`, `oncancel`, `place-items: safe center`,
  a ordem `aoAcionar` → `aoFechar` e a ausência de `querySelectorAll`. Saiu a
  asserção de seletor literal do fundo. `Vazio.test.ts` verifica glifo por tom
  pelo SVG renderizado, além do tripwire do mapeamento. `Botao.test.ts` cobre
  variante, `type="button"`, conteúdo projetado, `autofocus` e ligação do
  clique.
- Fora desta fatia: jsdom/testing-library, roving tabindex com Home/End,
  `<dialog>` para o menu, Popover API e os itens O1–O6 e N1–N5 da revisão.

```text
npm run check     ok, 0 errors and 0 warnings
npm run test      ok, 21 files, 161 tests
npm run build     ok, 242 modules
npm run lint:css  ok, 27 .svelte
```

## Follow-ups dos componentes comuns (2026-11-06)

Branch `feat/client-comum-followups`, a partir de `origin/develop`. Aplica os
itens P0/P1 da revisão de oito skills sobre `src/components/comum/`.

- **Área de toque por ponteiro (talune-css 1.1/1.2).** `Botao.svelte` e o
  `.item` de `MenuContexto.svelte` continuam em
  `--tl-size-control-height-desktop` e passam a
  `--tl-size-control-height-mobile` em `@media (pointer: coarse)`. O token
  deixou de ficar ocioso; nenhum literal entrou.
- **Contraste (talune-css 1.3, web-design 6.5).** O atalho do item saiu de
  `--tl-color-text-muted` (3.02:1) para `--tl-color-text-secondary` (6.01:1).
  O item perigoso continua em `--tl-color-danger` (4.30:1 sobre
  `surface-overlay`): não existe token de texto perigoso que passe AA e o
  cliente não inventa cor. Pedido ao `talune-design` registrado em Pendências.
- **Top layer (modern-web 3.1).** O menu virou `popover="auto"` com
  `showPopover()` e `hidePopover()`; `z-index` saiu do `<style>`. O
  posicionamento `position: fixed` foi mantido, porque a âncora vem em
  coordenadas de cliente e `posicionarMenu()` já cobre inversão e deslize; a
  top layer não muda a conta. O `ontoggle` converte o fechamento nativo
  (light dismiss e Escape) em `aoFechar`, com guarda contra chamada dupla.
  Popover API é baseline no WebView2 e no System WebView atuais; no Apple exige
  WKWebView 17, então o mínimo de macOS/iOS do produto precisa confirmar isso.
  Não há fallback de `z-index`.
- **Separador nativo (modern-web 3.2).** `role="separator"` em `<div>` virou
  `<hr class="separador" />`; o CSS zera `border` e `margin` herdados do
  elemento.
- **Teclado (modern-web 3.3, ux 8.2).** `Home` e `End` saltam para as bordas
  habilitadas (`ultimoHabilitado()` novo) e `Tab` fecha o menu sem
  `preventDefault`: o foco segue o fluxo e não fica preso em item que sai do
  DOM.
- **Sem flash de posição (animation 4.1, web-perf 5.1-5.3).** O menu nasce com
  `visibility: hidden` até `data-posicionado`, faz uma leitura por
  reposicionamento com `getBoundingClientRect()` (sem `max-block-size` no
  caminho) e só então pinta.
  `ResizeObserver` no próprio menu e `resize`/`scroll` de `visualViewport`
  reposicionam, todos removidos no teardown. `visualViewport.offsetLeft` e
  `offsetTop` entram na âncora para o caso de pinch-zoom.
- **Saída garantida (ux 8.1/8.3/8.4).** `aoFechar` é prop obrigatória, o menu
  guarda `document.activeElement` na montagem e devolve o foco ao gatilho no
  teardown, e `focusin` fora do menu fecha. O caminho de `Tab` não devolve foco
  quando o foco já saiu.
- **Padrões de tom (ui 7.1/7.2).** `Dialogo.tomConfirmar` nasce em `primario`;
  `perigo` só entra quando o chamador pede. `Vazio` aceita `glifo` opcional e
  mantém o padrão por tom (`buscar` no neutro, `aviso` no erro).
- **Item desabilitado (web-design 6.1, ux).** Continuam `disabled`,
  `aria-disabled` e `title`; o motivo agora também existe como texto oculto
  ligado por `aria-describedby` com `.tl-visualmente-oculto`, sem depender de
  tooltip.

Fora desta fatia: jsdom/testing-library, roving tabindex completo, os itens
O1-O6 e N1-N5, token novo no `talune-design` e as mudanças de
`modoTocador`/`PlayerFlutuante`/`Exibir`, que ficam na PR #29.

```text
npm run check     ok, 0 errors and 0 warnings
npm run test      ok, 21 files, 170 tests
npm run build     ok, 242 modules
```

## Modo do tocador: compacta, completa e sobreposta (2026-11-06)

- **Store.** `src/lib/ipc/modoTocador.svelte.ts` guarda a variante em classe com
  `$state`, no padrão do `sessaoAuth`. `VARIANTES_TOCADOR` é a lista única e o
  padrão é `completa`. Lê e grava em `localStorage` com fallback em memória: sem
  armazenamento, ou com armazenamento que lança, a escolha vale até fechar a
  janela e o app não quebra. Valor gravado desconhecido volta ao padrão.
- **Três variantes, um componente.** `PlayerBar` troca tudo por
  `data-variante`; não existe cópia de markup. `compacta` é a barra de sempre
  (fundo `surface` e fio superior) e serve de base do CSS. `completa` e
  `sobreposta` são a pill: `inline-size: 100%` com
  `max-inline-size: var(--tl-size-content-max)`, raio `--tl-radius-pill`, fundo
  `color-mix(in oklab, var(--tl-color-surface) 88%, var(--tl-color-background))`,
  elevação 3 e `pointer-events: auto` para a faixa transparente do rodapé
  deixar o conteúdo clicável em volta. `PlayerFlutuante` é o invólucro que
  centraliza a pill e, em `sobreposta`, reserva margem inferior maior.
- **Ociosa encolhe.** `[data-estado='idle']` reduz a pill a
  `calc(var(--tl-size-content-max) / 4)`, usa `--tl-size-mini-player` como
  altura e esconde transporte e laterais, sem esconder o alerta de erro
  (`:not(:has(.erro))`). A transição de `max-inline-size` e `min-block-size`
  fica dentro de `prefers-reduced-motion: no-preference`; fora dali o estado
  muda por corte.
- **Rodapé.** `App.svelte` pinta `background-color: var(--tl-color-surface)` só
  em `.rodape[data-variante='compacta']`. Nas duas flutuantes o rodapé fica
  transparente, segue `position: sticky` e recebe `pointer-events: none`; a
  pill devolve o clique. Sem `style:` inline.
- **Settings.** O bloco Exibir usa `<select>` nativo com `bind:value` na store e
  `onchange` que persiste a escolha, com as três opções em português. Sem
  radio, sem `{@html}` e sem valor literal: só token e `color-mix()`.
- **Escopo de valor.** O mock pedia `min(64rem, 92vw)` e raio de `1.75rem`. Não
  existe token para nenhum dos dois: a largura virou `100%` com
  `max-inline-size: var(--tl-size-content-max)` e o raio, `--tl-radius-pill`.
  O progresso absoluto na base do mock não entrou: o `Progresso` real é um
  `input[type=range]` com tempos, não uma faixa decorativa, e posicioná-lo na
  borda da pill cortaria alvo de toque e foco. Pedido pendente ao
  `talune-design`: token de largura da pill e de raio entre `lg` e `pill`.
- Fora desta fatia: jsdom, `src-tauri/**`, engine, token novo no cliente.

```text
npm run check     ok, 0 errors and 0 warnings
npm run test      ok, 24 files, 186 tests
npm run build     ok, 245 modules
npm run lint:css  ok, 27 .svelte
```

## Paridade da barra com os mocks (2026-11-06)

Branch `fix/client-player-paridade-mocks`, a partir de `origin/develop` (#32).
Escopo: `src/components/player`, rodapé do `App.svelte`, rótulos do select de
`Settings.svelte`, testes co-localizados e este status. Mock de referência:
`variante-b-deepseek` e `variante-d-sintese` (`player-bar.html` e
`player-flutuante.html`). Nenhum dado do core foi simulado.

### Tabela de paridade

| Item do mock | Porte antes | Decisão |
| --- | --- | --- |
| Três zonas: now, center, right | tinha | mantido |
| Now em grade, com favoritar à direita | parcial: flex | portado (`minmax(0, 1fr) auto`) |
| Capa, título e subtítulo (artista · álbum) | parcial: capa e título; subtítulo ausente | omisso, R8: sem campo tipado |
| Origem com semente e pivô | parcial: só `sourceTitle` | omisso, R8: sem campo tipado |
| `title` no texto cortado por ellipsis | não tinha | portado |
| Transporte: embaralhar, anterior, tocar, próxima, repetir | tinha; repetir desabilitado | mantido; `repeat.set` não existe no wire |
| Estado pressionado do botão de alternância | não tinha | portado: accent sobre `--tl-color-accent-tint` |
| Retorno de clique do botão | parcial: só hover | portado: `--tl-color-overlay-pressed` |
| Tamanho de ação do tocador | usava `--tl-size-control-height-desktop` | portado: `--tl-size-player-action` |
| Raio das ações | pill | portado: `--tl-radius-md`, como o mock; tocar segue pill |
| Seek com tempos decorrido e total | tinha | mantido |
| Trilha desenhada do seek | não | mantido o `input[type=range]`; faixa decorativa cortaria alvo de toque |
| Volume com glifo e trilha | parcial: glifo e range | mantido; o range é o controle, o glifo não é botão |
| Selo de qualidade | placeholder sem rótulo | bloqueado: `qualityLabel` existe no DTO, mas o store `Tocador` não o expõe e `src/lib/tocador` está fora desta branch |
| Selo bit-perfect | ausente | omisso, R8: fora do DTO de propósito |
| Letra | desabilitado | omisso, R8: `lyricsResult` ainda não é tipado |
| Favoritar | desabilitado | omisso, R8: sem `favorite.set` |
| Fila e dispositivo | desabilitados | fora do escopo: faltam os painéis |
| `aria-label` do rodapé | não tinha | portado: `Reprodutor` |
| Pill translúcida, raio pill e elevação 3 | tinha | mantido |
| Largura `min(64rem, 92vw)` | `100%` com `--tl-size-content-max` | pendente de token; pedido já registrado |
| Raio de `1.75rem` | `--tl-radius-pill` | pendente de token; pedido já registrado |
| Ociosa encolhe, esconde transporte e laterais | tinha, mas encolhia ao pausar | corrigido: ociosa só sem faixa |
| Ociosa com capa menor | não | pendente de token para capa reduzida; `--tl-size-cover-row` é de linha, não de capa |
| Container query esconde volume e selo abaixo de 68rem | não | pendente: a condição exige limiar e o CSS não aceita `var()` na query; pedido ao `talune-design` |
| Arte da capa sem imagem | placeholder neutro | pendente: não há série de arte neutra no design |
| Progresso na borda inferior da pill | não | mantido fora: o range real precisa de alvo de toque e foco |
| Dock mobile com navegação | não | fora do escopo: mobile |

### Portado nesta branch

- `BotaoIcone`: `--tl-size-player-action`, `--tl-radius-md`, estado
  `[aria-pressed='true']` com accent e tint, `:active` com overlay e transição
  só em `prefers-reduced-motion: no-preference`. O tocar mantém pill e o
  tamanho de controle mobile.
- `FaixaAtual`: `title` no título e na origem, só quando há valor; o vazio
  continua sem `title`.
- `PlayerBar`: zona da faixa em grade de duas colunas, com o favoritar encostado
  à direita; laterais em `gap` xs; gap da zona em md, como o mock.
- `App.svelte`: rodapé nomeado `Reprodutor`.
- `Settings.svelte`: rótulos `Pill flutuante`, `Barra no rodapé` e
  `Pill sobreposta`, com o texto do campo explicando a folga da sobreposta.

### Correção de estado

`estadoCaixa` passou a depender só de `faixaId`. Antes o flag `tocando`
decidia, então pausar reduzia a pill a `calc(--tl-size-content-max / 4)` e
escondia o `.centro`, inclusive o botão de tocar. Ociosa agora é só ausência de
faixa; pausar mantém a caixa cheia e o transporte visível.

```text
npm run check     ok, 0 errors and 0 warnings
npm run test      ok, 27 files, 209 tests
npm run build     ok, 3 assets, 442 ms
npm run lint:css  ok, 27 .svelte
```

## Login real no macOS via MacEngine in-process (2026-11-06)

- `engine/src/mac.rs`: `start()` não recusa mais subir sem sessão. Falha em
  `valid_tokens` gera `StoredTokens` vazio, um `eprintln` e o engine segue
  deslogado, como o `run()` do Windows; o primeiro login passa a ser possível.
  O dispatcher nasce com `.with_login(LoginManager::new(auth.clone()))`, então
  `auth.status`, `auth.login`, `auth.complete` e `auth.logout` existem no
  wire desde o boot. `LoginManager` vem de `talune-api`, sem tocar no
  `talune-core`.
- `src-tauri/src/engine.rs`: no macOS, `request()` chama
  `MacEngine::dispatch` in-process e traduz `ProtocolError` para `EngineError`
  (`code`, `message`, `retryable`). Windows segue no pipe; outra plataforma
  segue respondendo `engine_unavailable`. `TALUNE_FAKE=1` curto-circuita antes
  de qualquer caminho, como hoje.
- Desenho: `OnceLock<Arc<MacEngine>>` no módulo `engine`, preenchido no `setup`
  do `run()`, em vez de `manage` + `State` nos 27 comandos. Os comandos já
  chamam `engine::request(method, params)`, então DTOs e assinaturas vistas
  pela UI não mudam; `State` obrigaria a tocar as 27 assinaturas e os testes de
  comando, sem ganho. `install_mac_engine` usa
  `tauri::async_runtime::block_on(MacEngine::start())`; falha vira `eprintln` e
  o primeiro comando devolve `engine_unavailable`, nunca `panic`. Custo
  aceito: o `setup` bloqueia a thread principal durante Keychain e eventual
  refresh de token.
- `MacEngine::start()` é pulado quando `TALUNE_FAKE=1` está ligado, para o dev
  fake não tocar Keychain nem rede.
- `src-tauri/Cargo.toml`: `taluned-win = { path = "../engine" }` só em
  `cfg(target_os = "macos")`. O brief citava `../../engine`, mas `src-tauri` é
  irmão de `engine` dentro de `talune-client`; aquele caminho resolvia para
  fora do repositório.
- `engine/tests/mac.rs`: método ausente não tinha `await` e o import de
  `Player` sobrava, então o arquivo não compilava; corrigido. O seam
  `with_factory` continua sem login (segue servindo aos testes de dispatch).

```text
engine:      cargo test                              ok, 4 passed
engine:      cargo clippy --all-targets -- -D warnings  ok
engine:      cargo fmt --all --check                 falha só em
             engine/src/root.rs:2 (pré-existente, arquivo Windows não tocado)
src-tauri:   cargo test                              ok, 35 passed
src-tauri:   cargo fmt --check                       ok
src-tauri:   cargo clippy --all-targets -- -D warnings  5 diagnósticos
             pré-existentes em src/engine.rs: HELLO_TIMEOUT, REQUEST_TIMEOUT,
             SPAWN_RETRY_DELAY, EngineError::timeout + from_wire e o import
             ProtocolVersion (tudo só usado em cfg(windows))
```

Validado em Mac arm64, rustc 1.99.1 (gates acima). Login real (desafio TIDAL,
janela embutida, conclusão) e primeira saída de áudio NÃO foram validados em
runtime; ficam para a verificação no app com sessão humana.

## Pill única e slider próprio no volume e no progresso (2026-11-06)

Mock canônico: `variante-d-sintese/componentes/player-bar.html` e a barra
dockada de `variante-d-sintese/desktop.html`. O CSS do mock não foi copiado:
o porte usa `<style>` scoped e só token `--tl-*`.

- **Uma variante a menos.** `VARIANTES_TOCADOR` ficou `['completa', 'compacta']`;
  `sobreposta` saiu. Valor antigo gravado em `talune.modo-tocador` cai no
  padrão por `ehVariante`, sem código de migração.
  `PlayerFlutuante` tipa `variante?: 'completa'` e perdeu o ramo
  `[data-variante='sobreposta']`; `PlayerBar` e `App` trocaram o `:is(...)` por
  `[data-variante='completa']`; `Settings` ficou com dois rótulos e texto curto.
- **Compacta alinhada ao mock dockado.** A barra de rodapé manteve
  `border-block-start` e ausência de raio (é a borda da janela) e passou a usar
  `background: color-mix(in oklab, var(--tl-color-surface) 76%,
  var(--tl-color-background))` com `box-shadow: var(--tl-elevation-1)`, que é o
  fundo e a elevação da barra dockada do mock. A pill manteve `--tl-radius-pill`,
  `88%` e `--tl-elevation-3`.
- **`Trilho` (`src/components/player/Trilho.svelte`).** Slider único, fração
  0..1, `role="slider"`, `tabindex`, `aria-valuemin/max/now/valuetext`,
  `aria-describedby` opcional, `data-focus-key` e `aria-disabled` com
  `--tl-opacity-disabled`. Trilho fino em `--tl-space-xs`, fill em
  `--tl-color-accent` sobre `--tl-color-surface-overlay`, polegar de
  `--tl-space-md` com halo de `color-mix()` sobre accent e revelação só em
  `:hover`, `:focus-visible` e `[data-arrastando]`. Transição de opacidade só em
  `prefers-reduced-motion: no-preference`.
- **API do `Trilho`.** Props de leitura (`fracao`, `rotulo`, `valorTexto`,
  `valorAgora`, `valorMaximo`, `foco`, `desabilitado`, `descricao`, `titulo`),
  passos (`passoTecla`, `passoPagina`, `passoRoda`) e callbacks (`aoArrastar`
  obrigatório, `aoSoltar` e `aoCancelar` opcionais). `aoTecla` e `aoRoda`
  sobrescrevem o cálculo padrão para o Volume continuar usando
  `nivelPorTecla`/`nivelPorRoda`; sem eles o `Trilho` usa
  `fracaoPorTecla`/`fracaoPorRoda` de `src/lib/tocador/trilho.ts`.
- **Ponteiro e roda.** Clique pula e arrasta com `setPointerCapture`; a fração
  vem de `fracaoDeClienteX(largura, clientX)` em `trilho.ts`, testado em unit.
  Roda usa listener não passivo (`passive: false`) com `preventDefault`, no
  mesmo padrão que o Volume já tinha. Teclado cobre setas, Home, End,
  PageUp/PageDown; Escape chama `aoCancelar`.
- **Ligações.** `Volume` mantém `volume-erro` com `role="alert"` e passa
  `aoTecla`/`aoRoda`; `Progresso` liga `aoPedir` no arrasto, `aoConfirmar` no
  soltar e `aoCancelar` no Escape, e a conversão fração↔ms continua no
  `Tocador`. Nenhum `input[type=range]` sobrou na barra.
- **Fora desta fatia.** Selo de tier continua `rotulo={null}` no `PlayerBar`;
  `src/lib/tocador/Tocador.svelte.ts`, `src-tauri/**` e o engine não foram
  tocados. jsdom continua fora: os testes de componente leem a fonte, como os
  vizinhos.

```text
npm run check     ok, 0 errors and 0 warnings
npm run test      ok, 28 files, 228 tests
npm run build     ok, 248 modules
npm run lint:css  ok, 28 .svelte
```

## Bloqueios

- **S1 — MSVC.** Não há Visual Studio Build Tools nem Windows SDK nesta
  máquina. O gate Windows roda em GNU com as três condições acima. `tauri build`
  foi executado em GNU (Task 4: MSI + NSIS gerados, WiX/NSIS baixados pelo
  bundler). A troca para MSVC segue pendente de decisão do dono.
- **Hash em aparelho.** A navegação por hash não foi medida em WebView de
  Android, iOS ou TV. O S8 continua sendo o spike de foco e tecla voltar.
- **MSRV e auditoria.** `npm audit` reporta 2 vulnerabilidades low em
  dependência transitiva; não foram triadas.

## Pendências

0. Planejado (sem implementação), decisão do dono em 2026-11-11: Coleção
   vira superfície de escuta e de gestão. Mapa em
   `../docs/specs/2026-11-11-mapa-gestao-biblioteca.md`; specs
   `2026-11-11-recentes-tocavel.md` (tocar e embaralhar por cartão),
   `2026-11-11-gestao-da-colecao.md` (filtros, seleção múltipla, remoção em
   massa, desfazer) e `2026-11-11-uxui-da-biblioteca.md` (hierarquia, estados,
   acessibilidade). Depende da wire 1.24: escopo em `play`/`queue.shuffle`,
   `queue.append`, `sort` em `library.recentAlbums` e `kind` em `search`.
   Substitui os grupos G2 e G3 de `2026-11-11-escopo-do-shuffle.md` §9.
1. Fase 4: preencher as sete telas em fatias. Auth (L3+L4) concluída; seguem
   home, busca, biblioteca, detalhe, fila e settings.
2. Commitar `Geist` e `Geist Mono` no `talune-design` e importar o `@font-face`
   correspondente. Hoje `--tl-font-body` cai em `sans-serif`.
3. Decidir no `talune-design` o token nativo em `oklch()` sem fallback e o tema
   claro, se o produto tiver tema claro.
4. Trocar os ícones placeholder pelos assets do `talune-design`.
5. Revisar a CSP quando a UI passar a carregar capa por `blob:` ou
   `tauri::ipc::Response`.
6. Empacotamento com assinatura, updater e deep link; fiação do shell ao
   caminho instalado do sidecar.
7. Pedir ao `talune-design` sintaxe de intervalo no `fonts.css` gerado.
8. Pedir ao `talune-design` um token de texto perigoso com contraste AA sobre
   `--tl-color-surface-overlay`; hoje `--tl-color-danger` mede 4.30:1 e o item
   de menu perigoso não pode perder o sinal de perigo.
9. Menu de ações da barra (foco `tocador-acoes`): hoje é um `BotaoIcone`
   desabilitado com motivo. Quando chegar, usar o padrão Popover API sobre o
   `MenuContexto` existente; favoritar sai do stub junto com o contrato novo.

## Pill única + play da biblioteca (2026-11-06)

- Variante `sobreposta` removida: `VARIANTES_TOCADOR` passa a
  `['completa','compacta']`; valor gravado antigo cai no padrão `completa`
  por `ehVariante`, sem migração. `PlayerFlutuante`, `PlayerBar`, `Settings`
  e testes atualizados; `compacta` (rodapé) mantida e conferida contra o
  mock dockado.
- Capa da faixa: `border-radius` `sm` → `md` (0.5rem do mock).
- Botão de coração (`favoritar`, desabilitado) vira play da biblioteca:
  `Tocador.tocarBibliotecaEmbaralhada()` busca `library_list`, embaralha
  (Fisher-Yates em `lib/tocador/embaralhar.ts`), `queue_set(ids, 0)` e
  `play()`; biblioteca vazia mostra erro, botão trava durante a busca.
  Foco `tocador-biblioteca`.
- Selo de qualidade continua apagado (`rotulo={null}`): tier depende de
  campo tipado do core, ainda ausente.
- Rodapé full-bleed como o mock (`home-desktop-deslogado`): `.casca`
  vira 2 linhas (conteúdo + reprodutor), `.reprodutor` em
  `grid-column: 1/-1` na linha 2 e trilho só na linha 1; pill continua
  flutuando sem competir com o trilho.
- Reprodutor trocou `<footer>` por `<section aria-label>`: footer é
  landmark de contato/copyright, player é região; diverge do mock de
  propósito (skill semantic-html, landmarks-first).
- Semântica de player (skills semantic-html + accessibility): tempos do
  progresso viram `<time datetime="PT…">` (`duracaoISO` em
  `lib/tocador/tempo.ts`); troca de faixa anuncia via
  `aria-live="polite"` em `FaixaAtual`; sliders já tinham `role`,
  valores, teclado e foco; ícones seguem `aria-hidden`; erros seguem
  `role="alert"`. HTML não tem tag nem role de player — a semântica
  se monta com região + sliders + botões nomeados + tempos.
- Shell travado em `100dvb` sem rolagem de página: trilho, `main` e
  futuras regiões rolam por conta própria (`overscroll-behavior:
  contain`); barra de navegação em fluxo acima do `main`, sempre
  visível durante a rolagem.
- Rail sem rolagem fantasma: `aside.trilho` preenche a célula (`100%`, sem
  `sticky`, sem `overflow` próprio) e só `nav.navegacao` rola
  (`flex: 1`, `min-block-size: 0`); cabeçalho em cima e ajustes (`ul.rodape`
  com `margin-block-start: auto`) embaixo, sempre visíveis.
- Revisão pelas skills (`talune-css`, `modern-css`, `web-design-guidelines`,
  `web-perf`; `tauri-development` fora do stack): região vira
  `.coluna-trilho`; alvo de toque do `Trilho` com 28px sem mudar o
  visual (padding + margem negativa sobre token); `scroll-padding` no
  `main` para o rodapé sticky não cobrir foco; `scrollbar-gutter: stable`
  no `main` e na navegação.

## Task 14 — barra e rail fiéis aos mocks (2026-11-06)

Branch `fix/TAURI-SVELTE-barra-mocks`. Mocks de `labs/UI-MOCKS/variante-d-sintese`
como referência de estrutura; nada de CSS copiado, só token.

- Player oficial é a barra: `PADRAO` em `lib/ipc/modoTocador.svelte.ts` passa a
  `compacta`. Valor gravado continua vencendo; a pill só aparece com
  `completa` no armazenamento.
- `PlayerBar.svelte`: três zonas do mock, um único play grande no centro. O play
  da biblioteca perde `destaque` e passa a `icon-button` no slot do coração,
  mantendo `Tocador.tocarBibliotecaEmbaralhada`.
- Repetição fiada de ponta a ponta. `repeat.set` já existia no protocolo
  (fixtures em `protocol/fixtures/requests/repeat.set.json`), no
  despacho do core (`talune-engine-dispatch/src/lib.rs:147`) e no player
  (`Command::SetRepeat`). Faltava no shell: `commands::repeat_set` foi escrito
  e a capability `allow-repeat-set` registrada. No cliente, `repeatSet`,
  `Tocador.alternarRepeticao`, ciclo `Off → All → One` em
  `lib/tocador/repeticao.ts` e `aria-pressed` no botão.
- Selo de qualidade: `quality_label` já chegava; `quality_tier` também existe no
  `status` do protocolo (`StatusSnapshot`) e o core o preenche (`lossy`,
  `lossless`, `hi_res`), mas o DTO do shell o descartava. Agora atravessa
  `QueueStatus` e pinta as variantes do mock com `--tl-color-quality-*`
  (`SeloQualidade.svelte`).
- `Sidebar.svelte` sem accordion: `<details>`/`<summary>` saem, o grupo vira
  heading + lista, como `rail.html`. Teclado (`ArrowUp`/`ArrowDown`/`Home`/
  `End`), `aria-current` e modo recolhido continuam.
- Corrigido de passagem: `commands::exclusive_set` havia sido apagado do
  `mod.rs` enquanto continuava registrado em `lib.rs`/`COMMANDS`/capability — o
  shell não compilava.

| Função | Estado | Onde |
| --- | --- | --- |
| `Tocador.tocarBibliotecaEmbaralhada` | fiada, agora em `icon-button` | `lib/tocador/Tocador.svelte.ts:172`, `components/player/PlayerBar.svelte:45` |
| `Tocador.alternarRepeticao` + `repeat.set` | fiada | `lib/tocador/Tocador.svelte.ts:204`, `lib/tocador/repeticao.ts:7`, `src-tauri/src/commands/mod.rs:753` |
| Selo `qualityLabel` + `qualityTier` | fiada | `components/player/SeloQualidade.svelte`, `src-tauri/src/engine.rs:150` |
| Letra | stub com motivo | `components/player/PlayerBar.svelte:81` |
| Fila | stub com motivo | `components/player/PlayerBar.svelte:89` |
| Dispositivo | stub com motivo | `components/player/PlayerBar.svelte:97` |
| Bit-perfect | não renderizado: o shell descarta `bit_perfect` | `docs/specs/2026-11-06-barra-pendencias.md` §4 |
| Rail sem accordion | fiada | `components/Sidebar.svelte:104` |
| Contadores e playlists do rail | stub (sem `library.stats` no shell) | `components/Sidebar.svelte:106` |

```text
npm run check      ok, 0 errors and 0 warnings
npm run test       ok, 33 files, 260 tests
npm run lint:css   ok, CSS de componentes ok (28 .svelte)
cargo fmt -p talune-client --check   ok
cargo check --all-targets           ok (5 warnings pré-existentes de código só-Windows)
cargo test                          ok, 35 tests
```

`cargo fmt --all --check` segue vermelho em `engine/src/root.rs` por diferença
pré-existente de rustfmt, fora deste escopo. `npm run tauri dev` não foi
executado: validação por gate, sem runtime.

Pendências de core/contrato em `docs/specs/2026-11-06-barra-pendencias.md`.

## Zona TIDAL + play na Biblioteca (2026-11-06)

Branch `fix/TAURI-SVELTE-barra-mocks`. Revisão do lote Task 14 por decisão do
dono: a zona da faixa segue a referência visual do TIDAL.

- Coração volta como `favorito` (`BotaoIcone` comum, sem estado inventado):
  desabilitado com motivo honesto ("Favoritar chega com o contrato novo").
- Botão "Mais ações" novo com o glifo `reticencias` (`Ellipsis` do Lucide em
  `Icone.svelte`), foco `tocador-acoes`, desabilitado ("Menu de ações ainda
  não existe").
- Play da biblioteca sai da barra: vira a ação primária da rota Biblioteca
  ("Embaralhar e tocar", `Tocador.tocarBibliotecaEmbaralhada`, com trava e
  erro em `role="alert"`); o resto da tela segue placeholder, sem lista
  inventada. `Tocador` e seus testes não mudam de comportamento, só de
  chamador (`Library.svelte` em vez de `PlayerBar.svelte`).
- Zona mantém duas colunas no grid; coração + reticências dividem um grupo
  interno com `gap` de ações (`--tl-space-xs`). Um único play com `destaque`
  no centro (só em `Controles.svelte`).
- Títulos do rail conferidos contra `.rail-heading` do mock (`fs-label`,
  uppercase, tracking `0.12em`): `.titulo-grupo` já iguala via tokens, sem
  divergência. "Suas playlists" continua sem contrato e sem dado, então não
  é desenhada.
- Mantido do lote: `repeat.set` fiado, selo por tier, rail sem accordion,
  padrão `compacta`, selo apagado sem dado, stubs e docs de core.

## Lista, fila e filtros comuns (2026-11-06)

Branch `feat/client-linha-fila-filtros`, a partir de `origin/develop`. Três
componentes novos em `src/components/comum/`, sem tocar em `src-tauri/`,
`engine/` nem nos componentes comuns que já existiam.

- `LinhaFaixa.svelte`: `numero`, `titulo`, `artista`, `duracaoMs`, `tocando`,
  `aoTocar`, `aoAbrirMenu` e `id`. A linha é um botão que toca com o `id`; as
  reticências são um botão próprio, criado só quando `aoAbrirMenu` existe (R5).
  `formatarNumero` preenche a posição com dois dígitos e `formatarDuracao`
  formata `m:ss`; os dois devolvem `null` para ausente, zero, negativo ou NaN,
  então o campo sai do DOM em vez de virar placeholder. `aria-current` e
  `data-tocando` só aparecem quando `tocando` é verdadeiro. O número entra
  `aria-hidden`, então o nome acessível do botão é título, artista e duração.
- `FilaPainel.svelte`: cabeçalho com `titulo`; a contagem (`rotuloTotal`: `1
  faixa`, `N faixas`) só nasce com `total` numérico; `origem` só com texto. A
  lista numera pela posição (`item.numero ?? índice + 1`) e passa `tocando` para
  a faixa igual a `faixaAtualId`. `itens: []` renderiza o `Vazio` comum, sem
  lista vazia e sem contagem inventada.
- `Filtros.svelte`: chips com `aria-pressed` e clique por `id`; o menu de ordem
  é um `<select>` nativo, criado só com `ordenacoes` não vazia **e** `aoOrdenar`
  (R5). `ordemAtual` que não existe na lista não seleciona nada.
- Testes: 25 novos em três arquivos co-localizados, por `svelte/server` para
  markup e omissões, e por funções puras exportadas no `<script module>`
  (`formatarNumero`, `formatarDuracao`, `rotuloTotal`) para o que o SSR não
  executa. Tripwire de fonte cobre as ligações `aoTocar`, `aoAbrirMenu`,
  `aoAlternar` e `aoOrdenar`, o `aria-pressed` e a ausência de `{@html}`.
- CSS só com token: `--tl-size-track-row`, `--tl-size-list-row-mobile`,
  `--tl-size-queue-header`, `--tl-size-control-height-*`,
  `--tl-size-player-action`, `--tl-size-hairline`; `color-mix(in oklab, …)`
  sobre token no chip ativo e no fundo do painel, `calc()` sobre espaço no
  recuo do anel de foco. Sem `px`/`rem`/`em`/hex, sem `@scope`, sem `:global`,
  com `display` de dois valores e transição só em
  `prefers-reduced-motion: no-preference`.

Fora desta fatia: capa na linha, equalizador da faixa atual, menu de contexto
real da fila (as reticências só existem quando o chamador passa o callback),
contagem de origens e sementes, contagem de filtros ativos e ligação dos três
componentes nas rotas.

```text
npm run check     ok, 0 errors and 0 warnings
npm run test      ok, 39 files, 297 tests (25 novos)
npm run build     ok, 254 modules
npm run lint:css  ok, 31 .svelte
```
## Selo, folha de embaralhar e rail com dados opcionais (2026-11-06)

Branch `feat/client-selo-embaralhar-rail`. Composições que já existiam em
`SeloQualidade` e `FolhaEmbaralhar` foram fechadas contra as regras de camada
(ADR 0005) e ganharam teste próprio. Mocks de
`labs/TAURI-SVELTE-LABS/UI-MOCKS/variante-d-sintese` serviram de referência de
estrutura; nenhum CSS foi copiado, só token.

- `SeloQualidade.svelte`: `rotulo: string | null` é a única fonte do texto, e
  `tier` é opcional. Rótulo nulo ou vazio não monta `<span>` nenhum, então o
  selo não ocupa espaço na barra (R8: campo ausente não vira selo). `tier` fora
  de `lossy`, `lossless` e `hi_res` cai na camada neutra, sem `data-tier`, em vez
  de inventar cor para valor que o core não mandou. A pílula é token puro:
  `--tl-color-quality-*` por `data-tier`, tint e borda por `color-mix(in oklab)`,
  sem hex, `rgb()` ou `oklch()` autoral.
- `FolhaEmbaralhar.svelte`: `aberta`, `escopos`, `escopoAtual`, `semente`,
  `aoEscolher` e `aoFechar`. Fechada, não monta diálogo. Aberta, usa o `Dialogo`
  comum com `tomConfirmar="primario"` (embaralhar não destrói nada) e recebe o
  conteúdo pelo snippet `children` — a extensão do `Dialogo` é aditiva e sem
  mudança de comportamento para os outros chamadores. `semente` só aparece
  quando presente e não vazia, como texto (sem `{@html}`); ausente, a linha não
  existe. Escape e Cancelar chegam pelo `cancel` nativo do `<dialog>`, que o
  `Dialogo` já trata e devolve foco.
- O grupo de escopos é `role="radiogroup"` com `role="radio"` e `aria-checked`,
  fiel ao mock. Faltava o teclado: foi acrescentado `indicePorTecla` (puro, no
  `<script module>`) mais `moverSelecao`, no mesmo padrão de `moverFoco` do
  rail — setas para os dois lados com volta no fim, `Home`/`End` nos extremos,
  tecla que não move seleção não é consumida. `tabindex` é roving: só o escopo
  marcado entra na ordem de tabulação.
- `Sidebar.svelte`: coleção e playlists só nascem de props novas e opcionais
  (`itensColecao`, `playlists`); sem elas o rail é o de sempre. Contagem só é
  desenhada com número finito, inclusive zero; `null`, ausente ou `NaN` não
  deixam contador órfão. Item com `requiresSession` some deslogado e a seção
  troca por um convite `Entrar` em `#/auth`, em vez de listar dado que não
  existe. As regras ficam em `itemVisivel`, `precisaEntrar` e `contagemVisivel`,
  testadas diretamente.

O dado continua sem vir do shell: `library.stats` existe no despacho do core e
não há comando nem DTO no cliente. As props são o contrato de entrada; enquanto
ninguém as passar, o rail segue só com a Biblioteca, como em `docs/route.md` §3.

```text
npm run check      ok, 0 errors and 0 warnings
npm run test       ok, 40 files, 333 tests
npm run build      ok, dist/ 42.29 kB CSS + 124.19 kB JS
npm run lint:css   ok, CSS de componentes ok (32 .svelte)
```

`npx @sveltejs/mcp svelte-autofixer` nos três componentes: `issues: []` e
`suggestions: []` em `SeloQualidade` e `FolhaEmbaralhar`; em `Sidebar` sobraram
três sugestões pré-existentes (dois `$effect` que só registram listener e o
`bind:this` do container de navegação), fora do escopo desta branch.

 (feat(client): add shuffle sheet and rail data)
## Cartão, trilho e herói de continuar (2026-11-06)

Branch `feat/client-cartao-trilho-hero`. Três componentes comuns de catálogo,
portados de `card-album.html`, `trilho-cartoes.html` e `hero-continuar.html` sem
copiar o markup de demonstração.

- `Cartao.svelte`: capa quadrada, arredondada só em `artist`; título e subtítulo
  só aparecem quando existem (R8); selo de qualidade só com valor; play no hover
  e no foco só quando `aoTocar` chega. Capa sem arte fica na moldura neutra, com
  `imagemId` em `data-imagem-id` e sem inventar URL. Nada de `{@html}`.
- `Trilho.svelte`: cabeçalho com título e subtítulo opcional, ver-tudo só com
  callback, fileira com snap inline e `Cartao` por item. Lista vazia não desenha
  seção. Snippet `cartao` projetável, com o cartão padrão como fallback.
- `HeroContinuar.svelte`: chamada, título, subtítulo e meta opcionais; barra de
  progresso só quando os dois tempos são válidos e a duração é maior que zero,
  com `aria-valuetext` em `m:ss`; ação primária e secundária pelo `Botao` comum.
- Play oculto não intercepta o clique do cartão (`pointer-events` só volta no
  hover, no foco e em `hover: none`). Título do cartão usa `2lh` como limite de
  duas linhas, sem calcular com token de tipo.
- Testes co-localizados: 11 de `Cartao`, 8 de `Trilho` e 11 de `HeroContinuar`,
  cobrindo omissão de campo, callback ausente, escape de texto e CSS por token.
- Gate: `npm run check`, `npm run test` (302 testes), `npm run build` e
  `npm run lint:css` (31 `.svelte`) verdes; `svelte-autofixer` sem achado nos
  três arquivos.

## Home de vitrine: herói, trilhos e convite (2026-11-06)

Branch `feat/client-cartao-trilho-hero`. Escopo: `src/routes/Home.svelte`,
`src/routes/Home.test.ts` e este status. Nenhum componente comum, nenhum
`src-tauri`, nenhum outro repo.

- `Home.svelte` monta a vitrine sobre `HeroContinuar`, `Trilho` e `Cartao`, sem
  recrear nada deles e sem chamar `commands`/`invoke`.
- Logada (`sessaoAuth.logada`): `HeroContinuar` com título, subtítulo e meta
  fictícios e **sem** `posicaoMs`/`duracaoMs` — logo, sem barra de progresso —
  mais dois trilhos de quatro cartões: artistas populares e álbuns em destaque.
- Deslogada: o herói vira um convite (`article.convite`) e não simula conteúdo
  de sessão; resta um trilho mais o bloco `Entrar com TIDAL` em `href="#/auth"`.
  O caminho de `requires_session` é convite, nunca dado inventado como real.
- Dados são locais, fictícios e marcados na tela: `p.vitrine` com
  `data-vitrine="true"` e `role="note"`. Nenhum id de catálogo real, nenhum
  campo do protocolo, nenhuma chamada ao engine.
- Abrir herói e cartões leva a `#/detail/<id>`, rota placeholder que declara não
  ter carregado entidade; o play do cartão não é desenhado, porque não há
  reprodução real na vitrine.
- `Home.test.ts` co-localizado, 9 testes: herói logado sem barra, dois trilhos
  com oito cartões, ausência de convite logada, convite e um trilho deslogada,
  bloco TIDAL, marca de vitrine e tripwires de componente e de ausência de HTML
  cru.
- Gate: `npm run check` 0 erros e 0 avisos, `npm run test` 311 testes em 40
  arquivos, `npm run build` ok, `npm run lint:css` limpo (31 `.svelte`);
  `svelte-autofixer` sem achado em `Home.svelte`.

## Home sobre o core (2026-11-06)

Branch `feat/client-cartao-trilho-hero`. A vitrine fictícia sai; a Home passa a
consumir `catalog.home` pelo shell.

- Shell: `commands::catalog_home(limit?, country?, locale?)` é intenção 1:1 com
  o método do wire. `catalog_home_params` monta `{}` e só acrescenta `limit`,
  `country` e `locale` quando chegam preenchidos; `limit` fora de `1..=100`
  devolve `catalog_limit` não retentável em vez de recortar o valor. Região vem
  do navegador, sem geolocalização por IP.
- DTO `CatalogHomePage` espelha `CatalogPage` sem fork: seções com `id`, `kind`,
  `title`, `subtitle`, `layout`, `items`, `next_cursor` e `requires_session`;
  itens com `type`, `id`, `title`, `subtitle`, `image_id` e `quality`; além de
  `audience`, `country`, `locale` e o template público de capa em `images`.
  Nenhum campo de token, `device_code` ou URL assinada.
- Mapeamento: o wire é desserializado em `talune_protocol::payloads::CatalogPage`
  e projetado no DTO. Página sem `sections` ou item sem `title` vira
  `engine_protocol`, não default silencioso.
- Fake: `TALUNE_FAKE=1` devolve a forma guest do fixture do protocolo (três
  seções públicas mais a seção travada), com ids `fake-*` marcando o dado
  fictício.
- Fronteira: `catalog_home` entrou em `src-tauri/commands.rs`, na capability
  `allow-catalog-home` e no `generate_handler`; o teste de capability em
  `src-tauri/src/lib.rs` cobre a tríade.
- IPC: `catalogHome({ limit?, country?, locale? })` tipado sobre
  `CatalogHomePage`; o tripwire de `src/lib/ipc/boundary.test.ts` ganhou o DTO e
  o payload do wrapper, e segue proibindo URL assinada.
- Tela: `Home.svelte` monta só com `HeroContinuar`, `Trilho`, `Cartao` e `Vazio`.
  Logada usa a primeira seção com itens como herói, e só quando a página diz
  `audience: user` — página de visitante não vira "Continuar ouvindo"
  inventado. Sem posição nem duração no contrato, o herói não desenha barra de
  progresso (R8). Deslogada mostra os trilhos públicos e transforma a seção
  `requires_session` em convite para `#/auth`; item de seção travada nunca é
  desenhado para visitante. Seção travada vazia desaparece para quem tem sessão.
- Estados: esqueleto neutro com `role="status"` e blocos `aria-hidden` (a guia
  de progresso desaconselha `aria-busy` em `div` sem rótulo); falha em `Vazio`
  tom erro dentro de `role="alert"` com "Tentar de novo"; página sem seções em
  `Vazio` neutro.
- Região: `derivarRegiao(navigator.language)` traduz `pt-BR` em
  `country: "BR"` e `locale: "pt-BR"`; idioma sem subtag não inventa país.
- "Ver tudo" só aparece quando a seção traz `next_cursor` e leva à rota de
  busca. `catalog.more` segue fora desta fatia, então o botão nunca pagina de
  fato.
- Testes: 8 novos de shell em `src-tauri/src/engine.rs` (mapeamento das duas
  fixtures, DTO sem segredo, erro de protocolo, params, fake), 3 do wrapper de
  `catalog.home` em `boundary.test.ts` e 16 em `src/routes/Home.test.ts`
  (deslogada, travada, logada, carregando, falha, vazia, `next_cursor`,
  região e tripwires).

```text
npm run check        ok, 0 errors and 0 warnings
npm run test         ok, 40 files, 322 tests
npm run build        ok
npm run lint:css     ok, CSS de componentes ok (31 .svelte)
cargo fmt --all --check              ok
cargo clippy --all-targets -- -D warnings   ok
cargo test                           ok, 43 passed, 1 ignored
```

`svelte-autofixer` em `Home.svelte`: 0 problemas, 1 sugestão (função com estado
chamada dentro de `$effect`); a chamada é a busca no core, que `$derived` não
cobre. `docs/route.md` ainda descreve a Home como placeholder e pede atualização
fora desta fatia.

## Capas do catálogo e rolagem na borda (2026-11-06)

Branch `feat/client-cartao-trilho-hero`. Escopo: `src/lib/ipc/capas.ts`,
`Cartao.svelte`, `HeroContinuar.svelte`, `Home.svelte`, `App.svelte`, testes
co-localizados e este status. Nenhum `src-tauri`, nenhum outro repo.

- `src/lib/ipc/capas.ts`: `urlDaCapa(template, imagemId, tamanho)` troca `{id}`
  e `{size}` no template público de capa, escolhe o menor `sizes[]` que cobre o
  pedido e cai no maior quando o pedido passa da lista. Devolve `null` sem
  template, sem id, com id vazio ou com `://`, com template sem `{id}` e com
  `{size}` sobre lista vazia. Espelha `ImageTemplate::url_for` do protocolo, sem
  fork de tipo e sem `{@html}`.
- `Cartao.svelte`: ganha `images?: CatalogImageTemplate | null` e pede 320 px;
  com URL válida desenha `<img src alt="" loading="lazy">` dentro da `.capa`,
  que segue `aria-hidden` e quadrada por `aspect-ratio`, com `object-fit: cover`.
  Sem URL, o ícone neutro continua no lugar.
- `HeroContinuar.svelte`: ganha `imagemId?` e `images?` e pede 640 px; com capa
  o herói vira duas colunas (arte e corpo) por `:has(> .capa)`, e sem capa segue
  em coluna única. A imagem do herói fica acima da dobra e por isso não leva
  `loading="lazy"`; só a do cartão, fora da dobra inicial, é adiada. O corpo
  agrupa chamada, título, subtítulo, meta, progresso e ações, sem mudar a
  omissão por campo.
- `Home.svelte`: passa `images={pagina?.images ?? null}` ao herói e aos cartões.
  O template chega aos cartões pelo snippet `cartao` que o `Trilho` já expõe,
  porque `Trilho.svelte` está fora do escopo desta fatia; levar o template para
  dentro do `Trilho` remove a duplicação na próxima fatia.
- Rolagem: `main` no `App.svelte` fica com `max-inline-size: none` e sem
  `margin-inline: auto`, mantendo `padding`, `scrollbar-gutter: stable` e
  `scroll-padding-block-end`. A barra volta para o canto direito do conteúdo. O
  limite de leitura (`--tl-size-content-max`) desce para `.rota` da `Home`, que
  centraliza o próprio conteúdo com `margin-inline: auto`.
- Testes: 13 de `urlDaCapa`, 6 novos de `Cartao`, 2 de `HeroContinuar`, 2 de
  `Home` (limite de leitura e template no herói e nos cartões) e 2 de `App`
  (largura do `main` e calha da barra).

```text
npm run check        ok, 0 errors and 0 warnings
npm run test         ok, 41 files, 339 tests
npm run build        ok
npm run lint:css     ok, CSS de componentes ok (31 .svelte)
```

`svelte-autofixer` sem problema nos quatro `.svelte`; restam as sugestões já
conhecidas de função chamada dentro de `$effect` em `Home.svelte` (busca no
core) e em `App.svelte` (listener de foco).

## Pendências do dono

1. Segredo em `argv` no Keychain-CLI (`security add-generic-password -w`):
   decidir se mantém ou migra para `audio/apple/secret`.
2. Licença `symphonia` (MPL-2.0) + `rusty_aac` no release macOS: confirmar se
   entra na exceção auditada ou exige alternativa antes do release.
3. Decisão `OnceLock`-vs-`manage`: a spec previa `manage` + `State`; o código
   usa `OnceLock<Arc<MacEngine>>` no `setup`. Registrar a decisão.

## Janela personalizada (2026-11-06)

Branch `feat/TAURI-SVELTE-janela-personalizada`, a partir de `develop`. Spec em
`docs/specs/2026-11-06-janela-personalizada.md`. Validação de gate, sem
`npm run tauri dev`.

- **Detecção de sistema.** `ClientInfo` ganha `plataforma` com
  `std::env::consts::OS`, sem segredo e sem engine. `plugin-os` foi recusado:
  exigiria plugin, permissão nova e uma segunda fonte de verdade para um dado
  que o shell já tem em tempo de compilação. `plataforma.svelte.ts` normaliza
  para `macos | windows | linux | outro` e cai em `outro` em qualquer falha.
- **Montagem.** `main.ts` exporta `plataforma.carregar().then(() => mount(...))`,
  promise encadeada sem top-level await (alvo `safari13`/`chrome105`).
- **`set_decorations` confirmado.** `WebviewWindow::set_decorations(bool)` existe
  em `tauri 2.12.5` (`src/webview/webview_window.rs:2110`). O `setup` virou
  único e incondicional, com `#[cfg(windows)]` desligando a decoração em
  `app.get_webview_window("main")` (`use tauri::Manager` no bloco), `#[cfg(macos)]`
  mantendo `install_mac_engine` e `let _ = app;` para o Linux não acusar
  `unused_variables` com `-D warnings`. `decorations` continua padrão no
  `tauri.conf.json`: `decorations: false` no conf apagaria o frame em todas as
  plataformas.
- **macOS nativo.** `titleBarStyle: "Overlay"` e `hiddenTitle: true` na janela
  `main`. A chave só tem efeito no macOS; em Windows e Linux é ignorada.
  `data-janela={macos ? 'nativa' : 'custom'}` na casca e `BarraTitulo` só fora
  do macOS.
- **Barra de título.** `BarraTitulo` em grade `auto minmax(0, 1fr) auto`
  (`grid-column: 1 / -1`, `grid-row: 1`): hamburger Lucide `menu` + "Talune",
  `div.arrasto` vazia com `data-tauri-drag-region` e `BotoesJanela`. Menu nativo
  ancorado no `getBoundingClientRect()` do botão, com `LogicalPosition`, e o
  menu anterior fechado antes de abrir o próximo para não vazar handle Rust.
  `BotoesJanela` lê o maximizado no `onMount` e em `onResized`, com
  `aria-label` alternando entre Maximizar e Restaurar.
- **Menu.** `menuApp.ts` puro com quatro seções (Sessão, Ir para, Reprodução,
  Ver), sem About/Quit; `menu.ts` é a ponte para `Menu`/`Submenu`/`MenuItem`/
  `CheckMenuItem`. Transporte desabilitado sem faixa, rótulo alterna com
  `tocando`, e o item da barra lateral troca rótulo e `marcado` com o estado.
  Ações ligadas em `getTocador()` (contexto), `sessaoAuth` (com `auth_logout`
  aplicado, sem estado local otimista), `barraLateral` e `pedirNavegacao`.
- **Navegação.** `EVENTO_IR_PARA = 'talune:ir-para'` com `CustomEvent`; `App`
  escuta em `$effect` e chama `push(rota)` do `svelte-spa-router`.
- **Barra lateral.** `barraLateral.svelte.ts` vira a única fonte do recolhido.
  Fora do macOS: marca à esquerda, toggle à direita (`space-between`); no
  recolhido, marca em cima e toggle embaixo, sempre visíveis (sem o
  `display: none` que sumia com o logo, sem crossfade que lia como sumiço).
  No macOS o toggle fica AO LADO dos semáforos nos dois estados
  (`padding-inline-start` + `margin-block-start` negativa, sem `absolute`);
  para caber sem sobrepor o clique nativo, o trilho recolhido alarga no mac
  (`rail-collapsed` + folga dos semáforos). Posição idêntica expandido e
  recolhido: só o glifo gira.
- **Um glifo, girado.** O toggle renderiza sempre `recolher`
  (`ArrowLeftToLine`) e vira `>|` por `rotate: 180deg` quando recolhido, em vez
  de trocar por `expandir`. O `expandir` saiu do `Icone` (tipo, import e mapa):
  o giro cobre o segundo ícone. `aria-label`/`title` continuam alternando entre
  Recolher e Expandir, então o leitor de tela recebe a mudança enquanto o olho
  vê o giro. A `transition: rotate` mora dentro do
  `prefers-reduced-motion: no-preference` que já existia; com movimento reduzido
  a virada é por corte. Sem `padding-block-start` extra no recolhido: o
  toggle não desce.
- **Capabilities.** `capabilities/window.json` nasce separada com apenas
  `core:window:default`, `allow-close`, `allow-minimize`,
  `allow-toggle-maximize`, `allow-start-dragging`, `core:menu:default` e
  `core:event:default`. `main.json` não foi tocada: o teste
  `capability_grants_exactly_the_declared_commands` continua exigindo exatamente
  a lista de comandos. `window_capability_grants_only_core_permissions` novo
  recusa permissão fora de `core:` nesse arquivo.
- **Testes.** `menuApp.test.ts` (5 casos: seções sem About/Quit, habilitado por
  estado de sessão, rotas existentes em `routes`, transporte sem faixa e rótulo,
  barra lateral marcada e rótulo), `plataforma.test.ts` (3 casos: estado inicial,
  os três SO, fallback) e dois casos em `App.test.ts` (titlebar ausente no macOS
  e presente no resto; exatamente uma `data-tauri-drag-region`, sem filho
  interativo). No Rust, `client_info_reports_the_host_platform`.
- **Refinos pós-revisão:** padding da barra também arrasta (região no `nav` e
  nos grupos, botões e campo intactos pela doc do Tauri); toggle do rail
  cravado na coluna do meio (sem deslocamento lateral por estado) e rail
  recolhido sem `border-inline-end`.

```text
npm run check                              ok, 0 errors and 0 warnings
npm run test                               ok, 38 files, 300 tests
npm run lint:css                           ok, CSS de componentes ok (31 .svelte)
npx stylelint "src/styles/*.css"           ok, sem saída
npm run build                              ok, 285 modules
cargo fmt --all --check                    ok, sem saída
cargo clippy --all-targets -- -D warnings  falha pré-existente: 5 diagnósticos
                                           em src/engine.rs (ProtocolVersion,
                                           HELLO_TIMEOUT, REQUEST_TIMEOUT,
                                           SPAWN_RETRY_DELAY, timeout/from_wire),
                                           todos só-Windows. Reproduzido igual
                                           com `git stash -u`, árvore sem este
                                           diff.
cargo test                                 ok, 37 passed
```

Pendente de runtime: cliques reais nos controles de janela em Windows,
semáforos do macOS com `Overlay`, About/Quit no menu e Snap Layouts (o botão
maximizar é HTML e não responde a `HTMAXBUTTON`).

Duas pendências de decisão ficam registradas: Linux e `outro` desenham
`BarraTitulo` mas seguem com a decoração nativa, porque o
`set_decorations(false)` está sob `#[cfg(windows)]` como pedido nesta fatia; e
Snap Layouts do Windows exige `WM_NCHITTEST`, já que o botão maximizar é HTML.

### Correções da revisão visual (2026-11-06)

Os prints do dono (macOS, janela com semáforos, pill Música) mostraram três
coisas. O que cada uma era de fato:

- **Toggle à direita do cabeçalho no macOS.** O print mostrava o `|←` colado na
  borda direita do rail. A regra atual já está correta (`.cabecalho` sem
  `justify-content`, `.trilho[data-so='macos'] .cabecalho` com
  `padding-inline-start`); o que rodava era bundle antigo. `dist/assets/*.css`
  (build de `vite build` anterior) ainda trazia
  `.cabecalho{justify-content:end}`. Nada de CSS mudou: entrou teste de
  regressão em `Sidebar.test.ts` (cabeçalho sem `justify-content: end`, macOS
  com `padding-inline-start` e sem `justify-content`).
- **Titlebar do Windows com texto.** `BarraTitulo` desenhava hamburger +
  "Talune". Agora desenha hamburger + `Simbolo` (o `path` do rail, recuperado
  de `develop:src/components/Sidebar.svelte`), sem texto, e o `Sidebar` voltou a
  ter o cabeçalho completo fora do macOS: marca linkando `#/` à esquerda e
  toggle à direita, com a troca por `:hover`/`:focus-within` na rail recolhida.
  A marca virou componente (`src/components/Simbolo.svelte`) para não duplicar
  o `path` em dois arquivos.
- **Titlebar no navegador.** `clientInfo()` falhava em `localhost:1420`,
  `sistema` caía em `outro` e a casca desenhava a barra de título com botões
  mortos. `plataforma` agora expõe `emTauri`, verdadeiro só no caminho em que
  `client_info` respondeu; `App.svelte` só desenha `BarraTitulo` e
  `data-janela="custom"` com `emTauri && sistema !== 'macos'`.
- **Toggle ao lado da luz verde, não embaixo.** Recuo lateral enxugado e
  `margin-block-start` negativa no cabeçalho (sem `absolute`: mantém o fluxo)
  para centralizar o toggle na faixa dos semáforos; recolhido mantém a folga
  no topo. Valor aproximado — a geometria exata varia por versão do macOS.

Gates desta rodada:

```
npm run check     ok, 0 errors and 0 warnings
npm run test      ok, 38 files, 292 tests
npm run lint:css  ok, CSS de componentes ok (31 .svelte)
```

Continua pendente de runtime real: posição do toggle e semáforos numa janela
Tauri no macOS, e a titlebar com marca + controles no Windows.

## Janela personalizada: toggle, rail e barra de título (2026-11-06)

- **Toggle sem giro.** `expandir` (`ArrowRightToLine`) voltou ao `Icone`. O
  toggle mostra `recolher` expandido e `expandir` recolhido, nos dois sistemas.
  O `rotate: 180deg` e a transição saíram. Substitui a decisão "Um glifo,
  girado" acima.
- **Rail recolhido no macOS.** Toggle e cada item têm 42px
  (`--alvo-recolhido`), centralizados. A largura do trilho vem de
  `--semaforos + --alvo-recolhido + 2 * padding + hairline`; sem a hairline o
  toggle saía com 41px.
- **Rail recolhido fora do macOS.** Volta o comportamento da `develop`: marca e
  toggle na mesma célula, a marca visível e o toggle no `:hover`/`:focus-within`.
- **Barra de título.** Faixa de 32px, hambúrguer de 32px e o texto "Talune" no
  lugar do `Simbolo`. `BotoesJanela` tem 46×32 e glifos SVG de 10px com traço de
  1px (minimizar, maximizar/restaurar, fechar). Fechar mantém `--tl-color-danger`.
- **Navegador.** `custom` não depende mais de `emTauri`: a barra aparece em
  qualquer sistema que não seja macOS. `BotoesJanela` só entra com `emTauri`. O
  hambúrguer continua na barra, mas o menu nativo não abre fora do Tauri.
- **Verificação.** Chrome headless com `client_info` simulado em macOS, Windows e
  navegador. Medidas: itens 42×42 e toggle 42×42 no macOS recolhido, barra 32px,
  botões 46×32, hambúrguer 32×32. `npm test` 300 ok, `lint:css` ok,
  `svelte-check` 0 erros.

Continua pendente de runtime real: semáforos e toggle numa janela Tauri no macOS,
e a barra no Windows com o frame removido.

### Ajuste (2026-11-06, depois)

- `expandir` virou `ArrowRightFromLine` (`|→`), espelho de `recolher` (`|←`).
- macOS recolhido: itens com `justify-self: end`, na mesma coluna do toggle (x=80,
  42×42). Antes ficavam centralizados e desalinhados do toggle.
- Barra de título só com `emTauri && sistema === 'windows'`. Navegador e Linux
  seguem nativos, o que também evita barra duplicada no Linux. Substitui a
  decisão "Navegador" acima.
- Fonte `'Segoe UI Variable Text', 'Segoe UI', system-ui` a 12px; botões de
  janela com glifos `'Segoe Fluent Icons'`/`'Segoe MDL2 Assets'` (E921, E922,
  E923, E8BB). Sem Segoe no macOS, esses glifos não foram vistos renderizados.
- Altura: 32px CSS (= 32 DIP do Windows 11 em qualquer escala). Botões nativos
  não existem no Tauri 2 (issue #4973); ler `SM_CYCAPTION` exigiria dependência
  `windows` nova, não adicionada.
- macOS: o toggle tem 42×42 nos dois estados (antes 32 expandido e 42 recolhido, o
  que movia o glifo cerca de 5px). Medido: SVG do toggle em (91,11) 20×20 expandido
  e recolhido, e o ícone dos itens recolhidos em x=91, na mesma coluna.
- macOS: semáforos posicionados por `trafficLightPosition` `{ x: 12, y: 39 }`, em
  vez do padrão do sistema. `x` = `padding-inline` do trilho (`--tl-space-md`); `y`
  centra os semáforos na primeira linha (16 + 21). Medido no tao 0.37: container =
  14 + y, botão a `y − 9` do topo, grupo de 60pt (passo de 23pt). Cabeçalho sem
  margem negativa; `--semaforos` = 60 + `--tl-space-md`; expandido o toggle vai à
  direita (`justify-content: end`), recolhido (trilho de 139px) fica ao lado dos
  semáforos, na coluna dos itens. Não consegui capturar a janela Tauri (sem
  permissão de gravação de tela); conferido só com um bloco simulando os semáforos
  no navegador.

### Ajuste: posições do Tidal no macOS (2026-11-06, depois)

- Removida a altura declarada dos itens (`--alvo-recolhido`, 42px). Recolhido, o item
  é um quadrado de `--tl-size-sidebar-row` (40), igual à altura expandida, sem crescer.
- Posições medidas nos prints do Tidal (2x): semáforo a 22pt e centro a ≈29pt; itens a
  16pt da borda; topo do primeiro item a ≈64pt; toggle de ≈24pt na linha dos semáforos,
  a 96pt da borda quando recolhido. Os docs do `UI-Official-Tidal-Ref` não trazem essas
  medidas (`layout-grid.md` as lista como lacuna).
- Implementação: `trafficLightPosition` `{ x: 22, y: 30 }`; rail macOS com
  `padding-inline: --tl-space-lg`; cabeçalho com `padding-block-end: --tl-space-sm`;
  toggle `--toggle-mac` (24); `--semaforos` = 80. Medido no navegador: toggle em
  (96,16) 24×24 recolhido e (199,16) expandido; itens em (16,64) 40×40 recolhido e
  40 de altura expandido; trilho recolhido de 137px.
- Substitui a decisão de 42px e de `y: 39`/`x: 12` acima. Sem captura da janela
  Tauri real (sem permissão de gravação de tela).

### Ajuste: toggle fixo e glifo parado no macOS (2026-11-06, depois)

- O toggle do macOS saiu do fluxo do trilho (`position: fixed`, 96pt à esquerda e 16pt do
  topo) e é igual expandido e recolhido. O trilho recolhido deixou de herdar a largura dele:
  137px → 91px (`--rail-recolhida-mac`, fim dos semáforos + `--tl-space-sm` + hairline).
- Glifo dos itens: o `padding-inline` do item no macOS é `(sidebar-row − ícone) / 2` (10)
  nos dois estados; antes o recolhido tinha padding zero e o glifo andava 2px. Medido: SVG
  em (26,74) expandido e recolhido; itens em y=64 com 40 de altura nos dois.
- `BarraNav` recebe `data-recuo` (macOS + recolhido) e `padding-inline-start: --recuo-nav`
  (41), para a pílula começar em 132, depois do toggle. `App` passa a pôr `data-so` na casca
  e a definir as variáveis do macOS.
- Substitui o toggle de 137px do ajuste anterior. Sem captura da janela Tauri real.

### Ajuste: rail recolhido sem borda e simétrico (2026-11-06, depois)

- Recolhido, o trilho volta a ter `border-inline-end: none` (como no Tidal), em todos os
  sistemas. A borda continua só expandido.
- macOS recolhido: trilho de `--tl-size-rail-collapsed` (72) = 16 + 40 + 16, simétrico.
  `--rail-recolhida-mac` (91, com 16 de um lado e 35 do outro) foi removido. Toggle em
  (96,16): dentro do trilho expandido (240) e fora do recolhido (72). `--recuo-nav` passou
  de 41 para 60, e a pílula segue em 132.
- Windows e web recolhidos: 12 de padding nos dois lados (item de 48 em trilho de 72).
- Os semáforos terminam em 82 e passam 10pt da borda do trilho recolhido.
- Sem captura da janela Tauri real.

### Ajuste: glifos do toggle trocados e menores (2026-11-06, depois)

- `recolher` agora é `ArrowRightFromLine` (`|→`, expandido) e `expandir` é `ArrowLeftToLine`
  (`|←`, recolhido): troca literal pedida por Gus, entre as três opções oferecidas.
- `Icone` ganhou `tamanho: 'padrao' | 'pequeno'`. O toggle do trilho usa `pequeno`
  (16px, `--tl-space-lg`) em todos os sistemas. A caixa de clique segue 24 no macOS e 32
  fora dele. Medido no macOS: botão (96,16) 24×24, glifo (100,20) 16×16 nos dois estados.
- Troca de glifos desfeita a pedido de Gus: `recolher` volta a `ArrowLeftToLine` (`|←`,
  expandido) e `expandir` a `ArrowRightFromLine` (`|→`, recolhido), como no Tidal. O tamanho
  `pequeno` (16px) do toggle fica.

### Ajuste: barra de navegação sobre o conteúdo (2026-11-06, depois)

- Antes a `BarraNav` ficava em outra linha da grade e o `main` rolava sozinho; sobrava uma
  faixa preta acima do conteúdo. Agora `.conteudo` rola (`overflow-block: auto`,
  `scrollbar-gutter: stable`, `scroll-padding-block`), a `BarraNav` é `position: sticky`
  (`inset-block-start: 0`, `z-index: --tl-z-sticky`, sem fundo) e o `main` perdeu a rolagem.
  Nada no código usava a rolagem do `main` (`scrollTo`/`scrollTop`).
- Medido no navegador com 1200px de conteúdo e `scrollTop` 300: barra em y=0, `main` em
  y=−222, fundo da barra transparente. Os grupos de botões mantêm o fundo e deixam o
  texto aparecer um pouco por baixo, como a pílula do Tidal.

### Ajuste: sem efeito elástico no documento (2026-11-06, depois)

- `html { overscroll-behavior: none }` em `base.css`. No macOS o WKWebView esticava o
  documento ao rolar uma página sem conteúdo suficiente e arrastava junto o toggle
  `position: fixed`. A rolagem do conteúdo continua em `.conteudo`. Não conferido na janela
  Tauri real.

### Ajuste: tema escuro declarado na janela (2026-11-06, depois)

- `"theme": "Dark"` na janela `main` do `tauri.conf.json`. O CSS já declarava
  `color-scheme: dark` (`tokens.css`); agora a janela também, o que fixa o tom escuro dos
  semáforos no macOS e dos menus nativos no Windows, mesmo com o sistema em tema claro.
  Documentação: `theme` é `Light` ou `Dark`, só implementado no Windows e no macOS 10.14+
  (https://v2.tauri.app/reference/config/#windowconfig). Não conferido com a janela aberta.

### Ajuste: toggle clicável, arrasto, janela (2026-11-06, depois)

- **Toggle sem clique:** a `BarraNav` sticky (`z-index: --tl-z-sticky`) cobria o toggle fixo,
  que tinha o mesmo `z-index`, no rail recolhido. O toggle passou a `--tl-z-overlay`. Conferido
  com `elementFromPoint` no navegador: o toggle recebe o clique nos dois estados.
- **Arrasto:** `.arrasto-topo` (fixa, 30px, só macOS) cobre o topo do rail onde ficam os
  semáforos; fica abaixo do toggle e da `BarraNav`. `acceptFirstMouse: true` na janela.
- **Tamanho inicial:** 85% de `Monitor::work_area`, centralizado, só sem estado salvo
  (`window-state.json` ausente). Dois testes Rust para `retangulo_inicial`.
- **Persistência:** `tauri-plugin-window-state` 2.5.0 (dependência nova, desktop), sem
  `VISIBLE` nem `DECORATIONS`. Sem permissão extra na capability: só uso pelo Rust.
- **Fechar oculta (macOS):** `on_window_event` + `RunEvent::Reopen`. A janela agora nasce
  com `visible: false` e o `setup` chama `show()`.
- **Semáforos entre versões do macOS:** o Tidal chama `setWindowButtonPosition({x,y})` do
  Electron, que posiciona o botão direto. O tao deriva o `y` do tamanho padrão da barra do
  sistema (neste macOS, botão a `y − 9` do topo), então `y: 30` vale para esta versão. Não há
  como igualar o Electron com a API do Tauri; a calibração fica em `tauri.conf.json`.
- **Verificação:** `cargo test` 39 ok (inclui os 2 novos), `npm test` 309, `lint:css`, `check`.
  `cargo clippy -D warnings` falha por avisos de código morto em `engine.rs` no macOS, que já
  existiam. O alvo Windows não compila aqui (`llvm-rc` ausente), então o ramo `#[cfg(windows)]`
  não foi compilado.

### Deep link `tidal://` (2026-11-06, depois)

- Spec em `docs/specs/2026-11-06-deep-link-tidal.md`. `links::rota_do_link` aceita
  `tidal://<tipo>/<id>` (e `tidal:///`), tipos `track|album|artist|playlist|mix|video`, id
  `[A-Za-z0-9-]{1,64}`, e devolve `/detail/<id>?tipo=<tipo>`. Cinco testes.
- `EstadoLink` guarda o último link até o frontend emitir `talune://pronto` (partida fria);
  depois entrega na hora por `talune://link`. Três testes. `tauri-plugin-deep-link` 2.x
  registrado com `schemes: ["tidal"]` em `plugins.deep-link.desktop`; `single-instance` ganhou a
  feature `deep-link`. `register_all` roda no Linux e no Windows em debug.
- Frontend: `onLink` e `avisarPronto` em `commands.ts`; `App` assina antes de avisar e só navega
  para rotas que começam com `/detail/`. `Detail` mostra o tipo vindo da query
  (`router.querystring`).
- Verificação: `cargo test` 47, `npm test` 316, `lint:css`, `svelte-check`. No navegador, com o IPC
  simulado: ordem `listen link` → `emit pronto`, link vira `#/detail/123?tipo=track` e rota inválida
  é ignorada. O app Tauri aceitou a configuração do plugin e ficou de pé após a recompilação.
- Não testado: um link real. No macOS o esquema só é registrado no app empacotado; em
  `tauri dev` o `tidal://` continua abrindo o app oficial do Tidal. No Windows e no Linux o
  caminho de argumentos da segunda instância não foi exercitado.
- Efeito colateral aceito: o Talune disputa `tidal://` com o app oficial.

### Ajuste: pill flutuante sem buraco sob o trilho (2026-11-06, depois)

- Com a pill flutuante, o `.reprodutor` ocupava a linha 2 da grade com altura de layout, e só o
  trilho ficava fora dela: sobrava uma faixa escura sob o trilho e o conteúdo era cortado acima
  dela. Agora `.casca` anuncia `data-variante` e, na variante `completa`, o `.reprodutor` vai
  para `grid-column: 2`, `grid-row: 1` e `align-self: end` (linha 2 com a barra de título do
  Windows), sobrepondo o conteúdo. A segunda linha da grade colapsa a zero e o trilho passa a
  ocupar a altura toda.
- O `main` ganha `padding-block-end: calc(--tl-size-player-bar + --tl-space-xl)` na variante
  `completa`, para a última linha de conteúdo poder rolar acima da pill. Só tokens, sem literal.
- A variante `compacta` não mudou: linha 2, `grid-column: 1 / -1`, fundo `--tl-color-surface`,
  sob o trilho. Medido: trilho com 560 de altura (janela de 560) na pill e 451 na compacta,
  com a barra de 109 de altura e 900 de largura.
- Cinco testes novos em `App.test.ts`. Não conferido na janela real do Tauri.

### Ajuste: pill no navegador sem erro de IPC (2026-11-07)

- Causa: fora do Tauri não existe `window.__TAURI_INTERNALS__`, então todo `invoke` falha com
  `TypeError` ("reading 'invoke'"). O `PlayerBar` chamava `tocador.atualizar()` ao montar, o
  `Tocador` guardava a mensagem crua em `erro` e o pill mostrava o texto e abria os controles
  (`:not(:has(.erro))` só os esconde sem erro): 360×169 em vez de 360×64.
- Correção: `PlayerBar` só chama `assinarEventos()` e `atualizar()` com `plataforma.emTauri`.
  Medido no navegador: pill de 360×64, sem `.erro`, estado `idle`; barra compacta de 1000×88.
  Com `emTauri` e o motor falhando, o erro real ainda aparece (360×169, "motor indisponível").
- Não mudou: `Home`, `Settings` e outras telas ainda mostram a mensagem crua do `TypeError` no
  navegador, pois chamam o IPC por conta própria. Uma guarda central em `commands.ts` resolveria
  tudo, mas obrigaria a ajustar os testes que simulam `invoke`.

### Rail com rótulos, Uploads neutro e trilho transparente (2026-11-07)

- **Causa dos rótulos ausentes:** não era o estado. `barraLateral.recolhida` nascia `false`
  e só mudava no toggle; quem escondia o texto era uma regra órfã em `Sidebar.svelte`
  (`.rotulo, .titulo-grupo, .contagem, .playlist-texto { display: none }`) solta no topo do
  `<style>`, fora de qualquer seletor de estado, o que escondia os rótulos também no rail
  aberto. A regra foi absorvida pelo bloco `[data-recolhida='true']`, que passa a ser o único
  lugar que esconde rótulo, contagem, título de grupo e texto da playlist. Rail aberto agora
  mostra os rótulos, como o print do dono pedia.
- **Preferência persistida:** `BarraLateral` guarda a escolha em `localStorage` na chave
  `talune.barra-lateral-recolhida`, no mesmo formato do `modoTocador`. Sem valor gravado o
  rail abre; valor desconhecido é descartado; `localStorage` ausente ou com escrita recusada
  mantém o gesto em memória. Recolhido só depois do toggle, nunca no boot.
- **Uploads:** a aba não pede `catalog_home` ao core enquanto não existir fonte. Em vez do
  erro `invalid_request`, mostra o `Vazio` neutro ("Ainda não há uploads" / "Uploads chegam
  aqui quando o catálogo publicar a aba"), sem conteúdo simulado, sem alerta e sem "Tentar de
  novo". `feedSemFonte()` marca o feed, então ligar a fonte depois é remover `uploads` da
  lista.
- **Fundo do trilho:** `.trilho` perdeu o `background-color` de `color-mix` sobre
  `--tl-color-surface` e funde com a página; a borda `border-inline-end` continua separando o
  rail do conteúdo e o rodapé mantém o separador. Só token, sem literal novo.
- **Testes:** 41 em `Sidebar.test.ts` (rótulo visível no estado aberto, regra órfã ausente,
  estado recolhido esconde os quatro, trilho sem fundo, abertura padrão, alternância,
  persistência, restauração, valor inválido, armazenamento indisponível e escrita recusada) e
  24 em `Home.test.ts` (vazio neutro em Uploads, sem `role="alert"`, sem vazio genérico, erro
  da aba anterior limpo).

### Barra de rolagem global e fileira do trilho (2026-11-07)

- **Padrão único em `base.css`:** `html` declara `scrollbar-width: thin` e
  `scrollbar-color: var(--tl-color-surface-overlay) transparent`. As duas
  propriedades são herdadas, então todo contêiner rolável do produto herda a
  barra fina sobre token sem regra por componente.
- **Fallback WebKit:** `@supports not (scrollbar-color: auto)` define
  `::-webkit-scrollbar` (espessura `var(--tl-space-sm)`), track transparente e
  thumb com `--tl-color-surface-overlay` e `--tl-radius-pill`. O hover usa
  `color-mix(in oklab, …)` sobre o mesmo token. Não há transição em
  `scrollbar-color`: o WebKit pisca a barra a cada mudança de cor.
- **Contraste:** `prefers-contrast: more` sobe o thumb para
  `--tl-color-text-secondary`, tanto no caminho padrão quanto no fallback.
- **Thumb sempre visível:** nenhum `opacity: 0`, nenhum `scrollbar-width: none`;
  o mock mostra o thumb no hover por opacidade e o produto não copia isso.
- **Trilho:** a `.fileira` perdeu a cópia de `scrollbar-color` e
  `scrollbar-width` e agora herda o padrão global, mantendo só rolagem, snap e
  `overscroll-behavior-inline`. O `padding-block-end` continua reservando o
  espaço da barra. `scrollbar-gutter: stable` onde já existia (`App.svelte` e
  `Sidebar.svelte`) foi mantido.
- **Testes:** `base.test.ts` passou de 1 para 5 (barra fina sobre token no
  `html`, fallback só sob `@supports not`, ausência de literal autoral no
  fallback e thumb visível com hover em `color-mix`) e o teste de rolagem do
  `Trilho.test.ts` passou a exigir que a fileira não forke a barra global.
- **Pendente para o design:** token de espessura de barra de rolagem. Hoje o
  fallback usa `--tl-space-sm` (8px) por falta de token próprio.

```text
npm run check     ok, 0 errors and 0 warnings
npm run test      ok, 50 files, 484 tests
npm run build     ok, 296 modules, dist/ em 1.14 s
npm run lint:css  ok, sem aviso, 38 .svelte
```
## Teto da main igual ao TIDAL/TidalFast (2026-11-07)

- `--tl-size-content-max: 93.75rem` (1500px, era 1440) e
  `--tl-size-queue-panel: 21.875rem` (350px, era 360), sincronizados do
  `talune-design` (decisão de produto: paridade com `--pageWidth` do
  TIDAL e `QUEUE_WRAPPER_WIDTH` do TidalFast). Spec em
  `docs/specs/2026-11-07-main-content-max.md`.
- Estrutura inalterada: `main` em largura total com a rolagem na borda,
  teto centralizado no `.rota`/zonas do player. Fila segue rota
  placeholder; o empurra-para-o-lado (`main −= 350`) entra na fatia da
  fila. Janela, Settings e fontes fora do escopo (ver spec).

```text
npm run check     ok, 0 errors and 0 warnings
npm run test      ok, 50 files, 484 tests
npm run build     ok, dist/ gerado
```
## Hambúrguer no tamanho do TidalFast (2026-11-07)

- `BarraTitulo.svelte`: `.menu-botao` de `var(--tl-size-player-action)`
  (32px) para `calc(var(--tl-space-xl) + var(--tl-space-xs))` (28px),
  igual ao `MENU_BUTTON` do Fast; glifo `menu` com o novo
  `tamanho="medio"` do `Icone` (18px de caixa, linhas de 12px como as
  3 linhas de 12px do Fast, contra 13.3px antes). Barra mantida em 32px.
- TDD: teste vermelho antes (botão 28 + `medio` 18), verde depois;
  `check`/ `lint:css`/`test`/`build` verdes.

```text
npm run check     ok, 0 errors and 0 warnings
npm run test      ok, 50 files, 487 tests
npm run build     ok, dist/ gerado
npm run lint:css  ok, sem aviso, 38 .svelte

## Materiais nativos, pill resolvida e governança de CSS (2026-11-07)

- **Materiais nativos consolidados:** o shell confirma o material
  (`set_effects`: `MicaDark` no Windows, `LiquidGlassRegular` no macOS 26+)
  em `MaterialAplicado` e entrega para a UI vía campo `material` do
  `client_info` existente; a UI publica em `html[data-material]` no boot.
  Abrem para o material só o fundo do documento e a barra de título;
  **player (barra e pill) segue sólido** — o degrau de acrílico ficou
  suspenso, com diagnóstico de engine em
  `docs/audits/2026-11-07-auditoria-blur-do-player.md` (raio grande degrada;
  a tinte gosta de 55%; sondas no lab).
- **Preferência do usuário:** toggle `Efeitos de transparência` nas
  Configurações (padrão ON no Windows/Apple, ON persiste em localStorage).
  Desligado, todos os alvos voltam ao sólido da Develop; o navegador fica
  no fallback preto.
- **Pill do player redesenhada** (revisão deepseek + mock atualizado em
  `labs/TAURI-SVELTE-LABS/UI-MOCKS/variante-merged/`): tocando = altura da
  barra (88px), raio 28px via `calc`, respiro uniforme na capa quadrada;
  ociosa = 64px por 352px; erro esconde a linha de progresso via
  custom property (`--progresso-exibível`), filho consumindo pelo padrão
  pai→filho do `talune-css`.
- **Ícones no desenho swave:** `tauri icon` regenerou ico/
  icns/PNG/mosaicos (Windows, macOS, Android, iOS); glifo da sidebar trocado;
  a marca navega para a Home
  e ganha glow no hover.
- **Governança de CSS:** posse de fundos documentada (um fundo, um pintor,
  `docs/audits/2026-11-07-mapa-posse-fundos-css.md`), contrato de CSS no
  gate de teste (`scripts/css-contrato.mjs` + `css-contrato.test.ts`;
  bans hex/rgb/hsl/`!important`/durações; bug do `\brem\b` corrigido) e
  relatório da auditoria em
  `docs/audits/2026-11-07-governanca-css-elementos.md`. A única exceção
  sancionada (`40rem` de Settings) usa `token-pendente:` inline.

```text
npm run check    ok, 0 errors and 0 warnings
npm run test     ok, 53 files, 514 tests
npm run lint:css ok, sem aviso, 38 .svelte
cargo (Gate Rust em src-tauri) ok, 58 passed, 1 ignored
```

## Reprodução: status, metadado, mudo, streaming e qualidade (2026-11-08)

- **Cache de status do shell:** `queue_status_of_pipe` grava o status em
  `LAST_STATUS` (`remember_status`); `merge_event` ignora evento parcial sem
  status lembrado, exceto `track_started`. Corrige id seguido de "Nada
  tocando" e o volume que voltava a cada evento de posição.
- **Metadado da faixa atual:** `TrackRef` ganha `title`, `artist`, `album`,
  `imageId` e `images` vindos do `TrackDetail` do core. `Tocador` pede uma
  vez por troca de faixa e ignora resposta atrasada; `FaixaAtual` mostra capa,
  título e artista, com "Carregando…" enquanto espera.
- **Mudo:** botão no volume, `Tocador.alternarMudo` e `mudo` derivado do
  volume do core.
- **Streaming:** `engine/src/root.rs` e `engine/src/mac.rs` usam
  `StreamMode::Streaming`; BTS cai em `Buffered` no resolver. `mac.rs` não foi
  compilado nesta máquina (alvo macOS).
- **Qualidade:** seção Reprodução nas Configurações, radio nativo com os tiers
  do wire e `quality_set`.

Pendências no core (fora deste repo):

- O status não expõe a qualidade pedida, só `quality_tier` entregue
  (`lossy`/`lossless`/`hi_res`); por isso nenhum radio vem marcado.
- `play` sem `quality` volta a `LOSSLESS` no dispatch e o shell envia
  `LOSSLESS` fixo em `queue_play`, então a escolha vale até o próximo `play`.
- `volume_locked` do player considera `exclusive || volume_forced`, mas o
  snapshot só expõe `volume_forced`: em saída exclusiva o slider fica livre e
  o core ignora o nível.

```text
npm run check    ok, 0 errors and 0 warnings
npm run test     ok, 60 files, 561 tests
npm run lint:css ok, 42 .svelte
cargo (Gate Rust em src-tauri) ok, 65 passed, 1 ignored
cargo (engine) fmt, clippy e test ok
```

## Volume, qualidade, embaralhar e rastro (2026-11-08)

- **Volume:** popover no ícone com trilho, porcentagem e silenciar; fecha com
  Escape, clique ou foco fora. Mudo é neutro. Volume desconhecido ou travado
  mostra o motivo. Causa do "volume quebrado": o `Trilho` dentro de um grid
  `auto minmax(0, 1fr)` solto no `flex` da lateral tinha largura intrínseca
  zero e não aparecia.
- **Qualidade:** `Progresso` recebe `qualityTier` e pinta o preenchimento com
  `--trilho-cor` (`quality-low`, `quality-lossless`, `quality-hi-res`). O
  dado já chegava do core (`status.quality_tier` e `track.started`); só o
  selo o usava.
- **Embaralhar:** `queue.set` na ordem original, `queue.shuffle` no core e
  `play` sem faixa. Tocar lista também deixou de chamar `play` com uma faixa,
  que trocava a fila inteira por ela.
- **Rastro:** `TALUNE_TRACE=1` liga o arquivo JSON Lines descrito abaixo.

Como rodar o rastro:

```powershell
$env:TALUNE_TRACE='1'; npm run tauri dev
# ou
npm run dev:trace
# ou, pelo atalho da área de trabalho
.\dev-talune.ps1 -Trace
```

O arquivo cai em `%LOCALAPPDATA%\Talune\trace\trace-<AAAAMMDD-HHMMSS>.jsonl`
(hora em UTC), uma linha por evento: `kind` `invoke`/`ui`/`pipe`, `ts_ms` e os
campos limpos. Nenhum parâmetro de comando entra no arquivo.

Pendências no core (fora deste repo):

- `volume.set` só enfileira o comando do player; o shell lê `status` logo em
  seguida e pode receber o volume antigo, que o `LAST_STATUS` repete em cada
  evento de posição até o próximo status. Nenhum evento do pipe carrega volume.
- `volume_forced` não reflete `exclusive`; em saída exclusiva o core grava 1.0
  e o painel não sabe explicar a trava.
- `queue.shuffle` sem `pivot` ancora na faixa atual, então "tocar embaralhado"
  sempre começa pela primeira faixa da lista. Sorteio do início depende do
  escopo da v1.12 ou de um pivot explícito decidido no core.
- `queue.shuffle` lê a fila publicada pelo player, que só muda depois que o
  comando de `queue.set` é processado na thread do player.

## Encerramento gracioso do engine no Windows (2026-11-08)

- **Watchdog de sessões no engine:** o loop principal de `engine/src/root.rs`
  observa a queda das sessões (`handle.is_closed()`); com zero sessões vivas
  após a primeira conexão, o engine para o player e sai em até ~3,25 s
  (`WATCHDOG_TICK` de 250 ms, `WATCHDOG_GRACE` de 3 s). `ctrl_c` também para
  o player antes de encerrar. Spec:
  [2026-11-08-encerramento-engine.md](specs/2026-11-08-encerramento-engine.md).
- **Shell supervisiona o sidecar no Windows:** eventos `Lost` e `Offline` do
  cliente do pipe chamam `talune_engine_pipe::try_start` (`TALUNE_NO_SPAWN=1`
  continua desligando; `TALUNE_FAKE=1` também), então `npm run tauri dev` sem
  o script subi o sidecar filho e `stop_and_shutdown` passa a ter filho real
  para matar.
- **Job Object com `KILL_ON_JOB_CLOSE`:** o shell se autodesigna a um Job
  Object no `setup` (`engine::assign_windows_job`), garantindo que o sidecar
  filho nunca sobreviva ao app, inclusive em crash. Dep esnova dep `windows`
  `0.62` em `src-tauri` (MIT/Apache-2.0, já presente no produto via
  `talune-audio`).

```text
npm run build   ok
src-tauri fmt/clippy/test    ok, 92 passed, 1 ignored
engine fmt/clippy/test       ok, 13 passed
```

## Modal de qualidade na barra, volume responsivo WAAPI, links no player, repeat e busca (2026-11-08)

- **Qualidade ao vivo na barra:** `SeloQualidade` passa a ser botão acionável que
  abre `FolhaQualidade` (`<dialog>` no desenho de `sheet-embaralhar.html`),
  filtrando `OPCOES_QUALIDADE` pelas resoluções aceitas pela faixa atual
  (`TrackDetail.qualities` → `TrackRef.qualities` → `FotoFaixa.qualidades`) e
  trocando a resolução ao vivo via `quality.set` sem ir às Configurações.
- **Volume horizontal ou modal vertical com WAAPI:** `Trilho` ganha
  `orientacao="vertical"` (`fracaoDeClienteY`); `Volume` observa a largura
  disponível via `ResizeObserver` (`cabeVolumeHorizontal`) para exibir o trilho
  horizontal inline quando há espaço ou abrir o modal vertical (`#volume-painel`)
  animado por WAAPI (`animate(...)`, respeitando `prefers-reduced-motion`).
- **Links no player e seleção no álbum:** `TrackDetail` e `TrackRef` expõem
  `artistId` e `albumId`; `FaixaAtual` linka o título para
  `#/detail/${albumId}?tipo=album&faixa=${trackId}` e o artista para
  `#/detail/${artistId}?tipo=artist`; `Detail.svelte` sincroniza
  `selecionada = faixaId` e alterna play/pause ao acionar a faixa em reprodução.
- **Play/Pause e Repeat:** comandos de transporte do `Player` no core agora são
  síncronos com o snapshot e `trim_from_path` calcula a duração de fragmentos
  `moof/trun` em fMP4 do cache, mantendo tempo e progresso ao repetir a fila.
- **Busca completa:** `catalog_search` entrega `tracks`, `albums`, `artists`,
  `playlists`, `top` e `images`; `CampoBusca` sincroniza `?q=` e `Search.svelte`
  renderiza filtros por categoria, trilhos paginados e lista de faixas, com
  `catalog_playlist` ligado no shell e no `Detail.svelte`.

```text
npm run check    ok, 0 errors and 0 warnings
npm run test     ok, 62 files, 640 tests
npm run lint:css ok, 43 .svelte
cargo (Gate Rust em src-tauri) ok, 73 passed, 1 ignored
```

## Shuffle da coleção com base completa + semântica de escopo (2026-11-11)

- **Bug da base cortada:** Reproduzir e Aleatório em Músicas montavam a fila
  com `itens` (só a página visível, `LIMITE` 50). `reproduzirColecaoCompleta`
  (`src/lib/colecaoTocar.ts`) pagina `library.query` (kind `tracks`, mesmo
  sort da listagem) até o `total`, com dedupe por id, e só então chama
  `tocarLista` (índice 0) ou `tocarEmbaralhado` com origem `{ kind:
  'library', title: 'Músicas' }`. Botões desabilitam durante a carga;
  falha de paginação vira `erroFila` sem esvaziar a lista. Caminho escolhido:
  paginação no cliente (completude do dado), ordem no core — respeita R1/R2 e
  não mexe no teto de 100 do sorteio por escopo, que segue WIP. Testes novos
  em `colecaoTocar.test.ts` (paginação até o total, dedupe, parada em página
  vazia, Aleatório com itens fora da primeira tela, vazio e erro) e fiação
  travada em `Library.test.ts`.
- **Semântica de escopo:** em Coleção › Artista › Shuffle vale SÓ a minha
  coleção (favoritas do artista, WIP com escopo ativo); na página do artista
  no catálogo vale TUDO do artista (top tracks do catálogo). Tabela por
  origem do botão, base de cada fila, regra no core e comunicação de escopo
  só com dado do contrato em `docs/specs/2026-11-11-escopo-do-shuffle.md`,
  com o `queue.shuffle` com escopo desenhado como WIP pós-1.23 (sem
  implementar, sem bump). Trava no core: `play` com `shuffle: true`
  preserva todas as faixas explícitas (150 entram, 150 saem embaralhadas),
  então a fila explícita não tem teto.

