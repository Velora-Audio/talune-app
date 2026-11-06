<script lang="ts">
  import { onMount } from 'svelte';
  import Router from 'svelte-spa-router';
  import BarraNav from './components/nav/BarraNav.svelte';
  import PlayerBar from './components/player/PlayerBar.svelte';
  import Sidebar from './components/Sidebar.svelte';
  import {
    authStatus,
    onQueueStatus,
    playerSeek,
    playerVolume,
    queueGet,
    queueNext,
    queuePause,
    queuePlay,
    queuePrevious,
    queueShuffle,
    queueStatus,
    queueUnshuffle,
  } from './lib/ipc/commands';
  import { sessaoAuth } from './lib/ipc/sessaoAuth.svelte';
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
    assinar: onQueueStatus,
  });
  setTocador(tocador);

  let logada = $derived(sessaoAuth.logada);
  let nome = $derived(sessaoAuth.nome);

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
  <Sidebar {logada} />
  <div class="conteudo">
    <BarraNav {logada} {nome} rotulo="Navegação" />
    <main id="main" tabindex="-1">
      <Router {routes} onRouteLoaded={restoreFocus} restoreScrollState={true} />
    </main>
    <footer class="rodape">
      <PlayerBar />
    </footer>
  </div>
</div>

<style>
  .casca {
    display: block grid;
    grid-template-columns: auto minmax(0, 1fr);
    min-block-size: 100dvb;
  }

  .conteudo {
    display: block grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    min-inline-size: 0;
  }

  main {
    inline-size: 100%;
    max-inline-size: var(--tl-size-content-max);
    padding-block: var(--tl-space-xl);
    padding-inline: var(--tl-size-page-padding);
  }

  .rodape {
    position: sticky;
    inset-block-end: 0;
    z-index: var(--tl-z-sticky);
    min-inline-size: 0;
    background-color: var(--tl-color-surface);
  }
</style>
