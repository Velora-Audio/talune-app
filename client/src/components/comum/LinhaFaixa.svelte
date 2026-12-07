<script module lang="ts">
  export interface ItemFaixa {
    id: string;
    titulo: string;
    artista?: string | null;
    duracaoMs?: number | null;
    numero?: number | null;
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
</script>

<script lang="ts">
  import Icone from '../Icone.svelte';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import { ocultarExplicito } from '../../lib/configuracoes/explicito.svelte';
  import { urlDaCapa } from '../../lib/ipc/capas';
  import { falhaDeCapa } from '../../lib/ipc/capaFalha';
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
    colunas?: boolean;
    tier?: string | null;
    artistaId?: string | null;
    tocando?: boolean;
    destacada?: boolean;
    selecionada?: boolean;
    aoSelecionar?: ((id: string) => void) | null;
    favorita?: boolean;
    naBiblioteca?: boolean;
    explicito?: boolean | null;
    aoTocar: (id: string) => void;
    aoFavoritar?: ((id: string) => void) | null;
    aoAdicionar?: ((id: string) => void) | null;
    aoAbrirMenu?: ((id: string, ancora: { x: number; y: number }) => void) | null;
    mostrarAlbum?: boolean;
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
    colunas = false,
    tier: _tier = null,
    artistaId = null,
    tocando = false,
    destacada = false,
    selecionada = false,
    aoSelecionar = null,
    favorita = false,
    naBiblioteca = false,
    explicito = false,
    aoTocar,
    aoFavoritar = null,
    aoAdicionar = null,
    aoAbrirMenu = null,
    mostrarAlbum = true,
  }: Propriedades = $props();

  const capaUrl = $derived(urlDaCapa(images, imagemId, 80));
  let numeroTexto = $derived(formatarNumero(numero));
  let artistaTexto = $derived(artista?.trim() ?? '');
  let albumTexto = $derived(album?.trim() ?? '');
  let duracaoTexto = $derived(formatarDuracao(duracaoMs));
  let temMenu = $derived(aoAbrirMenu !== null);
  let temFavoritar = $derived(aoFavoritar !== null || favorita);
  let temAdicionar = $derived(aoAdicionar !== null);
  let raiz: HTMLElement | undefined = $state(undefined);
  const aoClicarLinha = $derived(aoSelecionar ?? aoTocar);
  const oculto = $derived(ocultarExplicito(explicito));
  const dicio = $derived(dicionarioAtivo());
  const reproduzirTitulo = $derived(t(dicio, 'comum.reproduzir-titulo', { titulo }));

  function abrirMenu(evento: MouseEvent): void {
    const alvo = evento.currentTarget;
    const caixa = alvo instanceof HTMLElement ? alvo.getBoundingClientRect() : null;
    aoAbrirMenu?.(id, { x: caixa?.left ?? evento.clientX, y: caixa?.bottom ?? evento.clientY });
  }

  $effect(() => {
    if (destacada && raiz && typeof window !== 'undefined') {
      raiz.scrollIntoView({ block: 'center' });
    }
  });
</script>

{#if !oculto}
<div class="linha-faixa" bind:this={raiz} data-tocando={tocando ? '' : undefined} data-destacada={destacada ? '' : undefined} data-selecionada={selecionada ? '' : undefined} data-colunas={colunas ? '' : undefined}>
  <div class="conteudo-principal">
    {#if capaUrl}
      <button
        type="button"
        class="gatilho-capa"
        aria-label={reproduzirTitulo}
        onclick={() => aoTocar(id)}
      >
        <img
          class="miniatura-capa"
          src={capaUrl}
          alt=""
          loading="lazy"
          {@attach falhaDeCapa(capaUrl)}
        />
        <span class="sobre-capa">
          {#if tocando}
            <span class="equalizer" aria-label={t(dicio, 'comum.tocando')}>
              <span class="equalizer-bar"></span>
              <span class="equalizer-bar"></span>
              <span class="equalizer-bar"></span>
            </span>
          {/if}
          <span class="icone-play" aria-hidden="true">
            <Icone nome="tocar" tamanho="pequeno" preenchido />
          </span>
        </span>
      </button>
    {:else}
      <button
        type="button"
        class="gatilho-numero"
        aria-label={reproduzirTitulo}
        onclick={() => aoTocar(id)}
      >
        {#if tocando}
          <span class="equalizer" aria-label={t(dicio, 'comum.tocando')}>
            <span class="equalizer-bar"></span>
            <span class="equalizer-bar"></span>
            <span class="equalizer-bar"></span>
          </span>
        {:else}
          <span class="numero texto-numero" aria-hidden="true">{numeroTexto ?? ''}</span>
        {/if}
        <span class="icone-play" aria-hidden="true">
          <Icone nome="tocar" tamanho="pequeno" preenchido />
        </span>
      </button>
    {/if}

    <button
      type="button"
      class="tocar-info"
      aria-current={tocando ? 'true' : undefined}
      onclick={() => aoClicarLinha(id)}
      ondblclick={aoSelecionar ? () => aoTocar(id) : undefined}
    >
      <span class="celula-musica">
      <span class="coluna-titulo">
        <span class="linha-titulo-faixa">
          <span class="titulo">{titulo}</span>
          {#if explicito}
            <span class="selo-explicito" aria-label={t(dicio, 'comum.explicito')} title={t(dicio, 'comum.explicito-curto')}>
              <Icone nome="explicito" tamanho="pequeno" />
            </span>
          {/if}
        </span>
        {#if artistaTexto !== '' && !colunas}
          <span class="artista">{artistaTexto}</span>
        {/if}
      </span>
      </span>
      {#if !colunas && albumTexto !== ''}
        <span class="coluna-album">{albumTexto}</span>
      {/if}
    </button>
    {#if colunas}
      <span class="coluna-artista">
        {#if artistaTexto !== '' && artistaId}
          <a class="artista-link" href={`#/detail/${encodeURIComponent(artistaId)}?tipo=artist`}>{artistaTexto}</a>
        {:else}
          {artistaTexto}
        {/if}
      </span>
      {#if mostrarAlbum}
        <span class="coluna-album">{albumTexto}</span>
      {/if}
    {/if}
  </div>

  <div class="acoes-faixa">
    {#if temAdicionar}
      <button
        type="button"
        class={['botao-acao', naBiblioteca && 'ativo']}
        aria-label={naBiblioteca ? t(dicio, 'comum.adicionado-biblioteca') : t(dicio, 'comum.adicionar-biblioteca')}
        onclick={() => aoAdicionar?.(id)}
      >
        <Icone nome={naBiblioteca ? 'confirmado' : 'adicionar'} tamanho="pequeno" />
      </button>
    {/if}

    {#if temFavoritar}
      <button
        type="button"
        class={['botao-acao', 'botao-favorito', favorita && 'ativo']}
        aria-label={aoFavoritar === null ? t(dicio, 'comum.faixa-curtida') : favorita ? t(dicio, 'comum.remover-favoritos') : t(dicio, 'comum.favoritar-faixa')}
        disabled={aoFavoritar === null}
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
        aria-label={t(dicio, 'comum.mais-acoes-para', { titulo })}
        onclick={abrirMenu}
      >
        <Icone nome="reticencias" tamanho="pequeno" />
      </button>
    {/if}
  </div>
</div>
{/if}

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

    &:hover,
    &[data-selecionada] {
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

  .linha-faixa:hover .icone-play,
  .gatilho-capa:focus-visible .icone-play {
    display: block grid;
    place-items: center;
  }

  .gatilho-capa {
    position: relative;
    display: block grid;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    flex: none;
    overflow: hidden;
    border-radius: var(--tl-radius-sm);

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .sobre-capa {
    position: absolute;
    inset: 0;
    display: block grid;
    place-items: center;
    background: color-mix(in oklab, var(--tl-color-background) 55%, transparent);
    color: var(--tl-color-text-primary);
    opacity: 0;
  }

  .linha-faixa:hover .sobre-capa,
  .linha-faixa[data-tocando] .sobre-capa,
  .gatilho-capa:focus-visible .sobre-capa {
    opacity: 1;
  }

  .linha-faixa[data-tocando] .sobre-capa .equalizer {
    color: var(--tl-color-accent);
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

  .celula-musica {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    flex: 1 1 0;
    min-inline-size: 0;
  }

  .coluna-artista {
    display: block flow;
    flex: 1 1 0;
    overflow: hidden;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    text-overflow: ellipsis;
    white-space: nowrap;
    min-inline-size: 0;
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
      flex: 1 1 0;
    }
  }

  .linha-faixa[data-colunas] .tocar-info {
    flex: 1 1 0;
    inline-size: auto;
  }

  .artista-link {
    color: inherit;

    &:hover,
    &:focus-visible {
      color: var(--tl-color-text-primary);
      text-decoration: underline;
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .linha-faixa[data-colunas] .duracao {
    min-inline-size: calc(var(--tl-space-xxxl) + var(--tl-space-sm));
  }

  .coluna-titulo {
    display: block grid;
    flex: 1;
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
    min-inline-size: 0;
    overflow: hidden;
    color: inherit;
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
    max-block-size: none;
  }

  .artista {
    min-inline-size: 0;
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
