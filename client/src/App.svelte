<script lang="ts">
  import Router from 'svelte-spa-router';
  import { routes } from './lib/router/routes';
  import { rememberFocus, restoreFocus } from './lib/router/focus';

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
  <header class="cabecalho">
    <a class="marca" href="#/">Talune</a>
    <nav class="navegacao" aria-label="Principal">
      <a href="#/">Início</a>
      <a href="#/auth">Login</a>
      <a href="#/search">Buscar</a>
      <a href="#/library">Biblioteca</a>
      <a href="#/queue">Fila</a>
      <a href="#/settings">Ajustes</a>
    </nav>
  </header>
  <main id="main" tabindex="-1">
    <Router {routes} onRouteLoaded={restoreFocus} restoreScrollState={true} />
  </main>
  <footer class="rodape">
    <p>Base mínima do shell Talune.</p>
  </footer>
</div>

<style>
  .casca {
    display: block grid;
    grid-template-rows: auto 1fr auto;
    min-block-size: 100dvh;
  }

  .cabecalho {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xl);
    min-block-size: var(--tl-size-top-bar);
    padding-inline: var(--tl-size-page-padding);
    border-block-end: var(--tl-size-hairline) solid var(--tl-color-border);
  }

  .marca {
    font-size: var(--tl-type-title-size);
    font-weight: var(--tl-type-title-weight);
    letter-spacing: var(--tl-type-title-tracking);
  }

  .navegacao {
    display: block flex;
    flex-wrap: wrap;
    gap: var(--tl-space-lg);
    color: var(--tl-color-text-secondary);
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
