<script module lang="ts">
  export function formatarAno(dataOuAno: string | null | undefined): string | null {
    if (!dataOuAno) return null;
    const limpo = dataOuAno.trim();
    if (limpo.length >= 4) {
      return limpo.slice(0, 4);
    }
    return null;
  }

  export function formatarDuracaoTotal(duracaoMs: number | null | undefined): string | null {
    if (typeof duracaoMs !== 'number' || !Number.isFinite(duracaoMs) || duracaoMs <= 0) {
      return null;
    }
    const totalSegundos = Math.round(duracaoMs / 1000);
    const minutos = Math.floor(totalSegundos / 60);
    const horas = Math.floor(minutos / 60);
    const minutosRestantes = minutos % 60;

    if (horas > 0) {
      return `${horas} h ${minutosRestantes} min`;
    }
    return `${minutos} min`;
  }

  export function derivarTier(qualidade: string | null | undefined): 'hi_res' | 'lossless' | 'lossy' | null {
    if (!qualidade) return null;
    const q = qualidade.toUpperCase().replace(/_/g, '');
    if (q.includes('HIRES') || q.includes('MAX') || q.includes('96') || q.includes('192') || q.includes('24-BIT') || q.includes('24BIT')) {
      return 'hi_res';
    }
    if (q.includes('LOSSLESS') || q.includes('FLAC') || q.includes('16')) {
      return 'lossless';
    }
    if (q.includes('LOW') || q.includes('AAC')) {
      return 'lossy';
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
  import Botao from './Botao.svelte';
  import { urlDaCapa } from '../../lib/ipc/capas';
  import type { CatalogImageTemplate } from '../../lib/ipc/types';

  interface Propriedades {
    titulo: string;
    artista: string;
    artistaId?: string | null;
    imagemId?: string | null;
    images?: CatalogImageTemplate | null;
    releaseDate?: string | null;
    itemCount?: number | null;
    durationMs?: number | null;
    quality?: string | null;
    aoReproduzir: () => void;
    aoEmbaralhar?: (() => void) | null;
    aoFavoritar?: (() => void) | null;
    aoAbrirMenu?: (() => void) | null;
  }

  let {
    titulo,
    artista,
    artistaId = null,
    imagemId = null,
    images = null,
    releaseDate = null,
    itemCount = null,
    durationMs = null,
    quality = null,
    aoReproduzir,
    aoEmbaralhar = null,
    aoFavoritar = null,
    aoAbrirMenu = null,
  }: Propriedades = $props();

  const anoTexto = $derived(formatarAno(releaseDate));
  const duracaoTexto = $derived(formatarDuracaoTotal(durationMs));
  const tier = $derived(derivarTier(quality));
  const rotuloQualidade = $derived(formatarRotuloQualidade(quality));
  const capaUrl = $derived(urlDaCapa(images, imagemId, 640));
  const linkArtista = $derived(artistaId ? `#/detail/${artistaId}?tipo=artist` : null);
</script>

<header class="cabecalho-album" aria-label={`Detalhes do álbum ${titulo}`}>
  <div class="capa-container">
    <div class="capa" data-imagem-id={imagemId ?? undefined}>
      {#if capaUrl}
        <img class="capa-imagem" src={capaUrl} alt="" />
      {:else}
        <Icone nome="musica" />
      {/if}
      <span class="capa-brilho" aria-hidden="true"></span>
    </div>
  </div>

  <div class="metadados">
    <span class="subtipo">Álbum</span>

    <h1 class="titulo">{titulo}</h1>

    <div class="linha-artista">
      {#if linkArtista}
        <a class="artista-link" href={linkArtista}>{artista}</a>
      {:else}
        <span class="artista-nome">{artista}</span>
      {/if}
    </div>

    <div class="detalhes">
      {#if anoTexto}
        <span>{anoTexto}</span>
      {/if}

      {#if typeof itemCount === 'number' && itemCount > 0}
        <span class="separador">·</span>
        <span>{itemCount} {itemCount === 1 ? 'faixa' : 'faixas'}</span>
      {/if}

      {#if duracaoTexto}
        <span class="separador">·</span>
        <span>{duracaoTexto}</span>
      {/if}

      {#if rotuloQualidade}
        <span class="selo-qualidade" data-tier={tier ?? undefined}>
          <span class="ponto" aria-hidden="true"></span>
          {rotuloQualidade}
        </span>
      {/if}
    </div>

    <div class="acoes">
      <Botao variante="primario" aoClicar={aoReproduzir}>
        <span class="conteudo-botao">
          <Icone nome="tocar" />
          <span>Reproduzir</span>
        </span>
      </Botao>

      {#if aoEmbaralhar}
        <Botao variante="secundario" aoClicar={aoEmbaralhar}>
          <span class="conteudo-botao">
            <Icone nome="embaralhar" />
            <span>Aleatório</span>
          </span>
        </Botao>
      {/if}

      {#if aoFavoritar}
        <button
          type="button"
          class="botao-acao"
          aria-label="Adicionar aos favoritos"
          onclick={aoFavoritar}
        >
          <Icone nome="favorito" />
        </button>
      {/if}

      {#if aoAbrirMenu}
        <button
          type="button"
          class="botao-acao"
          aria-label="Mais opções do álbum"
          onclick={aoAbrirMenu}
        >
          <Icone nome="reticencias" />
        </button>
      {/if}
    </div>
  </div>
</header>

<style>
  .cabecalho-album {
    display: block grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: end;
    gap: var(--tl-space-xl);
    min-inline-size: 0;
    padding-block-end: var(--tl-space-lg);
    border-block-end: var(--tl-size-hairline) solid var(--tl-color-border);
  }

  .capa-container {
    inline-size: clamp(calc(var(--tl-space-xxxl) * 4), 20vi, var(--tl-size-rail));
    min-inline-size: 0;
  }

  .capa {
    position: relative;
    display: block grid;
    place-items: center;
    aspect-ratio: 1;
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-muted);
    overflow: hidden;
    box-shadow: var(--tl-elevation-2);
  }

  .capa-imagem {
    display: block flow;
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
  }

  .capa-brilho {
    position: absolute;
    inset: 0;
    pointer-events: none;
    background:
      linear-gradient(145deg, color-mix(in oklab, var(--tl-color-text-primary) 12%, transparent), transparent 42%),
      linear-gradient(0deg, color-mix(in oklab, var(--tl-color-background) 30%, transparent), transparent 50%);
  }

  .metadados {
    display: block grid;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .subtipo {
    color: var(--tl-color-accent);
    font-size: var(--tl-type-badge-size);
    font-weight: var(--tl-type-badge-weight);
    letter-spacing: var(--tl-type-badge-tracking);
    line-height: var(--tl-type-badge-line-height);
    text-transform: var(--tl-type-badge-transform);
  }

  .titulo {
    color: var(--tl-color-text-primary);
    font-size: clamp(var(--tl-type-size-heading), 2rem + 1cqi, var(--tl-type-size-title));
    font-weight: var(--tl-type-weight-bold);
    line-height: 1.2;
    text-wrap: balance;
  }

  .linha-artista {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xs);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
  }

  .artista-link {
    color: var(--tl-color-text-primary);

    &:hover {
      text-decoration: underline;
    }
  }

  .artista-nome {
    color: var(--tl-color-text-primary);
  }

  .detalhes {
    display: block flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--tl-space-xs);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
  }

  .separador {
    color: var(--tl-color-text-muted);
  }

  .selo-qualidade {
    --selo-cor: var(--tl-color-quality-lossless);
    display: inline flex;
    align-items: center;
    gap: var(--tl-space-xs);
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid color-mix(in oklab, var(--selo-cor) 50%, transparent);
    border-radius: var(--tl-radius-pill);
    background-color: color-mix(in oklab, var(--selo-cor) 10%, transparent);
    color: var(--selo-cor);
    font-size: var(--tl-type-badge-size);
    font-weight: var(--tl-type-badge-weight);
    letter-spacing: var(--tl-type-badge-tracking);
    line-height: var(--tl-type-badge-line-height);
    text-transform: var(--tl-type-badge-transform);
    white-space: nowrap;

    &[data-tier='hi_res'] {
      --selo-cor: var(--tl-color-quality-hi-res);
    }

    &[data-tier='lossless'] {
      --selo-cor: var(--tl-color-quality-lossless);
    }

    &[data-tier='low'] {
      --selo-cor: var(--tl-color-quality-low);
    }
  }

  .ponto {
    inline-size: calc(var(--tl-space-xs) + var(--tl-space-xxs));
    block-size: calc(var(--tl-space-xs) + var(--tl-space-xxs));
    border-radius: var(--tl-radius-pill);
    background-color: currentColor;
  }

  .acoes {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-md);
    margin-block-start: var(--tl-space-sm);
  }

  .conteudo-botao {
    display: inline flex;
    align-items: center;
    gap: var(--tl-space-xs);
  }

  .botao-acao {
    display: block grid;
    place-items: center;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);

    &:hover {
      background: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  @media (inline-size < 40rem) { /* token-pendente: breakpoint móvel */
    .cabecalho-album {
      grid-template-columns: 1fr;
      justify-items: center;
      text-align: center;
    }

    .capa-container {
      inline-size: calc(var(--tl-space-xxxl) * 5);
    }

    .linha-artista,
    .detalhes,
    .acoes {
      justify-content: center;
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .botao-acao {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
