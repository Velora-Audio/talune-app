<script module lang="ts">
  import type { Dicionario } from '../../lib/i18n/dicionario';
  import { ptBR } from '../../lib/i18n/pt-BR';
  import { t as traduzir } from '../../lib/i18n/dicionario';
  export interface ItemFila {
    id: string;
    titulo: string;
    artista?: string | null;
    duracaoMs?: number | null;
    numero?: number | null;
  }

  export function rotuloTotal(
    total: number | null | undefined,
    dicio?: Dicionario | null,
  ): string | null {
    if (typeof total !== 'number' || !Number.isFinite(total)) return null;
    const inteiro = Math.trunc(total);
    if (inteiro < 0) return null;
    const base = dicio ?? ptBR;
    return inteiro === 1
      ? traduzir(base, 'player.contagem.uma')
      : traduzir(base, 'player.contagem.outras', { n: inteiro });
  }
</script>

<script lang="ts">
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import LinhaFaixa from './LinhaFaixa.svelte';
  import Vazio from './Vazio.svelte';

  interface Propriedades {
    titulo: string;
    total?: number | null;
    origem?: string | null;
    itens: ItemFila[];
    faixaAtualId?: string | null;
    aoTocarFaixa: (id: string) => void;
  }

  let {
    titulo,
    total = null,
    origem = null,
    itens,
    faixaAtualId = null,
    aoTocarFaixa,
  }: Propriedades = $props();

  const idTitulo = $props.id();

  const dicio = $derived(dicionarioAtivo());
  let totalTexto = $derived(rotuloTotal(total, dicio));
  let origemTexto = $derived(origem?.trim() ?? '');
</script>

<section class="fila" aria-labelledby={idTitulo}>
  <header class="cabecalho">
    <h2 class="titulo" id={idTitulo}>{titulo}</h2>
    {#if totalTexto !== null}
      <span class="contagem">{totalTexto}</span>
    {/if}
  </header>

  {#if origemTexto !== ''}
    <p class="origem">
      <span class="origem-rotulo">{t(dicio, 'comum.tocando-de')}</span>
      <span class="origem-nome">{origemTexto}</span>
    </p>
  {/if}

  {#if itens.length === 0}
    <div class="vazio-fila">
      <Vazio titulo={t(dicio, 'comum.fila-vazia')} corpo={t(dicio, 'comum.fila-vazia-corpo')} />
    </div>
  {:else}
    <ul class="lista">
      {#each itens as item, indice (item.id)}
        <li class="item">
          <LinhaFaixa
            id={item.id}
            titulo={item.titulo}
            numero={item.numero ?? indice + 1}
            artista={item.artista ?? null}
            duracaoMs={item.duracaoMs ?? null}
            tocando={item.id === faixaAtualId}
            aoTocar={aoTocarFaixa}
          />
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .fila {
    display: block grid;
    grid-template-rows: auto auto minmax(0, 1fr);
    inline-size: 100%;
    min-inline-size: 0;
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-lg);
    background: color-mix(in oklab, var(--tl-color-surface) 42%, var(--tl-color-background));
    overflow: hidden;
  }

  .cabecalho {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    min-block-size: var(--tl-size-queue-header);
    padding-inline: var(--tl-space-lg) var(--tl-space-sm);
    border-block-end: var(--tl-size-hairline) solid var(--tl-color-border);
  }

  .titulo {
    font-size: var(--tl-type-body-size);
    font-weight: var(--tl-type-weight-semibold);
  }

  .contagem {
    color: var(--tl-color-text-muted);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
  }

  .origem {
    display: block grid;
    gap: var(--tl-space-xxs);
    padding-inline: var(--tl-space-lg);
    padding-block: var(--tl-space-md);
    border-block-end: var(--tl-size-hairline) solid var(--tl-color-border);
  }

  .origem-rotulo {
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-label-size);
    font-weight: var(--tl-type-label-weight);
    letter-spacing: var(--tl-type-label-tracking);
    text-transform: var(--tl-type-label-transform);
  }

  .origem-nome {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
  }

  .lista {
    display: block grid;
    align-content: start;
    gap: var(--tl-space-xxs);
    min-block-size: 0;
    padding-block: var(--tl-space-sm);
    padding-inline: var(--tl-space-sm);
    overflow: auto;
  }

  .vazio-fila {
    padding-inline: var(--tl-space-lg);
  }
</style>
