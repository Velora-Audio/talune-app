<script lang="ts">
  let { params }: { params?: { id?: string } } = $props();
</script>

<section class="rota" aria-labelledby="detail-title">
  <h1 id="detail-title" data-focus-key="route-detail" tabindex="-1">Detalhe</h1>
  <p class="nota-rota">Rota do shell. Nenhuma entidade foi carregada.</p>
  {#if params?.id}
    <p class="nota-rota">Identificador recebido: {params.id}</p>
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
