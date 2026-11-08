<script module lang="ts">
  import type { TipoCartao } from './Cartao.svelte';

  export interface ItemTrilho {
    id: string;
    titulo: string;
    subtitulo?: string | null;
    imagemId?: string | null;
    tipo: TipoCartao;
    qualidade?: string | null;
    artistaId?: string | null;
    albumId?: string | null;
    explicito?: boolean | null;
  }

  export function calcularColunasDinamicas(larguraContainer: number, larguraViewport?: number): number {
    const larguraBase = (typeof larguraViewport === 'number' && larguraViewport > 0)
      ? larguraViewport
      : (typeof globalThis !== 'undefined' && globalThis.innerWidth > 0
          ? globalThis.innerWidth
          : (larguraContainer > 0 ? larguraContainer + 280 : 0));

    if (larguraBase <= 1520) return 5;
    if (larguraBase >= 1880) return 10;

    const fator = (larguraBase - 1520) / (1880 - 1520);
    return Math.min(10, Math.max(5, Math.round(5 + fator * 5)));
  }

  export function destinoFaixaNoAlbum(albumId: string, faixaId: string): string {
    return `#/detail/${albumId}?tipo=album&faixa=${faixaId}`;
  }

  export function calcularInicioMaximo(totalItens: number, colunas: number): number {
    if (totalItens <= 0 || colunas <= 0) return 0;
    return Math.max(0, totalItens - Math.max(1, colunas));
  }

  export function fatiarJanela(
    itens: readonly ItemTrilho[],
    inicio: number,
    colunas: number,
  ): ItemTrilho[] {
    const tamanho = Math.max(1, colunas);
    const comeco = Math.min(Math.max(0, inicio), calcularInicioMaximo(itens.length, tamanho));
    return itens.slice(comeco, comeco + tamanho);
  }
</script>

<script lang="ts">
  import type { Snippet } from 'svelte';
  import Cartao from './Cartao.svelte';
  import Icone from '../Icone.svelte';

  interface Propriedades {
    titulo: string;
    subtitulo?: string | null;
    itens: ItemTrilho[];
    tamanhoPagina?: number | null;
    maximoItens?: number;
    verTudo?: (() => void) | null;
    aoAbrirItem: (id: string, tipo?: string, albumId?: string | null) => void;
    aoTocarItem?: ((item: ItemTrilho) => void) | null;
    cartao?: Snippet<[ItemTrilho]> | null;
  }

  let {
    titulo,
    subtitulo = null,
    itens,
    tamanhoPagina = null,
    maximoItens = 50,
    verTudo = null,
    aoAbrirItem,
    aoTocarItem = null,
    cartao = null,
  }: Propriedades = $props();

  let inicio = $state(0);
  let expandido = $state(false);
  let containerLargura = $state(0);
  let viewportLargura = $state(typeof window !== 'undefined' ? window.innerWidth : 0);

  $effect(() => {
    if (typeof window === 'undefined') return;
    const aoRedimensionar = () => {
      viewportLargura = window.innerWidth;
    };
    window.addEventListener('resize', aoRedimensionar);
    return () => window.removeEventListener('resize', aoRedimensionar);
  });

  const colunas = $derived(tamanhoPagina ?? calcularColunasDinamicas(containerLargura, viewportLargura));

  const subtituloVisivel = $derived((subtitulo?.trim().length ?? 0) > 0);
  const itensFiltrados = $derived(expandido ? itens : itens.slice(0, maximoItens));
  const inicioMaximo = $derived(calcularInicioMaximo(itensFiltrados.length, colunas));
  const itensExibidos = $derived(
    expandido ? itensFiltrados : fatiarJanela(itensFiltrados, inicio, colunas),
  );

  const podeVoltar = $derived(inicio > 0);
  const podeAvancar = $derived(inicio < inicioMaximo);

  $effect(() => {
    if (inicio > inicioMaximo) {
      inicio = inicioMaximo;
    }
  });

  function medirLargura(no: HTMLElement) {
    if (typeof ResizeObserver === 'undefined') {
      containerLargura = no.clientWidth || 900;
      return;
    }
    const observador = new ResizeObserver((entries) => {
      for (const entry of entries) {
        containerLargura = entry.contentRect.width;
      }
    });
    observador.observe(no);
    return () => observador.disconnect();
  }

  function voltar(): void {
    if (podeVoltar) inicio -= 1;
  }

  function avancar(): void {
    if (podeAvancar) inicio += 1;
  }

  function tocarItem(item: ItemTrilho): void {
    aoTocarItem?.(item);
  }
</script>

{#if itens.length > 0}
  <section class="trilho" aria-label={titulo}>
    <div class="cabecalho">
      <div class="rotulos">
        <h2 class="titulo">{titulo}</h2>

        {#if subtituloVisivel}
          <p class="subtitulo">{subtitulo}</p>
        {/if}
      </div>

      <div class="controles-topo">
        {#if inicioMaximo > 0}
          <div class="paginacao" role="group" aria-label={`Navegação de ${titulo}`}>
            <button
              type="button"
              class="botao-seta"
              disabled={!podeVoltar}
              aria-label="Anterior"
              onclick={voltar}
            >
              <Icone nome="voltar" tamanho="pequeno" />
            </button>
            <button
              type="button"
              class="botao-seta"
              disabled={!podeAvancar}
              aria-label="Próximo"
              onclick={avancar}
            >
              <Icone nome="avancar" tamanho="pequeno" />
            </button>
          </div>
        {/if}

        {#if verTudo}
          <button class="ver-tudo" type="button" onclick={() => verTudo?.()}>
            Ver tudo
          </button>
        {/if}
      </div>
    </div>

    <ul class="fileira" {@attach medirLargura} style:grid-template-columns={`repeat(${colunas}, minmax(0, 1fr))`}>
      {#each itensExibidos as item (item.id)}
        <li class="item">
          {#if cartao}
            {@render cartao(item)}
          {:else}
            <Cartao
              titulo={item.titulo}
              subtitulo={item.subtitulo}
              imagemId={item.imagemId}
              tipo={item.tipo}
              qualidade={item.qualidade}
              artistaId={item.artistaId}
              explicito={item.explicito}
              aoAbrir={() => aoAbrirItem(item.id, item.tipo, item.albumId ?? null)}
              aoAbrirArtista={item.artistaId ? () => aoAbrirItem(item.artistaId!, 'artist') : null}
              aoTocar={aoTocarItem ? () => tocarItem(item) : null}
            />
          {/if}
        </li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  .trilho {
    display: block grid;
    gap: var(--tl-space-md);
    min-inline-size: 0;
  }

  .cabecalho {
    display: block flex;
    align-items: end;
    justify-content: space-between;
    gap: var(--tl-space-lg);
  }

  .controles-topo {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
  }

  .paginacao {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xs);
  }

  .botao-seta {
    display: block grid;
    place-items: center;
    inline-size: var(--tl-size-control-height-desktop);
    block-size: var(--tl-size-control-height-desktop);
    border-radius: var(--tl-radius-pill);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    background-color: var(--tl-color-surface);
    color: var(--tl-color-text-secondary);
    cursor: pointer;

    &:hover:not(:disabled) {
      background-color: var(--tl-color-surface-overlay);
      color: var(--tl-color-text-primary);
      scale: 1.05;
    }

    &:active:not(:disabled) {
      scale: 0.95;
    }

    &:disabled {
      opacity: var(--tl-opacity-disabled);
      cursor: default;
      pointer-events: none;
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  .rotulos {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .titulo {
    font-size: var(--tl-type-heading-size);
    font-weight: var(--tl-type-heading-weight);
    line-height: var(--tl-type-heading-line-height);
    letter-spacing: var(--tl-type-heading-tracking);
    text-wrap: balance;
  }

  .subtitulo {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
  }

  .ver-tudo {
    display: inline flex;
    flex: none;
    align-items: center;
    gap: var(--tl-space-xs);
    min-block-size: var(--tl-size-control-height-desktop);
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-surface);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    font-weight: var(--tl-type-weight-semibold);
    cursor: pointer;
  }

  .ver-tudo:hover {
    background-color: var(--tl-color-surface-overlay);
    color: var(--tl-color-text-primary);
  }

  .ver-tudo:focus-visible {
    outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
    outline-offset: calc(var(--tl-size-focus-offset) * -1);
    color: var(--tl-color-text-primary);
  }

  .fileira {
    display: block grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: var(--tl-space-md);
    inline-size: 100%;
    margin: 0;
    padding: 0;
    list-style: none;
    overflow-inline: auto;
    padding-block-end: var(--tl-space-sm);
  }

  .item {
    inline-size: 100%;
    min-inline-size: 0;
  }

  @media (prefers-reduced-motion: no-preference) {
    .ver-tudo,
    .botao-seta {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        scale var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
