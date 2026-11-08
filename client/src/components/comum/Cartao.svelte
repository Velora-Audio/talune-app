<script module lang="ts">
  export function derivarTier(qualidade: string | null | undefined): 'hi_res' | 'lossless' | 'low' | null {
    if (!qualidade) return null;
    const q = qualidade.toUpperCase().replace(/_/g, '');
    if (q.includes('HIRES') || q.includes('MAX') || q.includes('96') || q.includes('192') || q.includes('24-BIT') || q.includes('24BIT')) {
      return 'hi_res';
    }
    if (q.includes('LOSSLESS') || q.includes('FLAC') || q.includes('16')) {
      return 'lossless';
    }
    if (q.includes('LOW') || q.includes('LOSSY') || q.includes('AAC')) {
      return 'low';
    }
    return 'lossless';
  }

  export function formatarRotuloQualidade(qualidade: string | null | undefined): string | null {
    if (!qualidade) return null;
    const q = qualidade.trim().toUpperCase().replace(/[\s_]+/g, '');
    if (
      q.includes('MAX') ||
      q.includes('HIRES') ||
      q.includes('HI-RES') ||
      q.includes('96') ||
      q.includes('192') ||
      q.includes('24BIT')
    ) {
      return 'MAX';
    }
    return null;
  }
</script>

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
    artistaId?: string | null;
    explicito?: boolean | null;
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
    qualidade = null,
    artistaId = null,
    explicito = false,
    aoAbrir,
    aoAbrirArtista = null,
    aoTocar = null,
  }: Propriedades = $props();

  const TAMANHO_CAPA = 320;

  const subtituloVisivel = $derived((subtitulo?.trim().length ?? 0) > 0);
  const qualidadeVisivel = $derived(formatarRotuloQualidade(qualidade) !== null);
  const tier = $derived(derivarTier(qualidade));
  const rotuloQualidade = $derived(formatarRotuloQualidade(qualidade));
  const capaUrl = $derived(urlDaCapa(images, imagemId, TAMANHO_CAPA));
  const temLinkArtista = $derived(tipo !== 'artist' && (Boolean(artistaId) || Boolean(aoAbrirArtista)));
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
    <div class="linha-titulo">
      <button type="button" class="titulo-botao" onclick={aoAbrir}>
        <span class="titulo">{titulo}</span>
        {#if explicito}
          <span class="selo-explicito" aria-label="Conteúdo explícito" title="Explícito">
            <Icone nome="explicito" tamanho="pequeno" />
          </span>
        {/if}
        {#if qualidadeVisivel}
          <span class="selo" data-tier={tier ?? undefined}>
            <span class="ponto" aria-hidden="true"></span>
            {rotuloQualidade}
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
    position: relative;
    z-index: 2;
    display: block grid;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .titulo-botao {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xxs);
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
    display: block flow;
    min-inline-size: 0;
    overflow: hidden;
    max-block-size: 2lh;
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    line-height: var(--tl-type-body-small-line-height);
    text-overflow: ellipsis;
    white-space: nowrap;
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

  .selo {
    --tier: var(--tl-color-quality-lossless);
    flex: none;
    display: inline flex;
    align-items: center;
    gap: var(--tl-space-xxs);
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-xs);
    border: var(--tl-size-hairline) solid color-mix(in oklab, var(--tier) 50%, transparent);
    border-radius: var(--tl-radius-pill);
    background-color: color-mix(in oklab, var(--tier) 10%, transparent);
    color: var(--tier);
    font-size: var(--tl-type-badge-size);
    font-weight: var(--tl-type-badge-weight);
    letter-spacing: var(--tl-type-badge-tracking);
    line-height: var(--tl-type-badge-line-height);
    text-transform: var(--tl-type-badge-transform);
    white-space: nowrap;

    &[data-tier='hi_res'] {
      --tier: var(--tl-color-quality-hi-res);
    }

    &[data-tier='lossless'] {
      --tier: var(--tl-color-quality-lossless);
    }

    &[data-tier='low'] {
      --tier: var(--tl-color-quality-low);
    }
  }

  .ponto {
    inline-size: calc(var(--tl-space-xs) + var(--tl-space-xxs));
    block-size: calc(var(--tl-space-xs) + var(--tl-space-xxs));
    border-radius: var(--tl-radius-pill);
    background-color: currentColor;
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
