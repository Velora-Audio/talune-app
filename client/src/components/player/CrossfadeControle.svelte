<script module lang="ts">
  import type { Dicionario } from '../../lib/i18n/dicionario';
  import { t as traduzir } from '../../lib/i18n/dicionario';
  import type { Idioma } from '../../lib/i18n/idioma.svelte';

  export const CROSSFADE_PASSO_MS = 500;
  export const CROSSFADE_MAXIMO_MS = 12000;

  export function rotuloCrossfade(ms: number, dicio: Dicionario, idioma: Idioma): string {
    if (ms <= 0) return traduzir(dicio, 'crossfade.desligado');
    const segundos = (ms / 1000).toFixed(1);
    const texto = idioma === 'en' ? segundos : segundos.replace('.', ',');
    return traduzir(dicio, 'crossfade.valor', { s: texto });
  }
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import { playerCrossfadeGet, playerCrossfadeSet } from '../../lib/ipc/commands';
  import { dicionarioAtivo, idiomaAtual, t } from '../../lib/i18n/index';

  interface Propriedades {
    desabilitado?: boolean;
  }

  let { desabilitado = false }: Propriedades = $props();

  let ms = $state(0);
  let erro = $state<string | null>(null);

  const dicio = $derived(dicionarioAtivo());
  const travado = $derived(desabilitado);
  const rotulo = $derived(rotuloCrossfade(ms, dicio, idiomaAtual.atual));

  onMount(() => {
    void carregar();
  });

  async function carregar(): Promise<void> {
    erro = null;
    try {
      ms = (await playerCrossfadeGet()).ms;
    } catch {
      erro = t(dicio, 'crossfade.erro');
    }
  }

  function aoMudar(evento: Event): void {
    const alvo = evento.currentTarget;
    if (!(alvo instanceof HTMLInputElement)) return;
    const valor = Number.parseInt(alvo.value, 10);
    if (Number.isNaN(valor)) return;
    ms = valor;
    erro = null;
    void playerCrossfadeSet(valor).catch(() => {
      erro = t(dicio, 'crossfade.erro');
    });
  }
</script>

<div class="crossfade">
  <p class="titulo">{t(dicio, 'crossfade.titulo')}</p>
  <p class="descricao">{t(dicio, 'crossfade.descricao')}</p>
  <div class="linha">
    <input
      class="slider"
      type="range"
      min="0"
      max={CROSSFADE_MAXIMO_MS}
      step={CROSSFADE_PASSO_MS}
      value={ms}
      disabled={travado}
      aria-label={t(dicio, 'crossfade.rotulo')}
      onchange={aoMudar}
    />
    <output class="caixa" aria-live="polite">{rotulo}</output>
  </div>
  {#if travado}
    <p class="nota">{t(dicio, 'crossfade.bitperfect')}</p>
  {/if}
  {#if erro !== null}
    <p class="erro" role="alert">{erro}</p>
  {/if}
</div>

<style>
  .crossfade {
    display: block grid;
    gap: var(--tl-space-xs);
  }

  .titulo {
    margin: var(--tl-space-none);
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-semibold);
  }

  .descricao {
    margin: var(--tl-space-none);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
  }

  .linha {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-md);
  }

  .slider {
    flex: 1 1 auto;
    min-inline-size: var(--tl-space-none);
    accent-color: var(--tl-color-accent);

    &:disabled {
      opacity: var(--tl-opacity-disabled);
    }
  }

  .caixa {
    min-inline-size: var(--tl-size-cover-player);
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-sm);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-primary);
    font-family: var(--tl-type-numeric-font);
    font-size: var(--tl-type-numeric-size);
    font-variant-numeric: var(--tl-type-numeric-variant);
    text-align: center;
  }

  .nota {
    margin: var(--tl-space-none);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
  }

  .erro {
    margin: var(--tl-space-none);
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
  }
</style>
