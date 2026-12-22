<script lang="ts">
  import Icone from '../Icone.svelte';

  interface Propriedades {
    sentido: 'voltar' | 'avancar';
    rotulo: string;
    aoClicar: () => void;
    controle?: string | null;
    desabilitado?: boolean;
  }

  let { sentido, rotulo, aoClicar, controle = null, desabilitado = false }: Propriedades = $props();
</script>

<button
  type="button"
  class="seta"
  aria-label={rotulo}
  aria-controls={controle ?? undefined}
  disabled={desabilitado}
  onclick={aoClicar}
>
  <Icone nome={sentido} />
</button>

<style>
  .seta {
    display: inline flex;
    align-items: center;
    justify-content: center;
    inline-size: calc(
      var(--tl-size-explore-chip) - var(--tl-space-sm) - var(--tl-size-hairline) -
        var(--tl-size-hairline)
    );
    block-size: calc(
      var(--tl-size-explore-chip) - var(--tl-space-sm) - var(--tl-size-hairline) -
        var(--tl-size-hairline)
    );
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-secondary);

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
      color: var(--tl-color-disabled-text);
      opacity: var(--tl-opacity-disabled);
      cursor: default;
      pointer-events: none;
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .seta {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
