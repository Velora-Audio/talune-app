<script lang="ts">
  import type { VarianteTocador } from '../../lib/ipc/modoTocador.svelte';
  import PlayerBar from './PlayerBar.svelte';

  interface Propriedades {
    variante?: Exclude<VarianteTocador, 'compacta'>;
  }

  let { variante = 'completa' }: Propriedades = $props();
</script>

<div class="flutuante" data-variante={variante}>
  <PlayerBar {variante} />
</div>

<style>
  .flutuante {
    container: flutuante / inline-size;
    display: block flex;
    justify-content: center;
    padding-block: var(--tl-space-md);
    padding-inline: var(--tl-space-lg);
  }

  .flutuante[data-variante='sobreposta'] {
    padding-block-end: var(--tl-space-xxl);
  }
</style>
