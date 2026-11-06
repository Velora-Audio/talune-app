<script lang="ts">
  import PlayerBar from './PlayerBar.svelte';

  interface Propriedades {
    variante?: 'completa';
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
</style>
