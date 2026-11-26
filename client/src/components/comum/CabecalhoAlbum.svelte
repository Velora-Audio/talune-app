<script module lang="ts">
  import type { Dicionario } from '../../lib/i18n/dicionario';
  import { ptBR } from '../../lib/i18n/pt-BR';
  import { t as traduzir } from '../../lib/i18n/dicionario';
  export function formatarAno(dataOuAno: string | null | undefined): string | null {
    if (!dataOuAno) return null;
    const limpo = dataOuAno.trim();
    if (limpo.length >= 4) {
      return limpo.slice(0, 4);
    }
    return null;
  }

  export function formatarDuracaoCabecalho(
    duracaoMs: number | null | undefined,
    dicio?: Dicionario | null,
  ): string | null {
    if (typeof duracaoMs !== 'number' || !Number.isFinite(duracaoMs) || duracaoMs <= 0) {
      return null;
    }
    const base = dicio ?? ptBR;
    const minutosTotais = Math.round(duracaoMs / 60000);
    const horas = Math.floor(minutosTotais / 60);
    const minutos = minutosTotais % 60;
    return horas > 0
      ? traduzir(base, 'comum.duracao.hm', { h: horas, m: minutos })
      : traduzir(base, 'comum.duracao.m', { m: minutos });
  }

  export function formatarDuracaoTotal(
    duracaoMs: number | null | undefined,
    dicio?: Dicionario | null,
  ): string | null {
    if (typeof duracaoMs !== 'number' || !Number.isFinite(duracaoMs) || duracaoMs <= 0) {
      return null;
    }
    const base = dicio ?? ptBR;
    const totalSegundos = Math.round(duracaoMs / 1000);
    const minutos = Math.floor(totalSegundos / 60);
    const horas = Math.floor(minutos / 60);
    const minutosRestantes = minutos % 60;

    if (horas > 0) {
      return traduzir(base, 'comum.duracao-longa.hm', { h: horas, m: minutosRestantes });
    }
    return traduzir(base, 'comum.duracao-longa.m', { m: minutos });
  }
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import Icone from '../Icone.svelte';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import Botao from './Botao.svelte';
  import IconeMaster from '../player/IconeMaster.svelte';
  import { urlDaCapa } from '../../lib/ipc/capas';
  import { urlDoClipe } from '../../lib/ipc/capasAnimadas';
  import { falhaDeCapa } from '../../lib/ipc/capaFalha';
  import { controlarClipe } from '../../lib/ipc/clipe';
  import { preferenciasDeCapa } from '../../lib/ipc/preferenciasDeCapa.svelte';
  import type { CatalogImageTemplate } from '../../lib/ipc/types';

  interface Propriedades {
    titulo: string;
    artista: string;
    artistaId?: string | null;
    imagemId?: string | null;
    videoCoverId?: string | null;
    images?: CatalogImageTemplate | null;
    releaseDate?: string | null;
    itemCount?: number | null;
    durationMs?: number | null;
    qualityTier?: string | null;
    explicito?: boolean | null;
    aoReproduzir: () => void;
    aoEmbaralhar?: (() => void) | null;
    aoFavoritar?: (() => void) | null;
    favoritado?: boolean;
    favoritarDesabilitado?: boolean;
    favoritarMotivo?: string | null;
    aoAbrirMenu?: (() => void) | null;
  }

  let {
    titulo,
    artista,
    artistaId = null,
    imagemId = null,
    videoCoverId = null,
    images = null,
    releaseDate = null,
    itemCount = null,
    durationMs = null,
    qualityTier = null,
    explicito = false,
    aoReproduzir,
    aoEmbaralhar = null,
    aoFavoritar = null,
    favoritado = false,
    favoritarDesabilitado = false,
    favoritarMotivo = null,
    aoAbrirMenu = null,
  }: Propriedades = $props();

  const anoTexto = $derived(formatarAno(releaseDate));
  const dicio = $derived(dicionarioAtivo());
  const duracaoTexto = $derived(formatarDuracaoCabecalho(durationMs, dicio));
  const capaUrl = $derived(urlDaCapa(images, imagemId, 640));
  const linkArtista = $derived(artistaId ? `#/detail/${artistaId}?tipo=artist` : null);

  let clipeFalhouEm = $state<string | null>(null);
  let clipeProntoEm = $state<string | null>(null);

  const clipeUrl = $derived(
    urlDoClipe({
      videoCoverId,
      animadas: preferenciasDeCapa.animadas,
      movimentoLivre: preferenciasDeCapa.movimentoLivre,
    }),
  );
  const clipeAtivo = $derived(clipeUrl !== null && clipeUrl !== clipeFalhouEm);

  onMount(() => {
    void preferenciasDeCapa.carregar();
    return preferenciasDeCapa.observarMovimento();
  });
</script>

<header class="cabecalho-album" aria-label={t(dicio, 'comum.detalhes-album', { titulo })}>
  <div class="capa-container">
    <div class="capa" data-imagem-id={imagemId ?? undefined}>
      {#if capaUrl}
        <img class="capa-imagem" src={capaUrl} alt="" {@attach falhaDeCapa(capaUrl)} />
      {:else}
        <Icone nome="musica" />
      {/if}
      {#if clipeAtivo}
        <video
          class="capa-clipe"
          src={clipeUrl}
          poster={capaUrl ?? undefined}
          autoplay
          muted
          loop
          playsinline
          disablepictureinpicture
          preload="metadata"
          aria-hidden="true"
          data-pronto={clipeProntoEm === clipeUrl ? '' : undefined}
          onplaying={() => (clipeProntoEm = clipeUrl)}
          onerror={() => (clipeFalhouEm = clipeUrl)}
          {@attach controlarClipe}
        ></video>
      {/if}
      <button
        type="button"
        class="tocar-capa"
        aria-label={t(dicio, 'comum.reproduzir-titulo', { titulo })}
        onclick={() => aoReproduzir()}
      >
        <Icone nome="tocar" />
      </button>
    </div>
  </div>

  <div class="metadados">
    <div class="informacoes">
      <h1 class="titulo">{titulo}</h1>

      {#if artista}
        <div class="linha-artista">
          {#if linkArtista}
            <a class="artista-link" href={linkArtista}>{artista}</a>
          {:else}
            <span class="artista-nome">{artista}</span>
          {/if}
        </div>
      {/if}

      <div class="detalhes">
        {#if anoTexto}
          <span>{anoTexto}</span>
        {/if}

        {#if typeof itemCount === 'number' && itemCount > 0}
          <span class="separador">·</span>
          <span>{itemCount === 1 ? t(dicio, 'comum.faixa-sing', { n: itemCount }) : t(dicio, 'comum.faixa-plur', { n: itemCount })}</span>
        {/if}

        {#if duracaoTexto}
          <span class="separador">·</span>
          <span>{duracaoTexto}</span>
        {/if}

        <IconeMaster tier={qualityTier} />

        {#if explicito}
          <span class="selo-explicito" aria-label={t(dicio, 'comum.explicito')} title={t(dicio, 'comum.explicito-curto')}>
            <Icone nome="explicito" tamanho="pequeno" />
          </span>
        {/if}
      </div>
    </div>

    <div class="acoes">
      <Botao variante="primario" aoClicar={aoReproduzir}>
        <span class="conteudo-botao">
          <Icone nome="tocar" />
          <span>{t(dicio, 'comum.reproduzir')}</span>
        </span>
      </Botao>

      {#if aoEmbaralhar}
        <Botao variante="secundario" aoClicar={aoEmbaralhar}>
          <span class="conteudo-botao">
            <Icone nome="embaralhar" />
            <span>{t(dicio, 'comum.aleatorio')}</span>
          </span>
        </Botao>
      {/if}

      {#if aoFavoritar}
        <button
          type="button"
          class={['botao-acao', favoritado && 'ativo']}
          aria-label={favoritado ? t(dicio, 'comum.remover-favoritos') : t(dicio, 'comum.adicionar-favoritos')}
          aria-pressed={favoritado}
          disabled={favoritarDesabilitado}
          title={favoritarMotivo ?? undefined}
          onclick={aoFavoritar}
        >
          <Icone nome="favorito" preenchido={favoritado} />
        </button>
      {/if}

      {#if aoAbrirMenu}
        <button
          type="button"
          class="botao-acao"
          aria-label={t(dicio, 'comum.mais-opcoes-album')}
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
    align-items: stretch;
    gap: var(--tl-space-xl);
    min-inline-size: 0;
  }

  .capa-container {
    inline-size: clamp(calc(var(--tl-space-xxxl) * 4), 20vi, var(--tl-size-rail));
    min-inline-size: 0;
  }

  .tocar-capa {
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

  .capa:hover .tocar-capa,
  .capa:focus-within .tocar-capa {
    opacity: 1;
    pointer-events: auto;
    translate: 0 0;
  }

  @media (hover: none) {
    .tocar-capa {
      opacity: 1;
      pointer-events: auto;
      translate: 0 0;
    }
  }

  .selo-explicito {
    display: inline flex;
    align-items: center;
    flex: none;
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

  .capa-clipe {
    position: absolute;
    inset: 0;
    display: block flow;
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
    opacity: 0;
    pointer-events: none;

    &[data-pronto] {
      opacity: 1;
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .capa-clipe {
      transition: opacity var(--tl-motion-cover) var(--tl-motion-easing-standard);
    }
  }

  .metadados {
    display: block grid;
    grid-template-rows: 1fr auto;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .informacoes {
    align-self: center;
    display: block grid;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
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

  .acoes {
    display: block flex;
    align-items: center;
    align-self: end;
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

    &.ativo {
      color: var(--tl-color-accent);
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
