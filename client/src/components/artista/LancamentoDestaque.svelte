<script lang="ts">
  import { urlDaCapa } from '../../lib/ipc/capas';
  import { falhaDeCapa } from '../../lib/ipc/capaFalha';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import type { CatalogImageTemplate } from '../../lib/ipc/types';

  interface Propriedades {
    titulo: string;
    artista?: string | null;
    imagemId?: string | null;
    images?: CatalogImageTemplate | null;
    data?: string | null;
    tipo?: string | null;
    aoAbrir: () => void;
  }

  let {
    titulo,
    artista = null,
    imagemId = null,
    images = null,
    data = null,
    tipo = null,
    aoAbrir,
  }: Propriedades = $props();

  const TAMANHO_CAPA = 640;

  const capaUrl = $derived(urlDaCapa(images, imagemId, TAMANHO_CAPA));
  const artistaTexto = $derived(artista?.trim() ?? '');
  const meta = $derived([data?.trim(), tipo?.trim()].filter(Boolean).join(' · '));
  const dicio = $derived(dicionarioAtivo());
</script>

<section class="lancamento" aria-labelledby="lancamento-titulo">
  <h2 id="lancamento-titulo" class="subtitulo">{t(dicio, 'artista.lancamento-recente')}</h2>

  <button type="button" class="lancamento-cartao" aria-label={t(dicio, 'artista.abrir', { titulo })} onclick={aoAbrir}>
    <span class="lancamento-capa">
      {#if capaUrl}
        <img class="capa-imagem" src={capaUrl} alt="" loading="lazy" {@attach falhaDeCapa(capaUrl)} />
      {/if}
    </span>
    <span class="lancamento-texto">
      <span class="lancamento-titulo">{titulo}</span>
      {#if artistaTexto !== ''}
        <span class="lancamento-artista">{artistaTexto}</span>
      {/if}
      {#if meta !== ''}
        <span class="lancamento-meta">{meta}</span>
      {/if}
    </span>
  </button>
</section>

<style>
  .lancamento {
    display: block grid;
    align-content: start;
    gap: var(--tl-space-md);
    min-inline-size: 0;
  }

  .subtitulo {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-subheading-size);
    font-weight: var(--tl-type-subheading-weight);
    line-height: var(--tl-type-subheading-line-height);
    letter-spacing: var(--tl-type-subheading-tracking);
  }

  .lancamento-cartao {
    display: block grid;
    gap: var(--tl-space-sm);
    inline-size: 100%;
    min-inline-size: 0;
    text-align: start;
    border-radius: var(--tl-radius-md);

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .lancamento-capa {
    display: block grid;
    place-items: center;
    aspect-ratio: 1;
    inline-size: 100%;
    overflow: hidden;
    border-radius: var(--tl-radius-lg);
    background-color: var(--tl-color-surface-raised);
  }

  .capa-imagem {
    display: block flow;
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
  }

  .lancamento-texto {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .lancamento-titulo {
    overflow: hidden;
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-size);
    font-weight: var(--tl-type-weight-semibold);
    line-height: var(--tl-type-body-line-height);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .lancamento-cartao:hover .lancamento-titulo {
    text-decoration: underline;
  }

  .lancamento-artista {
    overflow: hidden;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .lancamento-meta {
    overflow: hidden;
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    font-variant-numeric: tabular-nums;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
