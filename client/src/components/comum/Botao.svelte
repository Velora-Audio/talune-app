<script lang="ts">
  import type { Snippet } from 'svelte';

  export type VarianteBotao = 'secundario' | 'primario' | 'perigo';

  interface Propriedades {
    variante?: VarianteBotao;
    autofocus?: boolean;
    desabilitado?: boolean;
    rotulo?: string | null;
    aoClicar?: ((evento: MouseEvent) => void) | null;
    children: Snippet;
  }

  let {
    variante = 'secundario',
    autofocus = false,
    desabilitado = false,
    rotulo = null,
    aoClicar = null,
    children,
  }: Propriedades = $props();
</script>

<!-- svelte-ignore a11y_autofocus -->
<button
  type="button"
  class="botao"
  data-variante={variante}
  {autofocus}
  disabled={desabilitado}
  aria-label={rotulo}
  onclick={aoClicar}
>
  {@render children()}
</button>

<style>
  .botao {
    display: inline flex;
    align-items: center;
    justify-content: center;
    min-block-size: var(--tl-size-control-height-desktop);
    padding-inline: var(--tl-space-lg);
    border: var(--tl-size-hairline) solid transparent;
    border-radius: var(--tl-radius-md);
    font-family: inherit;
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-semibold);
    text-wrap: pretty;
  }

  .botao[data-variante='secundario'] {
    border-color: var(--tl-color-border);
    background-color: var(--tl-color-surface);
    color: var(--tl-color-text-primary);

    &:hover:not(:disabled) {
      background-color: var(--tl-color-surface-overlay);
    }
  }

  .botao[data-variante='primario'] {
    background-color: var(--tl-color-text-primary);
    color: var(--tl-color-background);

    &:hover:not(:disabled) {
      background-color: color-mix(in oklab, var(--tl-color-text-primary) 84%, var(--tl-color-text-secondary));
    }
  }

  .botao[data-variante='perigo'] {
    background-color: var(--tl-color-danger);
    color: var(--tl-color-background);

    &:hover:not(:disabled) {
      background-color: color-mix(in oklab, var(--tl-color-danger) 84%, var(--tl-color-text-primary));
    }
  }

  .botao:disabled {
    opacity: var(--tl-opacity-disabled);
    cursor: not-allowed;
  }

  @media (pointer: coarse) {
    .botao {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .botao {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        border-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        opacity var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
