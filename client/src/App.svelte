<script lang="ts">
  import Router from 'svelte-spa-router';
  import { routes } from './lib/router/routes';
  import { rememberFocus, restoreFocus } from './lib/router/focus';

  $effect(() => {
    document.addEventListener('focusin', rememberFocus);
    return () => document.removeEventListener('focusin', rememberFocus);
  });
</script>

<main id="main">
  <Router {routes} onRouteLoaded={restoreFocus} restoreScrollState={true} />
</main>
