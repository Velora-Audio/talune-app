<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Propriedades {
    id: string;
    titulo: string;
    descricao?: string | null;
    children: Snippet;
  }

  let { id, titulo, descricao = null, children }: Propriedades = $props();

  const tituloId = $derived(`${id}-titulo`);
</script>

<section class="secao" {id} aria-labelledby={tituloId} tabindex="-1">
  <header class="cabecalho">
    <h2 class="titulo" id={tituloId}>{titulo}</h2>
    {#if descricao}
      <p class="descricao">{descricao}</p>
    {/if}
  </header>

  <div class="corpo">
    {@render children()}
  </div>
</section>

<style>
  .secao {
    display: block grid;
    gap: var(--tl-space-md);
    scroll-margin-block-start: var(--tl-space-xxl);

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
      border-radius: var(--tl-radius-md);
    }
  }

  .cabecalho {
    display: block grid;
    gap: var(--tl-space-xs);
  }

  .titulo {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-size-heading);
    font-weight: var(--tl-type-weight-semibold);
    line-height: var(--tl-type-heading-line-height);
    letter-spacing: var(--tl-type-heading-tracking);
    text-wrap: balance;
  }

  .descricao {
    max-inline-size: 60ch;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }

  .corpo {
    display: block grid;
    gap: var(--tl-space-md);
    padding: var(--tl-space-lg);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-lg);
    background-color: var(--tl-color-surface);

    > :global(* + *) {
      padding-block-start: var(--tl-space-md);
      border-block-start: var(--tl-size-hairline) solid var(--tl-color-border);
    }
  }
</style>
