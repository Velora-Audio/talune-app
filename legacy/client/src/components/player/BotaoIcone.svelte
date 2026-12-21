<script lang="ts">
  import Icone, { type NomeGlifo } from '../Icone.svelte';

  interface Propriedades {
    rotulo: string;
    nome: NomeGlifo;
    foco: string;
    desabilitado?: boolean;
    motivo?: string;
    pressionado?: boolean;
    expandido?: boolean;
    destaque?: boolean;
    acento?: boolean;
    aoAcionar: () => void;
  }

  let {
    rotulo,
    nome,
    foco,
    desabilitado = false,
    motivo,
    pressionado,
    expandido,
    destaque = false,
    acento = false,
    aoAcionar,
  }: Propriedades = $props();
</script>

<button
  type="button"
  class={['botao-icone', destaque && 'botao-tocar', acento && 'botao-acento']}
  data-focus-key={foco}
  aria-label={rotulo}
  aria-pressed={pressionado}
  aria-expanded={expandido}
  disabled={desabilitado}
  aria-disabled={desabilitado ? 'true' : undefined}
  title={desabilitado ? motivo : undefined}
  onclick={() => aoAcionar()}
>
  <Icone {nome} preenchido tamanho={destaque ? 'grande' : 'padrao'} />
</button>

<style>
  .botao-icone {
    display: block grid;
    place-items: center;
    flex: none;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);

    &:hover:not(:disabled) {
      background: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:active:not(:disabled) {
      background: var(--tl-color-overlay-pressed);
    }

    &[aria-pressed='true'] {
      background: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &[aria-pressed='true']:hover:not(:disabled) {
      background: var(--tl-color-overlay-pressed);
      color: var(--tl-color-text-primary);
    }

    &:disabled {
      opacity: var(--tl-opacity-disabled);
      cursor: not-allowed;
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .botao-icone {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }

  .botao-acento,
  .botao-acento[aria-pressed='true'] {
    color: var(--tl-accent-efetivo);
  }

  .botao-tocar {
    inline-size: var(--tl-size-control-height-mobile);
    block-size: var(--tl-size-control-height-mobile);
    border-radius: var(--tl-radius-md);
    background: transparent;
    color: var(--tl-color-text-primary);

    &:hover:not(:disabled) {
      background: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:active:not(:disabled) {
      background: var(--tl-color-overlay-pressed);
    }

    &:disabled {
      color: var(--tl-color-disabled-text);
      opacity: var(--tl-opacity-disabled);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .botao-tocar:hover:not(:disabled) {
      scale: 1.04;
    }
  }
</style>
