<script lang="ts">
  interface Propriedades {
    rotulo: string | null;
  }

  let { rotulo }: Propriedades = $props();
</script>

{#if rotulo}
  <span class="selo-qualidade">{rotulo}</span>
{/if}

<style>
  .selo-qualidade {
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    white-space: nowrap;
  }
</style>
