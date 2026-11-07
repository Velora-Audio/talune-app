<script lang="ts">
  import Icone from '../Icone.svelte';
  import { urlDaCapa } from '../../lib/ipc/capas';
  import type { CatalogImageTemplate } from '../../lib/ipc/types';

  export type TipoCartao = 'artist' | 'album' | 'playlist' | 'track';

  interface Propriedades {
    titulo: string;
    subtitulo?: string | null;
    imagemId?: string | null;
    images?: CatalogImageTemplate | null;
    tipo: TipoCartao;
    qualidade?: string | null;
    aoAbrir: () => void;
    aoTocar?: (() => void) | null;
  }

  let {
    titulo,
    subtitulo = null,
    imagemId = null,
    images = null,
    tipo,
    qualidade = null,
    aoAbrir,
    aoTocar = null,
  }: Propriedades = $props();

  const TAMANHO_CAPA = 320;

  const subtituloVisivel = $derived((subtitulo?.trim().length ?? 0) > 0);
  const qualidadeVisivel = $derived((qualidade?.trim().length ?? 0) > 0);
  const capaUrl = $derived(urlDaCapa(images, imagemId, TAMANHO_CAPA));
</script>

<div class="cartao" data-tipo={tipo}>
  <div class="arte">
    <div class="capa" aria-hidden="true" data-imagem-id={imagemId ?? undefined}>
      {#if capaUrl}
        <img class="capa-imagem" src={capaUrl} alt="" loading="lazy" />
      {:else}
        <Icone nome="musica" />
      {/if}
    </div>

    {#if aoTocar}
      <button
        class="tocar"
        type="button"
        aria-label={`Reproduzir ${titulo}`}
        onclick={() => aoTocar?.()}
      >
        <Icone nome="tocar" />
      </button>
    {/if}
  </div>

  <div class="texto">
    <p class="titulo">{titulo}</p>

    {#if subtituloVisivel}
      <p class="subtitulo">{subtitulo}</p>
    {/if}

    {#if qualidadeVisivel}
      <span class="selo">{qualidade}</span>
    {/if}
  </div>

  <button class="abrir" type="button" aria-label={`Abrir ${titulo}`} onclick={aoAbrir}></button>
</div>

<style>
  .cartao {
    position: relative;
    display: block grid;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
    border-radius: var(--tl-radius-md);
  }

  .arte {
    position: relative;
  }

  .capa {
    display: block grid;
    place-items: center;
    aspect-ratio: 1;
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-muted);
    overflow: hidden;
  }

  .cartao[data-tipo='artist'] .capa {
    border-radius: var(--tl-radius-pill);
  }

  .capa-imagem {
    display: block flow;
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
  }

  .tocar {
    position: absolute;
    inset-block-end: var(--tl-space-sm);
    inset-inline-end: var(--tl-space-sm);
    z-index: 2;
    display: block grid;
    place-items: center;
    inline-size: calc(var(--tl-size-player-action) + var(--tl-space-xs));
    block-size: calc(var(--tl-size-player-action) + var(--tl-space-xs));
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-text-primary);
    color: var(--tl-color-background);
    box-shadow: var(--tl-elevation-2);
    opacity: 0;
    pointer-events: none;
    translate: 0 var(--tl-space-xs);
  }

  .cartao:hover .tocar,
  .cartao:focus-within .tocar {
    opacity: 1;
    pointer-events: auto;
    translate: 0 0;
  }

  @media (hover: none) {
    .tocar {
      opacity: 1;
      pointer-events: auto;
      translate: 0 0;
    }
  }

  .texto {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .titulo {
    overflow: hidden;
    max-block-size: 2lh;
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }

  .subtitulo {
    overflow: hidden;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .selo {
    justify-self: start;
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

  .abrir {
    position: absolute;
    inset: 0;
    z-index: 1;
    border-radius: inherit;
  }

  @media (prefers-reduced-motion: no-preference) {
    .tocar {
      transition:
        opacity var(--tl-motion-fast) var(--tl-motion-easing-standard),
        translate var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
