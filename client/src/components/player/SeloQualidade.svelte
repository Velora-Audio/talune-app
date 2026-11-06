<script lang="ts">
  interface Propriedades {
    rotulo: string | null;
    tier: string | null;
  }

  let { rotulo, tier }: Propriedades = $props();

  const TIERS = ['lossy', 'lossless', 'hi_res'] as const;

  const camada = $derived(TIERS.find((conhecido) => conhecido === tier) ?? null);
</script>

{#if rotulo}
  <span class="selo-qualidade" data-tier={camada ?? undefined}>{rotulo}</span>
{/if}

<style>
  .selo-qualidade {
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-badge-size);
    font-weight: var(--tl-type-badge-weight);
    letter-spacing: var(--tl-type-badge-tracking);
    line-height: var(--tl-type-badge-line-height);
    text-transform: var(--tl-type-badge-transform);
    white-space: nowrap;
  }

  .selo-qualidade[data-tier='lossy'] {
    border-color: var(--tl-color-quality-low-stroke);
    background-color: var(--tl-color-quality-low-tint);
    color: var(--tl-color-quality-low);
  }

  .selo-qualidade[data-tier='lossless'] {
    border-color: var(--tl-color-quality-lossless-stroke);
    background-color: var(--tl-color-quality-lossless-tint);
    color: var(--tl-color-quality-lossless);
  }

  .selo-qualidade[data-tier='hi_res'] {
    border-color: var(--tl-color-quality-hi-res-stroke);
    background-color: var(--tl-color-quality-hi-res-tint);
    color: var(--tl-color-quality-hi-res);
  }
</style>
