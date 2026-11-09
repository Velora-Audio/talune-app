<script module lang="ts">
  import type { TipoCartao } from './Cartao.svelte';

  export interface ItemTrilho {
    id: string;
    titulo: string;
    subtitulo?: string | null;
    imagemId?: string | null;
    tipo: TipoCartao;
    tier?: string | null;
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

  export function rolagemMaxima(larguraVisivel: number, larguraTotal: number): number {
    const visivel = Math.max(0, larguraVisivel);
    const total = Math.max(0, larguraTotal);
    return Math.max(0, total - visivel);
  }

  export function limitarRolagem(
    valor: number,
    larguraVisivel: number,
    larguraTotal: number,
  ): number {
    const maximo = rolagemMaxima(larguraVisivel, larguraTotal);
    return Math.min(maximo, Math.max(0, valor));
  }

  export function destinoDaPagina(
    rolagemAtual: number,
    larguraVisivel: number,
    larguraTotal: number,
    direcao: -1 | 1,
  ): number {
    return limitarRolagem(
      rolagemAtual + Math.max(0, larguraVisivel) * direcao,
      larguraVisivel,
      larguraTotal,
    );
  }

  export function podeRolar(
    rolagemAtual: number,
    larguraVisivel: number,
    larguraTotal: number,
    direcao: -1 | 1,
  ): boolean {
    return direcao < 0
      ? rolagemAtual > 0
      : rolagemAtual < rolagemMaxima(larguraVisivel, larguraTotal);
  }
</script>

<script lang="ts">
  import type { Snippet } from 'svelte';
  import Cartao from './Cartao.svelte';
  import BotaoSegmentado from './BotaoSegmentado.svelte';
  import Segmentado from './Segmentado.svelte';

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

  const idLista = $props.id();

  let janelaEl = $state<HTMLElement | null>(null);
  let rolagem = $state(0);
  let larguraVisivel = $state(0);
  let larguraTotal = $state(0);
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
  const itensExibidos = $derived(itens.slice(0, maximoItens));
  const podeVoltar = $derived(podeRolar(rolagem, larguraVisivel, larguraTotal, -1));
  const podeAvancar = $derived(podeRolar(rolagem, larguraVisivel, larguraTotal, 1));

  $effect(() => {
    void itensExibidos.length;
    void colunas;
    if (janelaEl) atualizarMedidas(janelaEl);
  });

  function atualizarMedidas(no: HTMLElement): void {
    larguraVisivel = no.clientWidth;
    larguraTotal = no.scrollWidth;
    rolagem = no.scrollLeft;
  }

  function medirLargura(no: HTMLElement) {
    no.tabIndex = 0;
    if (typeof ResizeObserver === 'undefined') {
      containerLargura = no.clientWidth || 900;
      atualizarMedidas(no);
      return;
    }
    const observador = new ResizeObserver((entries) => {
      for (const entry of entries) {
        containerLargura = entry.contentRect.width;
      }
      atualizarMedidas(no);
    });
    observador.observe(no);
    return () => observador.disconnect();
  }

  function rolar(direcao: -1 | 1): void {
    const no = janelaEl;
    if (!no) return;
    no.scrollLeft = destinoDaPagina(no.scrollLeft, no.clientWidth, no.scrollWidth, direcao);
  }

  function voltar(): void {
    rolar(-1);
  }

  function avancar(): void {
    rolar(1);
  }

  function aoRolar(): void {
    if (janelaEl) atualizarMedidas(janelaEl);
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

      <div class="controles">
        <Segmentado rotulo={`Navegação de ${titulo}`} papel="group">
          <BotaoSegmentado
            rotulo={`Anterior: ${titulo}`}
            icone="voltar"
            controle={idLista}
            desabilitado={!podeVoltar}
            aoClicar={voltar}
          />

          <BotaoSegmentado
            rotulo={`Próximo: ${titulo}`}
            icone="avancar"
            controle={idLista}
            desabilitado={!podeAvancar}
            aoClicar={avancar}
          />
        </Segmentado>

        {#if verTudo}
          <button class="ver-tudo" type="button" onclick={() => verTudo?.()}>
            Ver tudo
          </button>
        {/if}
      </div>
    </div>

    <ul
      id={idLista}
      class="fileira"
      bind:this={janelaEl}
      {@attach medirLargura}
      aria-label={`${titulo}: rolagem horizontal`}
      style:--colunas={colunas}
      onscroll={aoRolar}
    >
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
              tier={item.tier}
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

  .rotulos {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .controles {
    display: block flex;
    flex: none;
    align-items: center;
    gap: var(--tl-space-sm);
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

    &:hover {
      background-color: var(--tl-color-surface-overlay);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
      color: var(--tl-color-text-primary);
    }
  }

  .fileira {
    display: block flex;
    gap: var(--tl-space-md);
    inline-size: 100%;
    margin: 0;
    padding: 0;
    list-style: none;
    overflow-inline: auto;
    overscroll-behavior-inline: contain;
    padding-block-end: var(--tl-space-sm);
    scroll-snap-type: inline proximity;
    scrollbar-width: thin;
    scrollbar-color: var(--tl-color-surface-overlay) transparent;

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
      border-radius: var(--tl-radius-md);
    }
  }

  .item {
    flex: 0 0 calc((100% - (var(--colunas) - 1) * var(--tl-space-md)) / var(--colunas));
    min-inline-size: 0;
    scroll-snap-align: start;
  }

  @media (prefers-reduced-motion: no-preference) {
    .fileira {
      scroll-behavior: smooth;
    }

    .ver-tudo {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
