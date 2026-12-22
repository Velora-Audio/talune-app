<script lang="ts">
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  interface Propriedades {
    rotulo: string;
    texto?: string | null;
    href?: string | null;
    aoClicar?: (() => void) | null;
    expandido?: boolean | null;
  }

  let {
    rotulo,
    texto = null,
    href = null,
    aoClicar = null,
    expandido = null,
  }: Propriedades = $props();

  const dicio = $derived(dicionarioAtivo());
  const textoVisivel = $derived(texto ?? t(dicio, 'comum.ver-tudo'));
</script>

{#if href}
  <a class="ver-tudo" {href} aria-label={rotulo}>{textoVisivel}</a>
{:else}
  <button
    type="button"
    class="ver-tudo"
    aria-label={rotulo}
    aria-expanded={expandido ?? undefined}
    onclick={() => aoClicar?.()}
  >
    {textoVisivel}
  </button>
{/if}

<style>
  .ver-tudo {
    display: inline flex;
    flex: none;
    align-items: center;
    min-block-size: var(--tl-size-control-height-desktop);
    border: none;
    background-color: transparent;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    font-weight: var(--tl-type-weight-semibold);
    text-decoration: none;
    text-underline-offset: var(--tl-space-xxs);
    cursor: pointer;

    &:hover {
      color: var(--tl-color-text-primary);
      text-decoration: underline;
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
      color: var(--tl-color-text-primary);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .ver-tudo {
      transition: color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
