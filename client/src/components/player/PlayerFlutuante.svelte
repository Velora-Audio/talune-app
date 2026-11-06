<script lang="ts">
  import { getTocador } from '../../lib/tocador/Tocador.svelte';
  import { estadoCaixa } from './estadoCaixa';
  import PlayerBar from './PlayerBar.svelte';

  interface Propriedades {
    variante?: 'flutuante' | 'barra';
  }

  let { variante = 'flutuante' }: Propriedades = $props();

  const tocador = getTocador();
  const estado = $derived(estadoCaixa(tocador.tocando, tocador.faixaId));
</script>

{#snippet caixa()}
  <PlayerBar {variante} />
{/snippet}

<div class="flutuante" data-variante={variante} data-estado={estado}>
  {@render caixa()}
</div>

<style>
  .flutuante {
    container: flutuante / inline-size;
    display: block flex;
    justify-content: center;
    padding-block: var(--tl-space-md);
    padding-inline: var(--tl-space-lg);
  }

  .flutuante[data-estado='idle'] {
    padding-block: var(--tl-space-sm);
  }
</style>
