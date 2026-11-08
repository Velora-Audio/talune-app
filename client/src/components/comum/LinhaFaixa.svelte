<script module lang="ts">
  export interface ItemFaixa {
    id: string;
    titulo: string;
    artista?: string | null;
    duracaoMs?: number | null;
    numero?: number | null;
    qualidade?: string | null;
  }

  export function formatarNumero(numero: number | null | undefined): string | null {
    if (typeof numero !== 'number' || !Number.isFinite(numero)) return null;
    const inteiro = Math.trunc(numero);
    if (inteiro < 1) return null;
    return String(inteiro).padStart(2, '0');
  }

  export function formatarDuracao(duracaoMs: number | null | undefined): string | null {
    if (typeof duracaoMs !== 'number' || !Number.isFinite(duracaoMs)) return null;
    const segundos = Math.round(duracaoMs / 1000);
    if (segundos < 1) return null;
    const minutos = Math.floor(segundos / 60);
    return `${minutos}:${String(segundos % 60).padStart(2, '0')}`;
  }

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

  interface Propriedades {
    id: string;
    titulo: string;
    numero?: number | null;
    artista?: string | null;
    album?: string | null;
    imagemId?: string | null;
    images?: CatalogImageTemplate | null;
    duracaoMs?: number | null;
    qualidade?: string | null;
    mostrarQualidade?: boolean;
    tocando?: boolean;
    destacada?: boolean;
    favorita?: boolean;
    naBiblioteca?: boolean;
    explicito?: boolean | null;
    aoTocar: (id: string) => void;
    aoFavoritar?: ((id: string) => void) | null;
    aoAdicionar?: ((id: string) => void) | null;
    aoAbrirMenu?: ((id: string) => void) | null;
  }

  let {
    id,
    titulo,
    numero = null,
    artista = null,
    album = null,
    imagemId = null,
    images = null,
    duracaoMs = null,
    qualidade = null,
    mostrarQualidade = false,
    tocando = false,
    destacada = false,
    favorita = false,
    naBiblioteca = false,
    explicito = false,
    aoTocar,
    aoFavoritar = null,
    aoAdicionar = null,
    aoAbrirMenu = null,
  }: Propriedades = $props();

  const capaUrl = $derived(urlDaCapa(images, imagemId, 80));
  let numeroTexto = $derived(formatarNumero(numero));
  let artistaTexto = $derived(artista?.trim() ?? '');
  let albumTexto = $derived(album?.trim() ?? '');
  let duracaoTexto = $derived(formatarDuracao(duracaoMs));
  let temMenu = $derived(aoAbrirMenu !== null);
  let temFavoritar = $derived(aoFavoritar !== null);
  let temAdicionar = $derived(aoAdicionar !== null);
  let exibeQualidade = $derived(mostrarQualidade && formatarRotuloQualidade(qualidade) !== null);
  let tier = $derived(derivarTier(qualidade));
  let rotuloQualidade = $derived(formatarRotuloQualidade(qualidade));
  let raiz: HTMLElement | undefined = $state(undefined);

  $effect(() => {
    if (destacada && raiz && typeof window !== 'undefined') {
      raiz.scrollIntoView({ block: 'center' });
    }
  });
</script>

<div class="linha-faixa" bind:this={raiz} data-tocando={tocando ? '' : undefined} data-destacada={destacada ? '' : undefined}>
  <div class="conteudo-principal">
    <button
      type="button"
      class="gatilho-numero"
      aria-label={`Reproduzir ${titulo}`}
      onclick={() => aoTocar(id)}
    >
      {#if tocando}
        <span class="equalizer" aria-label="Tocando">
          <span class="equalizer-bar"></span>
          <span class="equalizer-bar"></span>
          <span class="equalizer-bar"></span>
        </span>
      {:else}
        <span class="numero texto-numero" aria-hidden="true">{numeroTexto ?? ''}</span>
      {/if}
      <span class="icone-play" aria-hidden="true">
        <Icone nome="tocar" tamanho="pequeno" />
      </span>
    </button>

    <button
      type="button"
      class="tocar-info"
      aria-current={tocando ? 'true' : undefined}
      onclick={() => aoTocar(id)}
    >
      {#if capaUrl}
        <img class="miniatura-capa" src={capaUrl} alt="" loading="lazy" />
      {/if}
      <span class="coluna-titulo">
        <span class="linha-titulo-faixa">
          <span class="titulo">{titulo}</span>
          {#if explicito}
            <span class="selo-explicito" aria-label="Conteúdo explícito" title="Explícito">
              <Icone nome="explicito" tamanho="pequeno" />
            </span>
          {/if}
        </span>
        {#if artistaTexto !== ''}
          <span class="artista">{artistaTexto}</span>
        {/if}
      </span>
      {#if albumTexto !== ''}
        <span class="coluna-album">{albumTexto}</span>
      {/if}
    </button>
  </div>

  <div class="acoes-faixa">
    {#if exibeQualidade && qualidade}
      <span class="selo-qualidade" data-tier={tier ?? undefined}>
        <span class="ponto" aria-hidden="true"></span>
        {rotuloQualidade}
      </span>
    {/if}

    {#if temAdicionar}
      <button
        type="button"
        class={['botao-acao', naBiblioteca && 'ativo']}
        aria-label={naBiblioteca ? 'Adicionado à biblioteca' : 'Adicionar à biblioteca'}
        onclick={() => aoAdicionar?.(id)}
      >
        <Icone nome={naBiblioteca ? 'confirmado' : 'adicionar'} tamanho="pequeno" />
      </button>
    {/if}

    {#if temFavoritar}
      <button
        type="button"
        class={['botao-acao', 'botao-favorito', favorita && 'ativo']}
        aria-label={favorita ? 'Remover dos favoritos' : 'Favoritar faixa'}
        onclick={() => aoFavoritar?.(id)}
      >
        <Icone nome="favorito" tamanho="pequeno" preenchido={favorita} />
      </button>
    {/if}

    {#if duracaoTexto !== null}
      <span class="duracao">{duracaoTexto}</span>
    {/if}

    {#if temMenu}
      <button
        type="button"
        class="botao-acao menu"
        aria-label={`Mais ações para ${titulo}`}
        onclick={() => aoAbrirMenu?.(id)}
      >
        <Icone nome="reticencias" tamanho="pequeno" />
      </button>
    {/if}
  </div>
</div>

<style>
  .linha-faixa {
    display: block grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--tl-space-sm);
    min-block-size: var(--tl-size-track-row);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);

    &:hover {
      background: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &[data-tocando] {
      background: var(--tl-color-accent-tint);
      color: var(--tl-color-text-primary);

      .texto-numero,
      .equalizer {
        color: var(--tl-color-accent);
      }
    }

    &[data-destacada] {
      background: var(--tl-color-overlay-hover);
    }
  }

  .conteudo-principal {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .gatilho-numero {
    position: relative;
    display: block grid;
    place-items: center;
    inline-size: calc(var(--tl-space-lg) + var(--tl-space-xs));
    block-size: calc(var(--tl-space-lg) + var(--tl-space-xs));
    flex: none;
    border-radius: var(--tl-radius-sm);
    color: var(--tl-color-text-muted);

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  .texto-numero {
    display: block grid;
    place-items: center;
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
  }

  .icone-play {
    display: none;
    color: var(--tl-color-text-primary);
  }

  .linha-faixa:hover .texto-numero,
  .linha-faixa:hover .equalizer {
    display: none;
  }

  .linha-faixa:hover .icone-play {
    display: block grid;
    place-items: center;
  }

  .tocar-info {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    inline-size: 100%;
    min-inline-size: 0;
    text-align: start;
    color: inherit;
    border-radius: var(--tl-radius-sm);

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  .miniatura-capa {
    display: block flow;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    border-radius: var(--tl-radius-sm);
    object-fit: cover;
    flex: none;
    background-color: var(--tl-color-surface-raised);
  }

  .coluna-album {
    display: none;
    overflow: hidden;
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
    text-overflow: ellipsis;
    white-space: nowrap;
    min-inline-size: 0;
  }

  @media (inline-size > 50rem) { /* token-pendente: breakpoint coluna album */
    .coluna-album {
      display: block flow;
      flex: 1;
    }
  }

  .coluna-titulo {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .linha-titulo-faixa {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .selo-explicito {
    display: inline flex;
    align-items: center;
    color: inherit;
    flex: none;
  }

  .titulo {
    overflow: hidden;
    color: inherit;
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .artista {
    overflow: hidden;
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .acoes-faixa {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xs);
    flex: none;
  }

  .selo-qualidade {
    --tier: var(--tl-color-quality-lossless);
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

  .duracao {
    min-inline-size: calc(var(--tl-space-xl) + var(--tl-space-sm));
    text-align: end;
    color: var(--tl-color-text-muted);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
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

    &.ativo {
      color: var(--tl-color-accent);
    }
  }

  .botao-favorito.ativo {
    color: var(--tl-color-accent);
  }

  .equalizer {
    display: inline flex;
    align-items: end;
    gap: calc(var(--tl-size-hairline) * 2);
    block-size: var(--tl-space-md);
  }

  .equalizer-bar {
    inline-size: calc(var(--tl-size-hairline) * 2);
    border-radius: var(--tl-radius-pill);
    background: currentColor;
    transform-origin: bottom;
  }

  .equalizer-bar:nth-child(1) {
    block-size: calc(var(--tl-space-xs) + var(--tl-space-xxs));
  }

  .equalizer-bar:nth-child(2) {
    block-size: var(--tl-space-md);
  }

  .equalizer-bar:nth-child(3) {
    block-size: var(--tl-space-sm);
  }

  @media (pointer: coarse) {
    .linha-faixa {
      min-block-size: var(--tl-size-list-row-mobile);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .linha-faixa,
    .botao-acao {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
