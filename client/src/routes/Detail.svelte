<script lang="ts">
  import { router } from 'svelte-spa-router';

  let { params }: { params?: { id?: string } } = $props();

  const tipo = $derived(new URLSearchParams(router.querystring ?? '').get('tipo'));
</script>

<section class="rota" aria-labelledby="detail-title">
  <h1 id="detail-title" data-focus-key="route-detail" tabindex="-1">Detalhe</h1>
  <p class="nota-rota">Rota do shell. Nenhuma entidade foi carregada.</p>
  {#if params?.id}
    <p class="nota-rota">Identificador recebido: {params.id}</p>
  {/if}
  {#if tipo}
    <p class="nota-rota">Tipo recebido: {tipo}</p>
  {/if}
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
