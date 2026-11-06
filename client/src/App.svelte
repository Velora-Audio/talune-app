<script lang="ts">
  import { onMount } from 'svelte';
  import Router from 'svelte-spa-router';
  import BarraNav from './components/nav/BarraNav.svelte';
  import PlayerBar from './components/player/PlayerBar.svelte';
  import PlayerFlutuante from './components/player/PlayerFlutuante.svelte';
  import Sidebar from './components/Sidebar.svelte';
  import {
    authStatus,
    libraryList,
    onQueueStatus,
    playerSeek,
    playerVolume,
    queueGet,
    queueNext,
    queuePause,
    queuePlay,
    queuePrevious,
    queueSet,
    queueShuffle,
    queueStatus,
    queueUnshuffle,
    repeatSet,
  } from './lib/ipc/commands';
  import { sessaoAuth } from './lib/ipc/sessaoAuth.svelte';
  import { ehFlutuante, modoTocador } from './lib/ipc/modoTocador.svelte';
  import { rememberFocus, restoreFocus } from './lib/router/focus';
  import { routes } from './lib/router/routes';
  import { setTocador, Tocador } from './lib/tocador/Tocador.svelte';

  const tocador = new Tocador({
    agoraMs: () => performance.now(),
    agendar: (atrasoMs, acao) => {
      const id = setTimeout(acao, atrasoMs);
      return () => clearTimeout(id);
    },
    status: queueStatus,
    fila: queueGet,
    play: queuePlay,
    pause: queuePause,
    next: queueNext,
    previous: queuePrevious,
    seek: playerSeek,
    volume: playerVolume,
    shuffle: () => queueShuffle(),
    unshuffle: queueUnshuffle,
    repeat: repeatSet,
    biblioteca: libraryList,
    definirFila: queueSet,
    assinar: onQueueStatus,
  });
  setTocador(tocador);

  let logada = $derived(sessaoAuth.logada);
  let nome = $derived(sessaoAuth.nome);
  let variante = $derived(modoTocador.variante);
  let flutuante = $derived(ehFlutuante(variante));

  onMount(() => {
    authStatus()
      .then((estado) => sessaoAuth.aplicar(estado))
      .catch(() => undefined);
  });

  $effect(() => {
    document.addEventListener('focusin', rememberFocus);
    return () => document.removeEventListener('focusin', rememberFocus);
  });
</script>

<div class="casca">
  <button
    type="button"
    class="tl-visualmente-oculto"
    onclick={() => document.getElementById('main')?.focus()}
  >
    Pular para o conteúdo
  </button>
  <div class="coluna-trilho">
    <Sidebar {logada} />
  </div>
  <div class="conteudo">
    <BarraNav {logada} {nome} rotulo="Navegação" />
    <main id="main" tabindex="-1">
      <Router {routes} onRouteLoaded={restoreFocus} restoreScrollState={true} />
    </main>
  </div>
  <section class="reprodutor" data-variante={variante} aria-label="Reprodutor">
    {#if flutuante}
      <PlayerFlutuante />
    {:else}
      <PlayerBar variante="compacta" />
    {/if}
  </section>
</div>

<style>
  .casca {
    display: block grid;
    grid-template-columns: auto minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr) auto;
    block-size: 100dvb;
    overflow: hidden;
  }

  .coluna-trilho {
    grid-column: 1;
    grid-row: 1;
    min-block-size: 0;
    overflow: hidden;
  }

  .conteudo {
    display: block grid;
    grid-column: 2;
    grid-row: 1;
    grid-template-rows: auto minmax(0, 1fr);
    min-block-size: 0;
    min-inline-size: 0;
    overflow: hidden;
  }

  main {
    inline-size: 100%;
    max-inline-size: var(--tl-size-content-max);
    padding-block: var(--tl-space-xl);
    padding-inline: var(--tl-size-page-padding);
    min-block-size: 0;
    overflow-block: auto;
    overscroll-behavior-block: contain;
    scrollbar-gutter: stable;
    scroll-padding-block-end: var(--tl-size-player-bar);
  }

  .reprodutor {
    position: sticky;
    inset-block-end: 0;
    z-index: var(--tl-z-sticky);
    grid-column: 1 / -1;
    grid-row: 2;
    min-inline-size: 0;
  }

  .reprodutor[data-variante='compacta'] {
    background-color: var(--tl-color-surface);
  }

  .reprodutor[data-variante='completa'] {
    pointer-events: none;
  }
</style>
