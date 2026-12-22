<script module lang="ts">
  import type { LibraryHistoryEntry } from '../lib/ipc/types';

  const OPCOES_DIA = { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' } as const;

  const OPCOES_HORA = { hour: '2-digit', minute: '2-digit', hourCycle: 'h23' } as const;

  export function rotaDoAlbumHistorico(albumId: string): string {
    return `/detail/${encodeURIComponent(albumId)}?tipo=album`;
  }

  export function rotaDaExecucao(entrada: LibraryHistoryEntry): string | null {
    const albumId = entrada.albumId?.trim() ?? '';
    if (albumId === '') return null;
    return `${rotaDoAlbumHistorico(albumId)}&faixa=${encodeURIComponent(entrada.trackId)}`;
  }

  export function rotuloDoDia(dia: string, locale = 'pt-BR'): string {
    const [ano, mes, numero] = dia.split('-').map(Number);
    return new Intl.DateTimeFormat(locale, OPCOES_DIA).format(
      new Date(ano ?? 0, (mes ?? 1) - 1, numero ?? 1),
    );
  }

  export function horaDaExecucao(instanteMs: number, locale = 'pt-BR'): string {
    return new Intl.DateTimeFormat(locale, OPCOES_HORA).format(new Date(instanteMs));
  }
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import Botao from '../components/comum/Botao.svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import Icone from '../components/Icone.svelte';
  import { historicoCompleto, HistoricoCompleto } from '../lib/historicoCompleto.svelte';
  import { sessaoAuth } from '../lib/ipc/sessaoAuth.svelte';
  import { dicionarioAtivo, idiomaAtual, t } from '../lib/i18n/index';
  import { falhaDeCapa } from '../lib/ipc/capaFalha';
  import { MOLDE_DE_CAPA_LOCAL, urlDaCapa } from '../lib/ipc/capas';
  import { agruparHistorico } from '../lib/ipc/historico';
  import { iniciaisDe } from '../lib/iniciais';
  import { formatarTempoMs } from '../lib/tocador/tempo';
  import { getTocador } from '../lib/tocador/Tocador.svelte';
  import { origemDaSecao } from '../lib/tocador/origem';

  let { historico = historicoCompleto }: { historico?: HistoricoCompleto } = $props();

  const dicio = $derived(dicionarioAtivo());
  const idioma = $derived(idiomaAtual.atual);
  const tocador = getTocador();

  const TAMANHO_CAPA = 160;

  const dias = $derived(agruparHistorico(historico.entradas));
  const semLinhas = $derived(historico.entradas.length === 0);
  const semSessao = $derived(historico.codigo === 'unauthorized');

  $effect(() => {
    if (semSessao) sessaoAuth.encerrar();
  });

  onMount(() => {
    void historico.carregarPrimeira();
  });

  function capaDe(imageId: string | null): string | null {
    return urlDaCapa(MOLDE_DE_CAPA_LOCAL, imageId, TAMANHO_CAPA);
  }

  function idsDoDia(entradas: readonly LibraryHistoryEntry[]): string[] {
    return entradas.map((entrada) => entrada.trackId).filter((id) => id.trim().length > 0);
  }

  function entradasDoDia(dia: { blocos: Array<{ tipo: string; entrada?: LibraryHistoryEntry; entradas?: LibraryHistoryEntry[] }> }): LibraryHistoryEntry[] {
    return dia.blocos.flatMap((bloco) =>
      bloco.tipo === 'album' ? (bloco.entradas ?? []) : bloco.entrada ? [bloco.entrada] : [],
    );
  }

  async function tocar(entrada: LibraryHistoryEntry, dia: readonly LibraryHistoryEntry[]): Promise<void> {
    const ids = idsDoDia(dia);
    const indice = ids.indexOf(entrada.trackId);
    if (indice < 0) return;
    await tocador.tocarLista(ids, indice, origemDaSecao(t(dicio, 'biblioteca.historico.titulo')));
  }

  async function tocarDia(dia: readonly LibraryHistoryEntry[]): Promise<void> {
    const primeira = dia[0];
    if (primeira === undefined) return;
    await tocar(primeira, dia);
  }
</script>

{#snippet arte(imageId: string | null, nome: string | null)}
  {@const capa = capaDe(imageId)}
  <span class="arte" aria-hidden="true">
    <span class="iniciais">{iniciaisDe(nome)}</span>
    {#if capa}
      <img class="capa" src={capa} alt="" loading="lazy" {@attach falhaDeCapa(capa)} />
    {/if}
  </span>
{/snippet}

{#snippet linha(entrada: LibraryHistoryEntry, comArte: boolean, dia: readonly LibraryHistoryEntry[])}
  {@const destino = rotaDaExecucao(entrada)}
  {@const titulo = entrada.title ?? t(dicio, 'biblioteca.historico.faixaSemTitulo')}
  <div class="linha" data-com-arte={comArte ? '' : undefined}>
    {#if comArte}
      {@render arte(entrada.imageId, titulo)}
    {/if}
    <span class="texto">
      {#if destino}
        <a class="titulo titulo-link" href={'#' + destino}>{titulo}</a>
      {:else}
        <span class="titulo">{titulo}</span>
      {/if}
      {#if entrada.artist}
        <span class="detalhe">{entrada.artist}</span>
      {/if}
    </span>
    <button
      type="button"
      class="tocar"
      aria-label={t(dicio, 'comum.reproduzir-titulo', { titulo })}
      onclick={() => void tocar(entrada, dia)}
    >
      <Icone nome="tocar" tamanho="pequeno" />
    </button>
    <time class="hora" datetime={new Date(entrada.playedAt).toISOString()}>
      {horaDaExecucao(entrada.playedAt, idioma)}
    </time>
    {#if entrada.durationMs !== null}
      <span class="duracao">{formatarTempoMs(entrada.durationMs)}</span>
    {/if}
  </div>
{/snippet}

<section class="rota" aria-labelledby="historico-title">
  <h1 id="historico-title" class="tl-visualmente-oculto" data-focus-key="route-library-historico" tabindex="-1">{t(dicio, 'biblioteca.historico.titulo')}</h1>

  {#if historico.carregando && semLinhas}
    <Esqueleto variante="lista" rotulo={t(dicio, 'biblioteca.historico.esqueleto')} quantidade={8} />
  {:else if semSessao && semLinhas}
    <article class="convite" aria-labelledby="historico-convite">
      <p class="convite-chamada">{t(dicio, 'so-com-sessao')}</p>
      <div class="convite-corpo">
        <h2 id="historico-convite" class="convite-titulo">{t(dicio, 'entre-sincronizar')}</h2>
        <p class="convite-texto">{t(dicio, 'biblioteca.historico.convite.texto')}</p>
        <a class="convite-acao" href="#/auth">{t(dicio, 'entrar-tidal')}</a>
      </div>
    </article>
  {:else if historico.erro && semLinhas && !semSessao}
    <Falha
      mensagem={historico.erro}
      offline={historico.offline}
      aoTentarDeNovo={() => void historico.carregarPrimeira()}
    />
  {:else if semLinhas}
    <Vazio
      titulo={t(dicio, 'biblioteca.historico.vazio.titulo')}
      corpo={t(dicio, 'biblioteca.historico.vazio.corpo')}
      glifo="recentes"
    />
  {:else}
    {#if semSessao}
      <p class="erro" role="alert">{t(dicio, 'so-com-sessao')} <a href="#/auth">{t(dicio, 'entrar-tidal')}</a></p>
    {/if}
    {#each dias as dia (dia.dia)}
      {@const doDia = entradasDoDia(dia)}
      <section class="dia" aria-labelledby={`historico-dia-${dia.dia}`}>
        <header class="dia-cabecalho">
          <h2 id={`historico-dia-${dia.dia}`} class="dia-titulo">
            <time datetime={dia.dia}>{rotuloDoDia(dia.dia, idioma)}</time>
          </h2>
          <button
            type="button"
            class="dia-tocar"
            aria-label={t(dicio, 'comum.reproduzir')}
            title={t(dicio, 'comum.reproduzir')}
            disabled={doDia.length === 0}
            onclick={() => void tocarDia(doDia)}
          >
            <Icone nome="tocar" tamanho="pequeno" />
          </button>
        </header>
        <ul class="lista">
          {#each dia.blocos as bloco (bloco.tipo === 'album' ? `album:${bloco.entradas[0]?.playId}` : `linha:${bloco.entrada.playId}`)}
            {#if bloco.tipo === 'album'}
              <li class="album">
                <div class="album-cabecalho">
                  {@render arte(bloco.imageId, bloco.album)}
                  <a class="album-titulo" href={'#' + rotaDoAlbumHistorico(bloco.albumId)}>
                    {bloco.album ?? t(dicio, 'biblioteca.historico.albumSemTitulo')}
                  </a>
                </div>
                <ul class="faixas">
                  {#each bloco.entradas as entrada (entrada.playId)}
                    <li>{@render linha(entrada, false, bloco.entradas)}</li>
                  {/each}
                </ul>
              </li>
            {:else}
              <li>{@render linha(bloco.entrada, true, doDia)}</li>
            {/if}
          {/each}
        </ul>
      </section>
    {/each}

    {#if historico.erroMais}
      <Falha mensagem={historico.erroMais} aoTentarDeNovo={() => void historico.carregarMais()} />
    {/if}

    {#if historico.temMais}
      <div class="mais">
        <Botao desabilitado={historico.carregandoMais} aoClicar={() => void historico.carregarMais()}>
          {historico.carregandoMais ? t(dicio, 'carregando') : t(dicio, 'carregar-mais')}
        </Botao>
      </div>
    {/if}
  {/if}
</section>

<style>
  .rota {
    display: block grid;
    gap: var(--tl-space-xl);
    min-inline-size: 0;
    max-inline-size: var(--tl-size-content-max);
    margin-inline: auto;
  }

  .erro {
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
    text-wrap: pretty;
  }

  .erro a {
    color: var(--tl-color-text-primary);
    text-decoration: underline;
    text-underline-offset: var(--tl-space-xxs);

    &:hover {
      color: var(--tl-color-accent);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .convite {
    display: block grid;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
    padding: var(--tl-space-xl);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-xl);
    background-color: var(--tl-color-surface);
  }

  .convite-chamada {
    color: var(--tl-color-accent);
    font-size: var(--tl-type-label-size);
    font-weight: var(--tl-type-label-weight);
    letter-spacing: var(--tl-type-label-tracking);
    line-height: var(--tl-type-label-line-height);
    text-transform: var(--tl-type-label-transform);
  }

  .convite-corpo {
    display: block grid;
    justify-items: start;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .convite-titulo {
    max-inline-size: 24ch;
    text-wrap: balance;
  }

  .convite-texto {
    max-inline-size: 60ch;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }

  .convite-acao {
    display: inline flex;
    align-items: center;
    justify-content: center;
    min-block-size: var(--tl-size-control-height-desktop);
    padding-inline: var(--tl-space-lg);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-text-primary);
    color: var(--tl-color-background);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-semibold);
    text-wrap: pretty;

    &:hover {
      background-color: color-mix(
        in oklab,
        var(--tl-color-text-primary) 84%,
        var(--tl-color-text-secondary)
      );
    }
  }

  .dia {
    display: block grid;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .dia-cabecalho {
    display: block flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .dia-titulo {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-title-small-size);
    line-height: var(--tl-type-title-small-line-height);
    text-transform: capitalize;
    text-wrap: pretty;
  }

  .dia-tocar {
    display: block grid;
    place-items: center;
    flex: none;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-surface);
    color: var(--tl-color-text-secondary);

    &:hover:not(:disabled) {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }

    &:disabled {
      opacity: var(--tl-opacity-muted);
    }
  }

  .lista,
  .faixas {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .album {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
    padding-block: var(--tl-space-xs);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface);
  }

  .album-cabecalho {
    display: block grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: var(--tl-space-md);
    padding-inline: var(--tl-space-sm);
  }

  .album-titulo {
    overflow: hidden;
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-size);
    font-weight: var(--tl-type-weight-semibold);
    text-overflow: ellipsis;
    white-space: nowrap;

    &:hover {
      text-decoration: underline;
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .faixas {
    padding-inline-start: calc(var(--tl-size-cover-row) + var(--tl-space-md) + var(--tl-space-sm));
  }

  .linha {
    display: block grid;
    grid-template-columns: minmax(0, 1fr) auto auto auto;
    align-items: center;
    gap: var(--tl-space-md);
    min-block-size: var(--tl-size-track-row);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
  }

  .linha[data-com-arte] {
    grid-template-columns: auto minmax(0, 1fr) auto auto auto;
  }

  .tocar {
    display: block grid;
    place-items: center;
    flex: none;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-secondary);
    opacity: 0;

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      opacity: 1;
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  .linha:hover .tocar,
  .linha:focus-within .tocar {
    opacity: 1;
  }

  @media (hover: none) {
    .tocar {
      opacity: 1;
    }
  }

  .texto {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .titulo {
    overflow: hidden;
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .titulo-link {
    &:hover {
      text-decoration: underline;
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .detalhe {
    overflow: hidden;
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .hora,
  .duracao {
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
  }

  .arte {
    display: block grid;
    place-items: center;
    overflow: hidden;
    inline-size: var(--tl-size-cover-row);
    block-size: var(--tl-size-cover-row);
    border-radius: var(--tl-radius-art);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-secondary);
  }

  .arte > * {
    grid-area: 1 / 1;
  }

  .iniciais {
    font-size: var(--tl-type-caption-size);
    font-weight: var(--tl-type-weight-semibold);
  }

  .capa {
    display: block flow;
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
  }

  .mais {
    display: block flex;
    justify-content: center;
    padding-block-start: var(--tl-space-sm);
  }

  @media (pointer: coarse) {
    .convite-acao {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .convite-acao {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
