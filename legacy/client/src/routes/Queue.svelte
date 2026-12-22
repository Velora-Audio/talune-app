<script lang="ts">
  import { dicionarioAtivo, t } from '../lib/i18n/index';

  const dicio = $derived(dicionarioAtivo());
</script>

<section class="rota" aria-labelledby="queue-title">
  <h1 id="queue-title" data-focus-key="route-queue" tabindex="-1">{t(dicio, 'fila.titulo')}</h1>
  <p class="nota-rota">
    {t(dicio, 'fila.nota')}
  </p>
</section>

<style>
  .rota {
    display: block grid;
    gap: var(--tl-space-lg);
  }

  .nota-rota {
    color: var(--tl-color-text-secondary);
  }
</style>
