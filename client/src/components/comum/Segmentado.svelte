<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Propriedades {
    rotulo: string;
    papel?: 'tablist' | 'group';
    aoTeclar?: ((evento: KeyboardEvent) => void) | null;
    children: Snippet;
  }

  let { rotulo, papel = 'tablist', aoTeclar = null, children }: Propriedades = $props();
</script>

<div
  class="segmentado"
  role={papel}
  aria-label={rotulo}
  onkeydown={aoTeclar}
>
  {@render children()}
</div>

<style>
  .segmentado {
    display: inline flex;
    align-items: center;
    justify-self: start;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
    padding: var(--tl-space-xxs);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-surface-raised);
  }
</style>
