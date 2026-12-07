<script lang="ts">
  import Icone from '../Icone.svelte';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import { ocultarExplicito } from '../../lib/configuracoes/explicito.svelte';
  import { urlDaCapa } from '../../lib/ipc/capas';
  import { falhaDeCapa } from '../../lib/ipc/capaFalha';
  import { iniciaisDe } from '../../lib/iniciais';
  import type { CatalogImageTemplate } from '../../lib/ipc/types';

  export type TipoCartao = 'artist' | 'album' | 'playlist' | 'track' | 'video';

  interface Propriedades {
    titulo: string;
    subtitulo?: string | null;
    imagemId?: string | null;
    images?: CatalogImageTemplate | null;
    tipo: TipoCartao;
    artistaId?: string | null;
    explicito?: boolean | null;
    seloExtremo?: boolean;
    ocupado?: boolean;
    aoAbrir: () => void;
    aoAbrirArtista?: (() => void) | null;
    aoTocar?: (() => void) | null;
  }

  let {
    titulo,
    subtitulo = null,
    imagemId = null,
    images = null,
    tipo,
    artistaId = null,
    explicito = false,
    seloExtremo = false,
    ocupado = false,
    aoAbrir,
    aoAbrirArtista = null,
    aoTocar = null,
  }: Propriedades = $props();

  const TAMANHO_CAPA = 320;

  const subtituloVisivel = $derived((subtitulo?.trim().length ?? 0) > 0);
  const capaUrl = $derived(urlDaCapa(images, imagemId, TAMANHO_CAPA));
  const iniciais = $derived(tipo === 'artist' ? iniciaisDe(titulo) : '');
  const temLinkArtista = $derived(tipo !== 'artist' && (Boolean(artistaId) || Boolean(aoAbrirArtista)));
  const oculto = $derived(ocultarExplicito(explicito));
  const dicio = $derived(dicionarioAtivo());
</script>

{#if !oculto}
<div class="cartao" data-tipo={tipo} data-selo-fixo={seloExtremo ? '' : undefined}>
  <div class="arte">
    <div class="capa" aria-hidden="true" data-imagem-id={imagemId ?? undefined}>
      {#if capaUrl}
        <img class="capa-imagem" src={capaUrl} alt="" loading="lazy" {@attach falhaDeCapa(capaUrl)} />
      {:else if iniciais !== ''}
        <span class="iniciais">{iniciais}</span>
      {:else}
        <Icone nome="musica" />
      {/if}
    </div>

    {#if aoTocar}
      <button
        class="tocar"
        type="button"
        aria-label={t(dicio, 'comum.reproduzir-titulo', { titulo })}
        aria-busy={ocupado}
        disabled={ocupado}
        onclick={() => aoTocar?.()}
      >
        <Icone nome="tocar" />
      </button>
    {/if}
  </div>

  <div class="texto">
    <div class="linha-titulo">
      <button type="button" class="titulo-botao" onclick={aoAbrir}>
        <span class="titulo">{titulo}</span>
        {#if explicito}
          <span class="selo-explicito" aria-label={t(dicio, 'comum.explicito')} title={t(dicio, 'comum.explicito-curto')}>
            <Icone nome="explicito" tamanho="pequeno" />
          </span>
        {/if}
      </button>
    </div>

    {#if subtituloVisivel}
      {#if temLinkArtista}
        <button
          type="button"
          class="subtitulo subtitulo-link"
          onclick={(e) => {
            e.stopPropagation();
            if (aoAbrirArtista) {
              aoAbrirArtista();
            } else if (artistaId) {
              location.hash = `#/detail/${artistaId}?tipo=artist`;
            }
          }}
        >
          {subtitulo}
        </button>
      {:else}
        <p class="subtitulo">{subtitulo}</p>
      {/if}
    {/if}
  </div>

  <button class="abrir" type="button" aria-label={t(dicio, 'comum.abrir-titulo', { titulo })} onclick={aoAbrir}></button>
</div>
{/if}

<style>
  .cartao {
    position: relative;
    display: block grid;
    grid-template-columns: minmax(0, 1fr);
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

  .iniciais {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-heading-size);
    font-weight: var(--tl-type-heading-weight);
    line-height: var(--tl-type-heading-line-height);
    letter-spacing: var(--tl-type-heading-tracking);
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
    inset-inline-start: var(--tl-space-sm);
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

  .arte:hover .tocar,
  .arte:focus-within .tocar {
    opacity: 1;
    pointer-events: auto;
    translate: 0 0;
  }

  .tocar:disabled {
    opacity: var(--tl-opacity-disabled);
  }

  @media (hover: none) {
    .tocar {
      opacity: 1;
      pointer-events: auto;
      translate: 0 0;
    }
  }

  .texto {
    position: relative;
    z-index: 2;
    display: block grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .linha-titulo {
    min-inline-size: 0;
    overflow: hidden;
  }

  .titulo-botao {
    display: block flex;
    align-items: center;
    inline-size: 100%;
    max-inline-size: 100%;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
    text-align: start;
    border-radius: var(--tl-radius-sm);
    cursor: pointer;

    &:hover .titulo {
      text-decoration: underline;
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }

    &:focus-visible .titulo {
      text-decoration: underline;
    }
  }

  .selo-explicito {
    display: inline flex;
    align-items: center;
    color: var(--tl-color-text-primary);
    flex: none;
  }

  .titulo {
    display: -webkit-box;
    min-inline-size: 0;
    overflow: hidden;
    max-block-size: 2lh;
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    line-height: var(--tl-type-body-small-line-height);
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
  }

  .cartao[data-selo-fixo] .titulo {
    display: block flow;
    flex: 0 1 auto;
    max-block-size: none;
    text-overflow: ellipsis;
    white-space: nowrap;
    -webkit-line-clamp: none;
    line-clamp: none;
  }

  .subtitulo {
    overflow: hidden;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-overflow: ellipsis;
    white-space: nowrap;
    text-align: start;
    min-inline-size: 0;
  }

  .subtitulo-link {
    cursor: pointer;

    &:hover {
      color: var(--tl-color-text-primary);
      text-decoration: underline;
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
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
