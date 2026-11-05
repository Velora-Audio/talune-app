<script lang="ts">
  import { onMount } from 'svelte';
  import Router from 'svelte-spa-router';
  import Sidebar from './components/Sidebar.svelte';
  import { routes } from './lib/router/routes';
  import { rememberFocus, restoreFocus } from './lib/router/focus';
  import { authStatus } from './lib/ipc/commands';

  let logada = $state(false);

  onMount(() => {
    authStatus()
      .then((estado) => {
        logada = estado.signedIn;
      })
      .catch(() => {
        logada = false;
      });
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
    <main id="main" tabindex="-1">
      <Router {routes} onRouteLoaded={restoreFocus} restoreScrollState={true} />
    </main>
    <footer class="rodape">
      <p>Base mínima do shell Talune.</p>
    </footer>
  </div>
</div>

<style>
  .casca {
    display: block grid;
    grid-template-columns: var(--tl-size-rail) minmax(0, 1fr);
    min-block-size: 100dvh;
  }

  .conteudo {
    display: block grid;
    grid-template-rows: minmax(0, 1fr) auto;
    min-inline-size: 0;
  }

  main {
    inline-size: 100%;
    max-inline-size: var(--tl-size-content-max);
    padding-block: var(--tl-space-xl);
    padding-inline: var(--tl-size-page-padding);
  }

  .rodape {
    padding-block: var(--tl-space-lg);
    padding-inline: var(--tl-size-page-padding);
    border-block-start: var(--tl-size-hairline) solid var(--tl-color-border);
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
  }
</style>
