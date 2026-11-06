<script lang="ts">
  import Icone, { type NomeGlifo } from '../Icone.svelte';
  import Botao, { type VarianteBotao } from './Botao.svelte';

  interface Propriedades {
    titulo: string;
    corpo?: string | null;
    acaoRotulo?: string | null;
    aoAcao?: (() => void) | null;
    tom?: 'neutro' | 'erro';
    glifo?: NomeGlifo | null;
  }

  let {
    titulo,
    corpo = null,
    acaoRotulo = null,
    aoAcao = null,
    tom = 'neutro',
    glifo = null,
  }: Propriedades = $props();

  let corpoVisivel = $derived((corpo?.trim().length ?? 0) > 0);
  let acaoVisivel = $derived((acaoRotulo?.trim().length ?? 0) > 0 && aoAcao !== null);
  let glifoVisivel: NomeGlifo = $derived(glifo ?? (tom === 'erro' ? 'aviso' : 'buscar'));
  let variante: VarianteBotao = $derived(tom === 'erro' ? 'primario' : 'secundario');
</script>

<div class="vazio" data-tom={tom}>
  <span class="glifo"><Icone nome={glifoVisivel} /></span>
  <p class="titulo">{titulo}</p>

  {#if corpoVisivel}
    <p class="corpo">{corpo}</p>
  {/if}

  {#if acaoVisivel}
    <Botao {variante} aoClicar={aoAcao}>{acaoRotulo}</Botao>
  {/if}
</div>

<style>
  .vazio {
    display: block grid;
    justify-items: center;
    gap: var(--tl-space-md);
    padding-block: var(--tl-space-xxl);
    text-align: center;
    color: var(--tl-color-text-secondary);
  }

  .glifo {
    display: block grid;
    place-items: center;
    inline-size: calc(var(--tl-space-xxl) + var(--tl-space-md));
    block-size: calc(var(--tl-space-xxl) + var(--tl-space-md));
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-muted);
  }

  .vazio[data-tom='erro'] .glifo {
    border-color: color-mix(in oklab, var(--tl-color-danger) 40%, var(--tl-color-border));
    color: var(--tl-color-danger);
  }

  .titulo {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-size-heading);
    font-weight: var(--tl-type-weight-semibold);
    line-height: var(--tl-type-heading-line-height);
    letter-spacing: var(--tl-type-heading-tracking);
    text-wrap: balance;
  }

  .corpo {
    max-inline-size: 60ch;
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }
</style>
