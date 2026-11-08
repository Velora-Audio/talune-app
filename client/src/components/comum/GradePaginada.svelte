<script module lang="ts">
  import type { ItemTrilho } from './Trilho.svelte';
  import {
    calcularColunasDinamicas,
    calcularInicioMaximo,
    destinoFaixaNoAlbum,
    fatiarJanela,
  } from './Trilho.svelte';
  export type { ItemTrilho };
  export { calcularColunasDinamicas, calcularInicioMaximo, destinoFaixaNoAlbum, fatiarJanela };
</script>

<script lang="ts">
  import Icone from '../Icone.svelte';
  import Cartao from './Cartao.svelte';
  import type { CatalogImageTemplate } from '../../lib/ipc/types';

  interface Propriedades {
    titulo: string;
    subtitulo?: string | null;
    itens: ItemTrilho[];
    tamanhoPagina?: number | null;
    maximoPaginado?: number;
    images?: CatalogImageTemplate | null;
    aoAbrirItem: (id: string, tipo?: string, albumId?: string | null) => void;
    aoTocarItem?: ((item: ItemTrilho) => void) | null;
    verTudo?: (() => void) | null;
  }

  let {
    titulo,
    subtitulo = null,
    itens,
    tamanhoPagina = null,
    maximoPaginado = 50,
    images = null,
    aoAbrirItem,
    aoTocarItem = null,
    verTudo = null,
  }: Propriedades = $props();

  let inicio = $state(0);
  let expandido = $state(false);
  let containerLargura = $state(0);
  let viewportLargura = $state(typeof window !== 'undefined' ? window.innerWidth : 0);

  $effect(() => {
    const aoRedimensionar = () => {
      viewportLargura = window.innerWidth;
    };
    window.addEventListener('resize', aoRedimensionar);
    return () => window.removeEventListener('resize', aoRedimensionar);
  });

  const colunas = $derived(
    tamanhoPagina ?? calcularColunasDinamicas(containerLargura, viewportLargura),
  );

  const visiveis = $derived(itens.slice(0, maximoPaginado));
  const inicioMaximo = $derived(calcularInicioMaximo(visiveis.length, colunas));

  const larguraItem = $derived(
    `calc((100% - (${colunas} - 1) * var(--tl-space-md)) / ${colunas})`,
  );

  let trilhoEl: HTMLElement | null = $state(null);
  let passo = $state(0);

  $effect(() => {
    void colunas;
    void visiveis.length;
    void containerLargura;
    const trilho = trilhoEl;
    if (!trilho || typeof getComputedStyle === 'undefined') return;
    const primeiro = trilho.firstElementChild as HTMLElement | null;
    if (!primeiro) return;
    const folga = Number.parseFloat(getComputedStyle(trilho).columnGap || '0') || 0;
    passo = primeiro.getBoundingClientRect().width + folga;
  });

  const podeVoltar = $derived(inicio > 0);
  const podeAvancar = $derived(inicio < inicioMaximo);
  const temMaisQueUmaPagina = $derived(itens.length > colunas);

  $effect(() => {
    if (inicio > inicioMaximo) {
      inicio = inicioMaximo;
    }
  });

  function medirContainer(no: HTMLElement) {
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
    if (podeVoltar) {
      inicio -= 1;
    }
  }

  function avancar(): void {
    if (podeAvancar) {
      inicio += 1;
    }
  }

  function alternarVerTodos(): void {
    if (verTudo) {
      verTudo();
      return;
    }
    expandido = !expandido;
    inicio = 0;
  }
</script>

{#if itens.length > 0}
  <section class="grade-paginada" aria-label={titulo}>
    <header class="cabecalho">
      <div class="titulos">
        <h2 class="titulo">{titulo}</h2>
        {#if subtitulo}
          <p class="subtitulo">{subtitulo}</p>
        {/if}
      </div>

      <div class="controles">
        {#if !expandido && inicioMaximo > 0}
          <div class="paginacao" role="group" aria-label={`Navegação de ${titulo}`}>
            <button
              type="button"
              class="botao-redondo"
              disabled={!podeVoltar}
              aria-label="Anterior"
              onclick={voltar}
            >
              <Icone nome="voltar" tamanho="pequeno" />
            </button>

            <button
              type="button"
              class="botao-redondo"
              disabled={!podeAvancar}
              aria-label="Próximo"
              onclick={avancar}
            >
              <Icone nome="avancar" tamanho="pequeno" />
            </button>
          </div>
        {/if}

        {#if temMaisQueUmaPagina}
          <button
            type="button"
            class="botao-ver-todos"
            onclick={alternarVerTodos}
          >
            {expandido ? 'Ver menos' : 'Ver todos'}
          </button>
        {/if}
      </div>
    </header>

    {#if expandido}
      <div class="grade-completa">
        {#each itens as item (item.id)}
          <Cartao
            titulo={item.titulo}
            subtitulo={item.subtitulo}
            imagemId={item.imagemId}
            images={images}
            tipo={item.tipo}
            qualidade={item.qualidade}
            artistaId={item.artistaId}
            explicito={item.explicito}
            aoAbrir={() => aoAbrirItem(item.id, item.tipo, item.albumId ?? null)}
            aoAbrirArtista={item.artistaId ? () => aoAbrirItem(item.artistaId!, 'artist') : null}
            aoTocar={aoTocarItem ? () => aoTocarItem(item) : null}
          />
        {/each}
      </div>
    {:else}
      <div class="slider-janela" {@attach medirContainer}>
        <div
          class="slider-trilho"
          bind:this={trilhoEl}
          style:transform={`translate3d(${-inicio * passo}px, 0, 0)`}
        >
          {#each visiveis as item (item.id)}
            <div class="slider-item" style:flex-basis={larguraItem}>
              <Cartao
                titulo={item.titulo}
                subtitulo={item.subtitulo}
                imagemId={item.imagemId}
                images={images}
                tipo={item.tipo}
                qualidade={item.qualidade}
                artistaId={item.artistaId}
                explicito={item.explicito}
                aoAbrir={() => aoAbrirItem(item.id, item.tipo, item.albumId ?? null)}
                aoAbrirArtista={item.artistaId ? () => aoAbrirItem(item.artistaId!, 'artist') : null}
                aoTocar={aoTocarItem ? () => aoTocarItem(item) : null}
              />
            </div>
          {/each}
        </div>
      </div>
    {/if}
  </section>
{/if}

<style>
  .grade-paginada {
    display: block grid;
    gap: var(--tl-space-md);
    inline-size: 100%;
    min-inline-size: 0;
  }

  .cabecalho {
    display: block flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--tl-space-md);
    inline-size: 100%;
    min-inline-size: 0;
  }

  .titulos {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .titulo {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-size-subheading);
    font-weight: var(--tl-type-weight-bold);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .subtitulo {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .controles {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    flex: none;
  }

  .paginacao {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xs);
  }

  .botao-redondo {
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

  .botao-ver-todos {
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
    }
  }

  .slider-janela {
    inline-size: 100%;
    overflow: hidden;
    border-radius: var(--tl-radius-md);
  }

  .slider-trilho {
    display: block flex;
    gap: var(--tl-space-md);
    will-change: transform;
    transition: transform var(--tl-motion-normal) var(--tl-motion-easing-standard);
  }

  .slider-item {
    flex: 0 0 auto;
    min-inline-size: 0;
  }

  .grade-completa {
    display: block grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(var(--tl-space-xxxl) * 4), 1fr));
    gap: var(--tl-space-md);
    inline-size: 100%;
  }

  @media (prefers-reduced-motion: reduce) {
    .slider-trilho {
      transition: none;
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .botao-redondo,
    .botao-ver-todos {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        scale var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
