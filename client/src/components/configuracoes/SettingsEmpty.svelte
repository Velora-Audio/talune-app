<script lang="ts">
  import Icone, { type NomeGlifo } from '../Icone.svelte';
  import Botao from '../comum/Botao.svelte';

  interface Propriedades {
    titulo: string;
    corpo?: string | null;
    glifo?: NomeGlifo;
    acaoRotulo?: string | null;
    aoAcao?: (() => void) | null;
  }

  let {
    titulo,
    corpo = null,
    glifo = 'buscar',
    acaoRotulo = null,
    aoAcao = null,
  }: Propriedades = $props();

  const acaoVisivel = $derived((acaoRotulo?.trim().length ?? 0) > 0 && aoAcao !== null);
</script>

<div class="vazio">
  <span class="glifo" aria-hidden="true"><Icone nome={glifo} /></span>
  <p class="titulo">{titulo}</p>
  {#if corpo}
    <p class="corpo">{corpo}</p>
  {/if}
  {#if acaoVisivel}
    <Botao variante="secundario" aoClicar={aoAcao}>{acaoRotulo}</Botao>
  {/if}
</div>

<style>
  .vazio {
    display: block grid;
    justify-items: center;
    gap: var(--tl-space-sm);
    padding-block: var(--tl-space-lg);
    text-align: center;
    color: var(--tl-color-text-secondary);
  }

  .glifo {
    display: block grid;
    place-items: center;
    inline-size: calc(var(--tl-space-xl) + var(--tl-space-md));
    block-size: calc(var(--tl-space-xl) + var(--tl-space-md));
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-muted);
  }

  .titulo {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-semibold);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: balance;
  }

  .corpo {
    max-inline-size: 40ch;
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-wrap: pretty;
  }
</style>
