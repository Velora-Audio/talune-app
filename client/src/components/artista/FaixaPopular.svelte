<script lang="ts">
  import Icone from '../Icone.svelte';
  import { ocultarExplicito } from '../../lib/configuracoes/explicito.svelte';
  import MenuContexto, { type EntradaMenu } from '../comum/MenuContexto.svelte';
  import { urlDaCapa } from '../../lib/ipc/capas';
  import { falhaDeCapa } from '../../lib/ipc/capaFalha';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import type { CatalogImageTemplate } from '../../lib/ipc/types';

  interface Propriedades {
    id: string;
    titulo: string;
    meta?: string | null;
    imagemId?: string | null;
    images?: CatalogImageTemplate | null;
    tocando?: boolean;
    selecionada?: boolean;
    destacada?: boolean;
    explicito?: boolean | null;
    aoTocar: () => void;
    aoSelecionar?: (() => void) | null;
    aoAbrirAlbum?: (() => void) | null;
  }

  let {
    id,
    titulo,
    meta = null,
    imagemId = null,
    images = null,
    tocando = false,
    selecionada = false,
    destacada = false,
    explicito = false,
    aoTocar,
    aoSelecionar = null,
    aoAbrirAlbum = null,
  }: Propriedades = $props();

  const TAMANHO_CAPA = 80;

  const capaUrl = $derived(urlDaCapa(images, imagemId, TAMANHO_CAPA));
  const metaTexto = $derived(meta?.trim() ?? '');
  const aoClicarLinha = $derived(aoSelecionar ?? aoTocar);
  const oculto = $derived(ocultarExplicito(explicito));
  const dicio = $derived(dicionarioAtivo());
  const reproduzirRotulo = $derived(t(dicio, 'artista.reproduzir'));
  const abrirAlbumRotulo = $derived(t(dicio, 'artista.abrir-album'));
  const itens = $derived<EntradaMenu[]>([
    { tipo: 'item', id: 'tocar', rotulo: reproduzirRotulo, icone: 'tocar' },
    ...(aoAbrirAlbum
      ? [{ tipo: 'item' as const, id: 'abrir-album', rotulo: abrirAlbumRotulo, icone: 'album' as const }]
      : []),
  ]);

  let raiz: HTMLElement | undefined = $state(undefined);
  let menu = $state<{ x: number; y: number } | null>(null);

  function abrirMenu(evento: MouseEvent): void {
    menu = { x: evento.clientX, y: evento.clientY };
  }

  function acionar(idAcao: string): void {
    if (idAcao === 'tocar') {
      aoTocar();
      return;
    }
    if (idAcao === 'abrir-album') {
      aoAbrirAlbum?.();
    }
  }

  $effect(() => {
    if (destacada && raiz && typeof window !== 'undefined') {
      raiz.scrollIntoView({ block: 'center' });
    }
  });
</script>

{#if !oculto}
<div
  class="faixa-popular"
  bind:this={raiz}
  data-id={id}
  data-tocando={tocando ? '' : undefined}
  data-selecionada={selecionada ? '' : undefined}
  data-destacada={destacada ? '' : undefined}
>
  <button type="button" class="capa-gatilho" aria-label={t(dicio, 'artista.reproduzir-faixa', { titulo })} onclick={aoTocar}>
    {#if capaUrl}
      <img class="capa-imagem" src={capaUrl} alt="" loading="lazy" {@attach falhaDeCapa(capaUrl)} />
    {:else}
      <span class="capa-vazia" aria-hidden="true">
        <Icone nome="musica" tamanho="pequeno" />
      </span>
    {/if}
    <span class="sobre-capa">
      {#if tocando}
        <span class="equalizer" aria-label={t(dicio, 'artista.tocando')}>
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

  <button
    type="button"
    class="faixa-info"
    aria-current={tocando ? 'true' : undefined}
    onclick={() => aoClicarLinha()}
    ondblclick={aoSelecionar ? () => aoTocar() : undefined}
  >
    <span class="linha-titulo">
      <span class="titulo">{titulo}</span>
      {#if explicito}
        <span class="selo-explicito" aria-label={t(dicio, 'artista.explicito-rotulo')} title={t(dicio, 'artista.explicito-titulo')}>
          <Icone nome="explicito" tamanho="pequeno" />
        </span>
      {/if}
    </span>
    {#if metaTexto !== ''}
      <span class="meta">{metaTexto}</span>
    {/if}
  </button>

  <button
    type="button"
    class="botao-acao"
    aria-label={t(dicio, 'artista.acoes-para', { titulo })}
    onclick={abrirMenu}
  >
    <Icone nome="reticencias" tamanho="pequeno" />
  </button>
</div>
{/if}

{#if menu}
  <MenuContexto
    rotulo={t(dicio, 'artista.acoes-titulo', { titulo })}
    titulo={titulo}
    subtitulo={metaTexto === '' ? null : metaTexto}
    {itens}
    x={menu.x}
    y={menu.y}
    aoAcionar={acionar}
    aoFechar={() => {
      menu = null;
    }}
  />
{/if}

<style>
  .faixa-popular {
    display: block grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-xs);
    border-block-end: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-sm);
    color: var(--tl-color-text-secondary);

    &:hover,
    &[data-selecionada] {
      background: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &[data-tocando] {
      background: var(--tl-color-accent-tint);
      color: var(--tl-color-text-primary);
    }

    &[data-destacada] {
      background: var(--tl-color-overlay-hover);
    }
  }

  .capa-gatilho {
    position: relative;
    display: block grid;
    inline-size: var(--tl-size-cover-row);
    block-size: var(--tl-size-cover-row);
    flex: none;
    overflow: hidden;
    border-radius: var(--tl-radius-sm);
    background-color: var(--tl-color-surface-raised);

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .capa-imagem {
    display: block flow;
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
  }

  .capa-vazia {
    display: block grid;
    place-items: center;
    inline-size: 100%;
    block-size: 100%;
    color: var(--tl-color-text-muted);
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

  .faixa-popular:hover .sobre-capa,
  .faixa-popular[data-tocando] .sobre-capa,
  .capa-gatilho:focus-visible .sobre-capa {
    opacity: 1;
  }

  .faixa-popular:hover .icone-play,
  .faixa-popular[data-tocando] .icone-play {
    display: none;
  }

  .faixa-popular[data-tocando] .equalizer {
    color: var(--tl-color-accent);
  }

  .faixa-info {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
    text-align: start;
    color: inherit;

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  .linha-titulo {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .titulo {
    min-inline-size: 0;
    overflow: hidden;
    color: inherit;
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .selo-explicito {
    display: inline flex;
    align-items: center;
    flex: none;
    color: inherit;
  }

  .meta {
    min-inline-size: 0;
    overflow: hidden;
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    font-variant-numeric: tabular-nums;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .botao-acao {
    display: block grid;
    place-items: center;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    flex: none;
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
    .botao-acao {
      inline-size: var(--tl-size-control-height-mobile);
      block-size: var(--tl-size-control-height-mobile);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .faixa-popular,
    .botao-acao {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }

    .sobre-capa {
      transition: opacity var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
