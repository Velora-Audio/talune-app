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
  <main id="main">
    <Router {routes} onRouteLoaded={restoreFocus} restoreScrollState={true} />
  </main>
  <footer class="rodape">
    <p>Base mínima do shell Talune.</p>
  </footer>
</div>
