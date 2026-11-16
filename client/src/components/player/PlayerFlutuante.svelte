<script lang="ts">
  import PlayerPill from './PlayerPill.svelte';

  interface Propriedades {
    variante?: 'completa';
    sobre?: boolean;
  }

  let { variante = 'completa', sobre = false }: Propriedades = $props();
</script>

<div class="flutuante" data-variante={variante}>
  <PlayerPill {sobre} />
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
