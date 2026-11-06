<script lang="ts">
  import Icone from '../Icone.svelte';

  interface Propriedades {
    trackId: string;
    origem: string | null;
  }

  let { trackId, origem }: Propriedades = $props();

  const vazio = $derived(trackId === '');
</script>

<div class="agora">
  <div class="capa" aria-hidden="true">
    <Icone nome="musica" />
  </div>
  <div class="faixa-texto" aria-live="polite" aria-atomic="true">
    <p class="titulo" title={vazio ? undefined : trackId}>{vazio ? 'Nada tocando' : trackId}</p>
    {#if origem}
      <p class="origem" title={origem}>{origem}</p>
    {/if}
  </div>
</div>

<style>
  .agora {
    display: block grid;
    grid-template-columns: var(--tl-size-cover-player) minmax(0, 1fr);
    align-items: center;
    gap: var(--tl-space-md);
    min-inline-size: 0;
  }

  .capa {
    display: block grid;
    place-items: center;
    inline-size: var(--tl-size-cover-player);
    block-size: var(--tl-size-cover-player);
    border-radius: var(--tl-radius-md);
    background: var(--tl-color-surface-raised);
    color: var(--tl-color-text-muted);
  }

  .faixa-texto {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .titulo {
    overflow: hidden;
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    text-overflow: ellipsis;
    text-wrap: balance;
    white-space: nowrap;
  }

  .origem {
    overflow: hidden;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
