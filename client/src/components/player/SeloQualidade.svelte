<script lang="ts">
  interface Propriedades {
    rotulo: string | null;
    tier?: string | null;
  }

  let { rotulo, tier = null }: Propriedades = $props();

  const TIERS = ['lossy', 'lossless', 'hi_res'] as const;

  const camada = $derived(TIERS.find((conhecido) => conhecido === tier) ?? null);
</script>

{#if rotulo}
  <span class="selo-qualidade" data-tier={camada ?? undefined}>
    <span class="ponto" aria-hidden="true"></span>
    {rotulo}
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
    --selo-cor: var(--tl-color-quality-lossless);
  }

  .selo-qualidade[data-tier='hi_res'] {
    --selo-cor: var(--tl-color-quality-hi-res);
  }

  .ponto {
    inline-size: calc(var(--tl-space-xs) + var(--tl-space-xxs));
    block-size: calc(var(--tl-space-xs) + var(--tl-space-xxs));
    border-radius: var(--tl-radius-pill);
    background-color: currentColor;
  }
</style>
