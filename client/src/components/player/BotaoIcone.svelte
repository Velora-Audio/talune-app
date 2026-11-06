<script lang="ts">
  import Icone, { type NomeGlifo } from '../Icone.svelte';

  interface Propriedades {
    rotulo: string;
    nome: NomeGlifo;
    foco: string;
    desabilitado?: boolean;
    motivo?: string;
    pressionado?: boolean;
    destaque?: boolean;
    aoAcionar: () => void;
  }

  let {
    rotulo,
    nome,
    foco,
    desabilitado = false,
    motivo,
    pressionado,
    destaque = false,
    aoAcionar,
  }: Propriedades = $props();
</script>

<button
  type="button"
  class={['botao-icone', destaque && 'botao-tocar']}
  data-focus-key={foco}
  aria-label={rotulo}
  aria-pressed={pressionado}
  disabled={desabilitado}
  aria-disabled={desabilitado ? 'true' : undefined}
  title={desabilitado ? motivo : undefined}
  onclick={() => aoAcionar()}
>
  <Icone {nome} />
</button>

<style>
  .botao-icone {
    display: block grid;
    place-items: center;
    flex: none;
    inline-size: var(--tl-size-control-height-desktop);
    block-size: var(--tl-size-control-height-desktop);
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-secondary);

    &:hover:not(:disabled) {
      background: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:disabled {
      opacity: var(--tl-opacity-disabled);
      cursor: not-allowed;
    }
  }

  .botao-tocar {
    inline-size: var(--tl-size-control-height-mobile);
    block-size: var(--tl-size-control-height-mobile);
    background: var(--tl-color-text-primary);
    color: var(--tl-color-background);

    &:hover:not(:disabled) {
      background: var(--tl-color-text-primary);
      color: var(--tl-color-background);
    }

    &:disabled {
      background: var(--tl-color-disabled-surface);
      color: var(--tl-color-disabled-text);
      opacity: 1;
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .botao-tocar:hover:not(:disabled) {
      scale: 1.04;
    }
  }
</style>
