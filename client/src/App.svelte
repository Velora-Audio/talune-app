<script lang="ts">
  import Router from 'svelte-spa-router';
  import { routes } from './lib/router/routes';
  import { rememberFocus, restoreFocus } from './lib/router/focus';

  $effect(() => {
    document.addEventListener('focusin', rememberFocus);
    return () => document.removeEventListener('focusin', rememberFocus);
  });
</script>

<div class="shell">
  <header class="shell-header">
    <a class="shell-brand" href="#/">Talune</a>
    <nav class="shell-nav" aria-label="Principal">
      <a href="#/">Início</a>
      <a href="#/auth">Login</a>
      <a href="#/search">Buscar</a>
      <a href="#/library">Biblioteca</a>
      <a href="#/queue">Fila</a>
      <a href="#/settings">Ajustes</a>
    </nav>
  </header>
  <main id="main">
    <Router {routes} onRouteLoaded={restoreFocus} restoreScrollState={true} />
  </main>
  <footer class="shell-footer">
    <p>Base mínima do shell Talune.</p>
  </footer>
</div>
