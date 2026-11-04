<script lang="ts">
  let { params }: { params?: { id?: string } } = $props();
</script>

<section class="route" aria-labelledby="detail-title">
  <h1 id="detail-title" class="route-title" data-focus-key="route-detail" tabindex="-1">Detalhe</h1>
  <p class="route-note">Rota do shell. Nenhuma entidade foi carregada.</p>
  {#if params?.id}
    <p class="route-note">Identificador recebido: {params.id}</p>
  {/if}
</section>
