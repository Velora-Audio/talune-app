<script lang="ts">
  import type { Snippet } from 'svelte';
  import Cartao, { type TipoCartao } from './Cartao.svelte';
  import Icone from '../Icone.svelte';

  export interface ItemTrilho {
    id: string;
    titulo: string;
    subtitulo?: string | null;
    imagemId?: string | null;
    tipo: TipoCartao;
    qualidade?: string | null;
  }

  interface Propriedades {
    titulo: string;
    subtitulo?: string | null;
    itens: ItemTrilho[];
    verTudo?: (() => void) | null;
    aoAbrirItem: (id: string) => void;
    aoTocarItem?: ((id: string) => void) | null;
    cartao?: Snippet<[ItemTrilho]> | null;
  }

  let {
    titulo,
    subtitulo = null,
    itens,
    verTudo = null,
    aoAbrirItem,
    aoTocarItem = null,
    cartao = null,
  }: Propriedades = $props();

  const subtituloVisivel = $derived((subtitulo?.trim().length ?? 0) > 0);

  function tocarItem(id: string): void {
    aoTocarItem?.(id);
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

      {#if verTudo}
        <button class="ver-tudo" type="button" onclick={() => verTudo?.()}>
          Ver tudo
          <Icone nome="avancar" />
        </button>
      {/if}
    </div>

    <ul class="fileira">
      {#each itens as item (item.id)}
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
              aoAbrir={() => aoAbrirItem(item.id)}
              aoTocar={aoTocarItem ? () => tocarItem(item.id) : null}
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
    padding-inline: var(--tl-space-xs);
    margin-inline-end: calc(var(--tl-space-xs) * -1);
    border-radius: var(--tl-radius-sm);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    font-weight: var(--tl-type-weight-medium);
  }

  .ver-tudo:hover {
    color: var(--tl-color-text-primary);
  }

  .ver-tudo:focus-visible {
    color: var(--tl-color-text-primary);
  }

  .fileira {
    display: block flex;
    gap: var(--tl-space-lg);
    overflow-inline: auto;
    padding-block-end: var(--tl-space-sm);
    scroll-snap-type: inline mandatory;
    scrollbar-color: var(--tl-color-surface-overlay) transparent;
    scrollbar-width: thin;
    overscroll-behavior-inline: contain;
  }

  .item {
    flex: 0 0 calc(var(--tl-space-xxxl) * 4);
    min-inline-size: 0;
    scroll-snap-align: start;
  }

  @media (prefers-reduced-motion: no-preference) {
    .ver-tudo {
      transition: color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
