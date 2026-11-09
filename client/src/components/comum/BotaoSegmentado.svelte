<script lang="ts">
  import Icone, { type NomeGlifo } from '../Icone.svelte';

  interface Propriedades {
    aoClicar: () => void;
    texto?: string | null;
    icone?: NomeGlifo | null;
    id?: string;
    rotulo?: string;
    papel?: 'tab' | null;
    selecionado?: boolean;
    controle?: string | null;
    indice?: number;
    desabilitado?: boolean;
  }

  let {
    aoClicar,
    texto = null,
    icone = null,
    id = undefined,
    rotulo = undefined,
    papel = null,
    selecionado = false,
    controle = null,
    indice = undefined,
    desabilitado = false,
  }: Propriedades = $props();
</script>

<button
  type="button"
  class="segmentado-botao"
  {id}
  role={papel ?? undefined}
  aria-label={rotulo}
  aria-selected={papel === 'tab' ? selecionado : undefined}
  aria-controls={controle ?? undefined}
  tabindex={indice}
  disabled={desabilitado}
  onclick={aoClicar}
>
  {#if icone}
    <Icone nome={icone} tamanho="pequeno" />
  {/if}{texto}
</button>

<style>
  .segmentado-botao {
    display: inline flex;
    align-items: center;
    justify-content: center;
    gap: var(--tl-space-xs);
    min-block-size: var(--tl-size-control-height-desktop);
    padding-inline: var(--tl-space-md);
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    line-height: var(--tl-type-body-small-line-height);
    white-space: nowrap;

    &:hover:not(:disabled) {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
      color: var(--tl-color-text-primary);
    }

    &:disabled {
      opacity: var(--tl-opacity-disabled);
      cursor: default;
    }

    &[aria-selected='true'] {
      background-color: var(--tl-color-accent-tint);
      color: var(--tl-color-accent);
    }
  }

  @media (pointer: coarse) {
    .segmentado-botao {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .segmentado-botao {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
