<script lang="ts">
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import { seloDeQualidade } from '../../lib/configuracoes/preferenciaLocal.svelte';
  import { tierConhecido } from '../../lib/tocador/qualidades';

  interface Propriedades {
    rotulo: string | null;
    tier?: string | null;
    aoAbrir?: (() => void) | null;
    aberto?: boolean | null;
    carregando?: boolean;
  }

  let { rotulo, tier = null, aoAbrir = null, aberto = null, carregando = false }: Propriedades = $props();

  const camada = $derived(tierConhecido(tier));
  const dicio = $derived(dicionarioAtivo());
</script>

{#if rotulo && seloDeQualidade.ligado}
  {#if aoAbrir}
    <button
      type="button"
      class="selo-qualidade"
      data-tier={camada ?? undefined}
      aria-label={t(dicio, 'player.qualidade.selo', { rotulo })}
      aria-haspopup="dialog"
      aria-expanded={aberto ?? undefined}
      data-focus-key="tocador-qualidade"
      onclick={() => aoAbrir?.()}
    >
      <span class="ponto" aria-hidden="true"></span>
      {rotulo}
    </button>
  {:else}
    <span class="selo-qualidade" data-tier={camada ?? undefined}>
      <span class="ponto" aria-hidden="true"></span>
      {rotulo}
    </span>
  {/if}
{:else if carregando && seloDeQualidade.ligado}
  <span class="selo-qualidade selo-reserva" aria-hidden="true">
    <span class="ponto" aria-hidden="true"></span>
    &nbsp;
  </span>
{/if}

<style>
  .selo-qualidade {
    --selo-cor: var(--tl-color-text-secondary);

    display: inline flex;
    align-items: center;
    gap: var(--tl-space-xs);
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid color-mix(in oklab, var(--selo-cor) 50%, transparent);
    border-radius: var(--tl-radius-pill);
    background-color: color-mix(in oklab, var(--selo-cor) 10%, transparent);
    color: var(--selo-cor);
    font-size: var(--tl-type-badge-size);
    font-weight: var(--tl-type-badge-weight);
    letter-spacing: var(--tl-type-badge-tracking);
    line-height: var(--tl-type-badge-line-height);
    text-transform: var(--tl-type-badge-transform);
    white-space: nowrap;
  }

  .selo-qualidade[data-tier='lossy'] {
    --selo-cor: var(--tl-color-quality-low);
  }

  .selo-qualidade[data-tier='lossless'] {
    --selo-cor: var(--tl-accent-efetivo);
  }

  .selo-qualidade[data-tier='hi_res'] {
    --selo-cor: var(--tl-color-quality-hi-res);
  }

  .selo-qualidade[data-tier='hi_res_192'] {
    --selo-cor: color-mix(in oklab, var(--tl-color-quality-hi-res) 58%, var(--tl-color-danger));
  }

  .selo-qualidade.selo-reserva {
    --selo-cor: var(--tl-color-text-muted);
    min-inline-size: calc(var(--tl-space-xxxl) + var(--tl-space-md));
    justify-content: center;
    background-color: var(--tl-color-surface-overlay);
    border-color: transparent;
    color: transparent;
    pointer-events: none;
  }

  button.selo-qualidade {
    font-family: inherit;
    cursor: pointer;

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .ponto {
    inline-size: calc(var(--tl-space-xs) + var(--tl-space-xxs));
    block-size: calc(var(--tl-space-xs) + var(--tl-space-xxs));
    border-radius: var(--tl-radius-pill);
    background-color: currentColor;
  }
</style>
