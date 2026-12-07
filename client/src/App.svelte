<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import Router, { push } from 'svelte-spa-router';
  import BarraTitulo from './components/janela/BarraTitulo.svelte';
  import BarraNav from './components/nav/BarraNav.svelte';
  import PlayerBar from './components/player/PlayerBar.svelte';
  import PlayerFlutuante from './components/player/PlayerFlutuante.svelte';
  import TocandoAgora from './components/player/TocandoAgora.svelte';
  import PainelFila from './components/fila/PainelFila.svelte';
  import Sidebar, { type ItemPlaylist } from './components/Sidebar.svelte';
  import {
    authStatus,
    avisarPronto,
    clientInfo,
    libraryPlaylists,

    libraryStats,
    muteSet,

    onLink,
    onQueueStatus,
    playerSeek,
    playerVolume,
    qualitySet,
    queueGet,
    queueNext,
    queuePause,
    queuePlay,
    queuePlayList,
    queuePlayScope,
    queuePrevious,
    queueSet,
    queueShuffle,
    queuePlayShuffled,
    queueStatus,
    queueTrack,
    queueUnshuffle,
    repeatSet,
  } from './lib/ipc/commands';

  import { sessaoAuth } from './lib/ipc/sessaoAuth.svelte';
  import { colecaoSync } from './lib/colecaoSync.svelte';
  import { esvaziarHub } from './routes/Library.svelte';
  import { salvos } from './lib/salvos.svelte';
  import { tocadosRecentemente } from './lib/tocadosRecentemente.svelte';
  import { ehFlutuante, modoTocador } from './lib/ipc/modoTocador.svelte';
  import { plataforma } from './lib/janela/plataforma.svelte';
  import { notificarTroca } from './lib/janela/notificacao.svelte';
  import { observarAlturaReprodutor } from './lib/janela/reprodutorAltura';
  import { EVENTO_IR_PARA, pedirNavegacao } from './lib/janela/navegacao';
  import { rememberFocus, restoreFocus } from './lib/router/focus';
  import { irAposLogin } from './lib/router/aposLogin';
  import { rolarAoTopoSeMudouRota } from './lib/router/rolagem';
  import { routes } from './lib/router/routes';
  import { setTocador, Tocador } from './lib/tocador/Tocador.svelte';
  import { deveAlternarComEspaco } from './lib/tocador/atalhoEspaco';
  import { deveAlternarTocandoAgora } from './lib/tocador/atalhoTocandoAgora';
  import { tocandoAgora } from './lib/tocador/tocandoAgora.svelte';
  import type { ContagensColecao } from './lib/navegacao';
  import { dicionarioAtivo, t } from './lib/i18n/index';

  let ultimaRota = '';

  function aoTeclar(evento: KeyboardEvent): void {
    if (deveAlternarTocandoAgora(evento)) {
      evento.preventDefault();
      if (tocador.faixaId === '') return;
      tocandoAgora.alternar();
      return;
    }
    if (!deveAlternarComEspaco(evento)) return;
    evento.preventDefault();
    void tocador.alternarReproducao();
  }

  function aoCarregarRota(detalhe: { location: string }): void {
    restoreFocus();
    const digitandoBusca = document.activeElement?.id === 'campo-busca';
    if (rolarAoTopoSeMudouRota(ultimaRota, detalhe.location, digitandoBusca)) {
      document.querySelector('.conteudo')?.scrollTo({ top: 0 });
      window.scrollTo(0, 0);
    }
    ultimaRota = detalhe.location;
  }

  const tocador = new Tocador({    agoraMs: () => performance.now(),
    agendar: (atrasoMs, acao) => {
      const id = setTimeout(acao, atrasoMs);
      return () => clearTimeout(id);
    },
    status: queueStatus,
    faixa: queueTrack,
    qualidade: qualitySet,
    fila: queueGet,
    play: queuePlay,
    pause: queuePause,
    next: queueNext,
    previous: queuePrevious,
    seek: playerSeek,
    volume: playerVolume,
    mute: muteSet,
    shuffle: () => queueShuffle(),
    playShuffled: (trackIds, origem) => queuePlayShuffled(trackIds, origem),
    playScope: (escopo) => queuePlayScope(escopo),
    unshuffle: queueUnshuffle,
    repeat: repeatSet,
    definirFila: queueSet,
    tocarLista: queuePlayList,
    assinar: onQueueStatus,
    notificar: (faixa) => void notificarTroca(faixa).catch(() => undefined),
  });
  setTocador(tocador);

  let logada = $derived(sessaoAuth.logada);
  let nome = $derived(sessaoAuth.nome);
  const dicio = $derived(dicionarioAtivo());
  const temFaixa = $derived(tocador.faixaId !== '');

  $effect(() => {
    if (!temFaixa) tocandoAgora.fechar();
  });
  let variante = $derived(modoTocador.variante);
  let flutuante = $derived(ehFlutuante(variante));
  let custom = $derived(plataforma.emTauri && plataforma.sistema === 'windows');
  let contagens = $state<ContagensColecao | null>(null);
  let playlists = $state<ItemPlaylist[]>([]);


  $effect(() => {
    if (!logada) {
      contagens = null;
      playlists = [];
      untrack(() => tocadosRecentemente.parar());
      colecaoSync.reiniciar();
      untrack(() => esvaziarHub());
      untrack(() => salvos.esquecer());
      return;
    }
    let ativo = true;
    function carregarSidebar(): void {
      untrack(() => tocadosRecentemente.iniciar());
      libraryStats()
        .then((stats) => {
          if (ativo) contagens = stats;
        })
        .catch(() => undefined);
      libraryPlaylists()
        .then((itens) => {
          if (!ativo) return;
          playlists = itens.map((item) => ({
            id: item.id,
            rotulo: item.title,
            rota: `/detail/${encodeURIComponent(item.id)}?tipo=playlist`,
            imageId: item.imageId,
          }));
        })
        .catch(() => undefined);
    }
    carregarSidebar();
    untrack(() =>
      void colecaoSync.garantir().then((resposta) => {
        if (resposta === null || !ativo) return;
        carregarSidebar();
      }),
    );
    return () => {
      ativo = false;
      untrack(() => tocadosRecentemente.parar());
    };
  });

  $effect(() => {
    const entradas = sessaoAuth.entradas;
    if (entradas === 0) return;
    untrack(() => irAposLogin((rota) => void push(rota)));
  });

  onMount(() => {
    authStatus()
      .then((estado) => sessaoAuth.aplicar(estado))
      .catch(() => undefined);
    clientInfo()
      .then((info) => {
        if (info.repeatModes && info.repeatModes.length > 0) {
          tocador.modosRepeticao = info.repeatModes;
        }
      })
      .catch(() => undefined);
  });

  onMount(() => {
    let parar: (() => void) | null = null;
    let ativo = true;
    onLink((rota) => {
      if (rota.startsWith('/detail/') || rota.startsWith('/search')) pedirNavegacao(rota);
    })
      .then((desinscrever) => {
        if (!ativo) {
          desinscrever();
          return undefined;
        }
        parar = desinscrever;
        return avisarPronto();
      })
      .catch(() => undefined);
    return () => {
      ativo = false;
      parar?.();
    };
  });

  $effect(() => {
    document.addEventListener('focusin', rememberFocus);
    return () => document.removeEventListener('focusin', rememberFocus);
  });

  $effect(() => {
    const aoIrPara = (evento: Event): void => {
      const destino = (evento as CustomEvent<string>).detail;
      if (typeof destino === 'string' && destino !== '') void push(destino);
    };
    window.addEventListener(EVENTO_IR_PARA, aoIrPara);
    return () => window.removeEventListener(EVENTO_IR_PARA, aoIrPara);
  });
</script>

<svelte:window onkeydown={aoTeclar} />

<div
  class="casca"
  data-janela={custom ? 'custom' : 'nativa'}
  data-so={plataforma.sistema}
  data-variante={variante}
>
  <button
    type="button"
    class="tl-visualmente-oculto"
    onclick={() => document.getElementById('main')?.focus()}
  >
    {t(dicio, 'app.pular')}
  </button>
  {#if custom}
    <BarraTitulo sobre={tocandoAgora.aberta} />
  {/if}
  {#if plataforma.sistema === 'macos'}
    <div class="arrasto-topo" data-tauri-drag-region aria-hidden="true"></div>
  {/if}
  <div class="coluna-trilho">
    <Sidebar {logada} {contagens} {playlists} recentes={tocadosRecentemente.itens} />
  </div>
  <div class="conteudo">
    <BarraNav {logada} {nome} rotulo={t(dicio, 'app.navegacao')} />
    <main id="main" tabindex="-1">
      <Router {routes} onRouteLoaded={aoCarregarRota} />
    </main>
  </div>
  <PainelFila />
  <section
    class="reprodutor"
    data-variante={variante}
    data-sobre={tocandoAgora.aberta ? '' : undefined}
    aria-label={t(dicio, 'app.reprodutor')}
    {@attach observarAlturaReprodutor}
  >
    {#if flutuante}
      <PlayerFlutuante sobre={tocandoAgora.aberta} />
    {:else}
      <PlayerBar variante="compacta" sobre={tocandoAgora.aberta} />
    {/if}
  </section>
</div>

<TocandoAgora
  {tocador}
  aberta={temFaixa && tocandoAgora.aberta}
  aoFechar={() => tocandoAgora.fechar()}
/>

<style>
  .casca {
    display: block grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    grid-template-rows: minmax(0, 1fr) auto;
    block-size: 100dvb;
    overflow: hidden;
    --fila-linha: 1;
  }

  .casca[data-janela='custom'] {
    grid-template-rows: auto minmax(0, 1fr) auto;
    --topo-painel-fila: calc(var(--tl-size-top-bar) + var(--tl-space-sm));
    --fila-linha: 2;
  }

  .casca[data-so='macos'] {
    --topo-painel-fila: var(--tl-space-xxl);
    --recuo-topo-fila: var(--tl-space-xxl);
    --semaforos-fim: calc(
      var(--tl-space-lg) + var(--tl-space-sm) - var(--tl-space-xxs) + var(--tl-space-xxxl) +
        var(--tl-space-md)
    );
    --toggle-mac: calc(var(--tl-space-lg) + var(--tl-space-sm));
    --toggle-esquerda: calc(var(--semaforos-fim) + var(--tl-space-md) + var(--tl-space-xxs));
    --recuo-nav: calc(
      var(--toggle-esquerda) + var(--toggle-mac) + var(--tl-space-md) - var(--tl-size-rail-collapsed)
    );
  }

  .arrasto-topo {
    position: fixed;
    inset-block-start: 0;
    inset-inline: 0;
    z-index: var(--tl-z-toast);
    block-size: calc(var(--tl-space-xxl) - var(--tl-space-xxs));
  }

  .coluna-trilho {
    grid-column: 1;
    grid-row: 1;
    min-block-size: 0;
    overflow: hidden;
  }


  .conteudo {
    grid-column: 2;
    grid-row: 1;
    min-block-size: 0;
    min-inline-size: 0;
    overflow-block: auto;
    overscroll-behavior-block: contain;
    scrollbar-gutter: stable;
    scroll-padding-block: calc(var(--tl-size-top-bar) + var(--tl-space-xl)) var(--tl-size-player-bar);
  }

  main {
    inline-size: 100%;
    max-inline-size: none;
    padding-block: var(--tl-space-xl);
    padding-inline: var(--tl-size-page-padding);
    min-block-size: 0;
  }

  .reprodutor {
    position: sticky;
    inset-block-end: 0;
    z-index: var(--tl-z-dialog);
    grid-column: 1 / -1;
    grid-row: 1;
    align-self: end;
    min-inline-size: 0;
  }

  .reprodutor[data-variante='completa'] {
    pointer-events: none;
  }

  .casca[data-variante='completa'] .reprodutor {
    grid-column: 1 / -1;
    grid-row: 1;
    align-self: end;
  }

  .casca[data-variante='completa'] main {
    padding-block-end: calc(var(--tl-size-mini-player) + var(--tl-space-xl) + var(--tl-space-lg));
  }

  .casca[data-variante='compacta'] .reprodutor {
    grid-row: 2;
  }

  .casca[data-variante='completa'] {
    --fila-recuo-inferior: calc(
      var(--reprodutor-altura, var(--tl-size-player-bar)) + var(--tl-space-md)
    );
  }

  .casca[data-janela='custom'] .coluna-trilho,
  .casca[data-janela='custom'] .conteudo {
    grid-row: 2;
  }

  .casca[data-janela='custom'][data-variante='compacta'] .reprodutor {
    grid-row: 3;
  }

  .casca[data-janela='custom'][data-variante='completa'] .reprodutor {
    grid-row: 2;
  }
</style>
