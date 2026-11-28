<script lang="ts">
  import Icone, { type NomeGlifo } from '../Icone.svelte';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import Botao from './Botao.svelte';
  import type { TipoCartao } from './Cartao.svelte';
  import { urlDaCapa } from '../../lib/ipc/capas';
  import { falhaDeCapa } from '../../lib/ipc/capaFalha';
  import type { CatalogImageTemplate } from '../../lib/ipc/types';
  import { duracaoISO, formatarTempoMs } from '../../lib/tocador/tempo';

  interface Propriedades {
    titulo: string;
    subtitulo?: string | null;
    meta?: string | null;
    tipo?: TipoCartao | null;
    imagemId?: string | null;
    images?: CatalogImageTemplate | null;
    posicaoMs?: number | null;
    duracaoMs?: number | null;
    aoContinuar: () => void;
    aoVerDetalhe?: (() => void) | null;
  }

  let {
    titulo,
    subtitulo = null,
    meta = null,
    tipo = null,
    imagemId = null,
    images = null,
    posicaoMs = null,
    duracaoMs = null,
    aoContinuar,
    aoVerDetalhe = null,
  }: Propriedades = $props();

  const TAMANHO_CAPA = 640;

  const dicio = $derived(dicionarioAtivo());

  const GLIFOS_DA_CAPA: Record<TipoCartao, NomeGlifo> = {
    album: 'album',
    artist: 'artista',
    playlist: 'lista-musica',
    track: 'musica',
    video: 'video',
  };

  const glifoDaCapa = $derived(tipo ? GLIFOS_DA_CAPA[tipo] : 'musica');

  const capaUrl = $derived(urlDaCapa(images, imagemId, TAMANHO_CAPA));

  function tempoConhecido(valor: number | null | undefined): valor is number {
    return typeof valor === 'number' && Number.isFinite(valor) && valor >= 0;
  }

  const subtituloVisivel = $derived((subtitulo?.trim().length ?? 0) > 0);
  const metaVisivel = $derived((meta?.trim().length ?? 0) > 0);

  const duracaoTotal = $derived(tempoConhecido(duracaoMs) ? duracaoMs : 0);
  const posicaoAtual = $derived(tempoConhecido(posicaoMs) ? posicaoMs : 0);
  const comProgresso = $derived(duracaoTotal > 0 && tempoConhecido(posicaoMs));

  const preenchimento = $derived.by(() => {
    if (duracaoTotal <= 0) return '0%';
    const fracao = Math.min(1, Math.max(0, posicaoAtual / duracaoTotal));
    return `${Math.round(fracao * 1000) / 10}%`;
  });

  const decorrido = $derived(formatarTempoMs(posicaoAtual));
  const total = $derived(formatarTempoMs(duracaoTotal));
  const isoDecorrido = $derived(duracaoISO(posicaoAtual) ?? undefined);
  const isoTotal = $derived(duracaoISO(duracaoTotal) ?? undefined);
</script>

<article class="heroi">
  <div class="capa" data-tipo={tipo ?? undefined} aria-hidden="true">
    <span class="capa-glifo"><Icone nome={glifoDaCapa} tamanho="grande" /></span>
    {#if capaUrl}
      <img class="capa-imagem" src={capaUrl} alt="" {@attach falhaDeCapa(capaUrl)} />
    {/if}
  </div>

  <div class="corpo">
    <p class="chamada">{t(dicio, 'comum.continuar-ouvindo')}</p>

    <h2 class="titulo">{titulo}</h2>

    {#if subtituloVisivel}
      <p class="subtitulo">{subtitulo}</p>
    {/if}

    {#if metaVisivel}
      <p class="meta">{meta}</p>
    {/if}

    {#if comProgresso}
      <div
        class="progresso"
        role="progressbar"
        aria-label={t(dicio, 'comum.progresso-de', { titulo })}
        aria-valuemin="0"
        aria-valuemax={duracaoTotal}
        aria-valuenow={posicaoAtual}
        aria-valuetext={t(dicio, 'comum.tempo-de', { a: decorrido, b: total })}
      >
        <span class="trilha">
          <span class="preenchimento" style:inline-size={preenchimento}></span>
        </span>

        <span class="tempos">
          <time datetime={isoDecorrido}>{decorrido}</time>
          <time datetime={isoTotal}>{total}</time>
        </span>
      </div>
    {/if}

    <div class="acoes">
      <Botao variante="primario" aoClicar={aoContinuar}>{t(dicio, 'comum.continuar')}</Botao>

      {#if aoVerDetalhe}
        <Botao aoClicar={() => aoVerDetalhe?.()}>{t(dicio, 'comum.ver-detalhe')}</Botao>
      {/if}
    </div>
  </div>
</article>

<style>
  .heroi {
    display: block grid;
    grid-template-columns: minmax(0, calc(var(--tl-space-xxxl) * 4)) minmax(0, 1fr);
    align-items: end;
    gap: var(--tl-space-xl);
    min-inline-size: 0;
    padding: var(--tl-space-xl);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-xl);
    background-color: var(--tl-color-surface);
  }

  .capa {
    display: block grid;
    place-items: center;
    aspect-ratio: 1;
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-muted);
    box-shadow: var(--tl-elevation-3);
    overflow: hidden;

    &[data-tipo='artist'] {
      border-radius: var(--tl-radius-pill);
    }
  }

  .capa-glifo,
  .capa-imagem {
    grid-area: 1 / 1;
  }

  .capa-imagem {
    display: block flow;
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
  }

  .chamada {
    color: var(--tl-color-accent);
    font-size: var(--tl-type-label-size);
    font-weight: var(--tl-type-label-weight);
    letter-spacing: var(--tl-type-label-tracking);
    line-height: var(--tl-type-label-line-height);
    text-transform: var(--tl-type-label-transform);
  }

  .corpo {
    display: block grid;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .titulo {
    max-inline-size: 24ch;
    text-wrap: balance;
  }

  .subtitulo,
  .meta {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }

  .progresso {
    display: block grid;
    gap: var(--tl-space-xs);
    margin-block-start: var(--tl-space-xs);
  }

  .trilha {
    display: block flow;
    block-size: var(--tl-space-xs);
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-surface-overlay);
    overflow: hidden;
  }

  .preenchimento {
    display: block flow;
    block-size: 100%;
    border-radius: inherit;
    background-color: var(--tl-color-accent);
  }

  .tempos {
    display: block flex;
    justify-content: space-between;
    gap: var(--tl-space-sm);
    color: var(--tl-color-text-muted);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
  }

  .acoes {
    display: block flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--tl-space-sm);
    margin-block-start: var(--tl-space-xs);
  }
</style>
