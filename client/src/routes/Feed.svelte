<script module lang="ts">
  import type { CollectionFeedEntry, CollectionFeedPage, CatalogDetailItem } from '../lib/ipc/types';
  import { mensagemDoErro, codigoDoErro } from '../lib/ipc/falha';
  import { destinoFaixaNoAlbum } from '../components/comum/Trilho.svelte';

  export type GrupoFeed = 'este_mes' | 'mes_passado' | 'anteriores';

  export interface SecaoFeed {
    id: GrupoFeed;
    titulo: string;
    entradas: CollectionFeedEntry[];
  }

  export const LIMITE_FEED = 50;

  export const GRUPOS_FEED: readonly { id: GrupoFeed; titulo: string }[] = [
    { id: 'este_mes', titulo: 'Este mês' },
    { id: 'mes_passado', titulo: 'Mês passado' },
    { id: 'anteriores', titulo: 'Anteriores' },
  ];

  export function mesDe(data: string): number | null {
    const texto = data.slice(0, 10);
    if (!/^\d{4}-\d{2}-\d{2}$/.test(texto)) return null;
    const ano = Number.parseInt(texto.slice(0, 4), 10);
    const mes = Number.parseInt(texto.slice(5, 7), 10);
    if (!Number.isFinite(ano) || !Number.isFinite(mes) || mes < 1 || mes > 12) return null;
    return ano * 12 + mes - 1;
  }

  export function grupoDoFeed(data: string, hoje: Date = new Date()): GrupoFeed {
    const mes = mesDe(data);
    const atual = hoje.getFullYear() * 12 + hoje.getMonth();
    if (mes === null) return 'anteriores';
    if (mes >= atual) return 'este_mes';
    if (mes === atual - 1) return 'mes_passado';
    return 'anteriores';
  }

  export function secoesDoFeed(
    entradas: CollectionFeedEntry[],
    hoje: Date = new Date(),
  ): SecaoFeed[] {
    const porGrupo: Record<GrupoFeed, CollectionFeedEntry[]> = {
      este_mes: [],
      mes_passado: [],
      anteriores: [],
    };
    for (const entrada of entradas) {
      porGrupo[grupoDoFeed(entrada.occurredAt, hoje)].push(entrada);
    }
    return GRUPOS_FEED.map((grupo) => ({
      ...grupo,
      entradas: porGrupo[grupo.id],
    })).filter((grupo) => grupo.entradas.length > 0);
  }

  export function rotaDaEntrada(item: CatalogDetailItem): string {
    if (item.type === 'track' && item.albumId) {
      return destinoFaixaNoAlbum(item.albumId, item.id);
    }
    const tipo = item.type === 'playlist' ? 'playlist' : item.type === 'artist' ? 'artist' : 'album';
    return `#/detail/${encodeURIComponent(item.id)}?tipo=${tipo}`;
  }

  export function descreverErroFeed(erro: unknown, fallback: string): string {
    return mensagemDoErro(erro, fallback);
  }

  export function precisaDeLogin(erro: unknown): boolean {
    return codigoDoErro(erro) === 'unauthorized';
  }

  export function totalNaoVisto(pagina: CollectionFeedPage | null): number {
    return pagina?.unseenTotal ?? 0;
  }
</script>

<script lang="ts">
  import Cartao from '../components/comum/Cartao.svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import Trilho, { type ItemTrilho } from '../components/comum/Trilho.svelte';
  import {
    catalogAlbum,
    catalogPlaylist,
    collectionFeed,
    queuePlay,
    queueTrack,
  } from '../lib/ipc/commands';
  import { engineIndisponivel } from '../lib/ipc/falha';
  import { recargaDeCapas } from '../lib/ipc/recargaDeCapas.svelte';
  import { sessaoAuth } from '../lib/ipc/sessaoAuth.svelte';
  import { origemDaColecao, origemDaSecao } from '../lib/tocador/origem';
  import { getTocador } from '../lib/tocador/Tocador.svelte';
  import { dicionarioAtivo, formatarNumero, idiomaAtual, plural, t } from '../lib/i18n/index';

  const tocador = getTocador();
  const dicio = $derived(dicionarioAtivo());

  const logada = $derived(sessaoAuth.logada);

  let pagina = $state<CollectionFeedPage | null>(null);
  let carregando = $state(true);
  let erro = $state<string | null>(null);
  let offline = $state(false);
  let exigeLogin = $state(false);
  let pedidoAtual = 0;
  let ultimaSessao: boolean | null = null;

  const secoes = $derived(
    secoesDoFeed(pagina?.entries ?? []).map((secao) => ({
      ...secao,
      titulo: t(dicio, `feed.grupo.${secao.id}`),
    })),
  );
  const porChave = $derived(
    new Map(
      (pagina?.entries ?? []).map((entrada) => [
        chaveDaEntrada(tipoDoItem(entrada.item), entrada.item.id),
        entrada,
      ]),
    ),
  );
  const naoVistos = $derived(totalNaoVisto(pagina));
  const naoVistosTexto = $derived.by(() => {
    const forma = plural(naoVistos, 'um', 'outros', idiomaAtual.atual);
    return t(dicio, `feed.nao-vistos.${forma}`, {
      total: formatarNumero(naoVistos, idiomaAtual.atual),
    });
  });
  const vazia = $derived(
    logada && !exigeLogin && !carregando && erro === null && (pagina?.entries.length ?? 0) === 0,
  );

  $effect(() => {
    if (exigeLogin) sessaoAuth.encerrar();
  });

  $effect(() => {
    const atual = logada;
    if (atual === ultimaSessao) return;
    ultimaSessao = atual;
    void carregar();
  });

  let geracaoDeCapas = recargaDeCapas.geracao;

  $effect(() => {
    recargaDeCapas.rearmar();
  });

  $effect(() => {
    const geracao = recargaDeCapas.geracao;
    if (geracao === geracaoDeCapas) return;
    geracaoDeCapas = geracao;
    void carregar();
  });

  async function carregar(): Promise<void> {
    const pedido = ++pedidoAtual;
    erro = null;
    offline = false;
    exigeLogin = false;
    if (!logada) {
      pagina = null;
      carregando = false;
      return;
    }
    carregando = true;
    try {
      const feed = await collectionFeed({ limit: LIMITE_FEED });
      if (pedido !== pedidoAtual) return;
      pagina = feed;
    } catch (falha) {
      if (pedido !== pedidoAtual) return;
      pagina = null;
      if (precisaDeLogin(falha)) {
        exigeLogin = true;
      } else {
        erro = descreverErroFeed(falha, t(dicio, 'feed.erro.nucleo'));
        offline = engineIndisponivel(falha, erro);
      }
    } finally {
      if (pedido === pedidoAtual) carregando = false;
    }
  }

  function abrir(item: CatalogDetailItem): void {
    location.hash = rotaDaEntrada(item);
  }

  function chaveDaEntrada(tipo: string, id: string): string {
    return `${tipo}:${id}`;
  }

  function tipoDoItem(item: CatalogDetailItem): 'playlist' | 'album' {
    return item.type === 'playlist' ? 'playlist' : 'album';
  }

  function itensDaSecao(secao: SecaoFeed): ItemTrilho[] {
    return secao.entradas.map((entrada) => ({
      id: entrada.item.id,
      titulo: entrada.item.title,
      subtitulo: entrada.item.subtitle,
      imagemId: entrada.item.imageId,
      tipo: tipoDoItem(entrada.item),
      tier: entrada.item.qualityTier,
      artistaId: entrada.item.artistId,
      albumId: entrada.item.albumId,
      explicito: entrada.item.explicit,
    }));
  }

  function entradaDoItem(item: ItemTrilho) {
    return porChave.get(chaveDaEntrada(item.tipo, item.id)) ?? null;
  }

  function ehNovo(item: ItemTrilho): boolean {
    return !(entradaDoItem(item)?.seen ?? true);
  }

  function abrirItem(id: string, tipo?: string, albumId?: string | null): void {
    const entrada = porChave.get(chaveDaEntrada(tipo ?? 'album', id));
    if (entrada) {
      abrir(entrada.item);
      return;
    }
    if (tipo === 'track' && albumId) {
      location.hash = destinoFaixaNoAlbum(albumId, id);
      return;
    }
    const tipoRota = tipo === 'playlist' ? 'playlist' : tipo === 'artist' ? 'artist' : 'album';
    location.hash = `#/detail/${encodeURIComponent(id)}?tipo=${tipoRota}`;
  }

  function tocarItem(item: ItemTrilho): void {
    const entrada = entradaDoItem(item);
    if (entrada) void tocar(entrada.item);
  }

  async function tocar(item: CatalogDetailItem): Promise<void> {
    try {
      if (item.type === 'track') {
        await queueTrack(item.id);
        await queuePlay(item.id, origemDaSecao('Feed'));
        await tocador.atualizar();
        return;
      }
      const tipo = item.type === 'playlist' ? 'playlist' : 'album';
      const detalhe =
        tipo === 'playlist' ? await catalogPlaylist(item.id) : await catalogAlbum(item.id);
      const secaoFaixas = detalhe.sections.find(
        (secao) => secao.kind === 'tracks' || secao.kind === 'top_tracks',
      );
      const ids = (secaoFaixas?.items ?? [])
        .filter((faixa) => faixa.type === 'track')
        .map((faixa) => faixa.id)
        .filter((id) => id.length > 0);
      const origem = origemDaColecao(tipo, item.id, item.title);
      if (!(await tocador.tocarLista(ids, 0, origem))) abrir(item);
    } catch {
      abrir(item);
    }
  }
</script>

{#snippet cartaoFeed(item: ItemTrilho)}
  <div class="entrada" data-novo={ehNovo(item) ? '' : undefined}>
    {#if ehNovo(item)}
      <span class="selo-novo">{t(dicio, 'feed.selo.novo')}</span>
    {/if}

    <Cartao
      titulo={item.titulo}
      subtitulo={item.subtitulo}
      imagemId={item.imagemId}
      images={pagina?.images ?? null}
      tipo={item.tipo}
      artistaId={item.artistaId}
      tier={item.tier}
      explicito={item.explicito}
      aoAbrir={() => abrirItem(item.id, item.tipo, item.albumId ?? null)}
      aoAbrirArtista={item.artistaId ? () => abrirItem(item.artistaId!, 'artist') : null}
      aoTocar={() => tocarItem(item)}
    />
  </div>
{/snippet}

<section class="rota" aria-labelledby="feed-title">
  <h1 id="feed-title" class="tl-visualmente-oculto" data-focus-key="route-feed" tabindex="-1">{t(dicio, 'feed.titulo')}</h1>

  {#if naoVistos > 0}
    <p class="tl-visualmente-oculto" aria-live="polite">
      {naoVistosTexto}
    </p>
  {/if}

  {#if !logada || exigeLogin}
    <article class="convite" aria-labelledby="feed-convite">
      <p class="convite-chamada">{t(dicio, 'feed.convite.chamada')}</p>

      <div class="convite-corpo">
        <h2 id="feed-convite" class="convite-titulo">{t(dicio, 'feed.convite.titulo')}</h2>

        <p class="convite-texto">
          {t(dicio, 'feed.convite.texto')}
        </p>

        <a class="convite-acao" href="#/auth">{t(dicio, 'entrar-tidal')}</a>
      </div>
    </article>
  {:else if carregando}
    <Esqueleto variante="grade" rotulo={t(dicio, 'feed.carregando')} quantidade={8} />
  {:else if erro}
    <Falha mensagem={erro} {offline} aoTentarDeNovo={() => void carregar()} />
  {:else if vazia}
    <Vazio
      titulo={t(dicio, 'feed.vazio.titulo')}
      corpo={t(dicio, 'feed.vazio.corpo')}
      acaoRotulo={t(dicio, 'tentar-de-novo')}
      aoAcao={() => void carregar()}
    />
  {:else}
    <div class="secoes">
      {#each secoes as secao (secao.id)}
        <Trilho
          titulo={secao.titulo}
          itens={itensDaSecao(secao)}
          aoAbrirItem={abrirItem}
          aoTocarItem={tocarItem}
          cartao={cartaoFeed}
        />
      {/each}
    </div>
  {/if}

  <p class="nota-explorar">
    {t(dicio, 'feed.nota.chamada')} <a href="#/explore">{t(dicio, 'feed.nota.acao')}</a>.
  </p>
</section>

<style>
  .rota {
    display: block grid;
    gap: var(--tl-space-xl);
    min-inline-size: 0;
    max-inline-size: var(--tl-size-content-max);
    margin-inline: auto;
  }

  .secoes {
    display: block grid;
    gap: var(--tl-space-xxl);
    min-inline-size: 0;
  }

  .entrada {
    position: relative;
    min-inline-size: 0;
  }

  .selo-novo {
    position: absolute;
    inset-block-start: var(--tl-space-xs);
    inset-inline-start: var(--tl-space-xs);
    z-index: 3;
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-xs);
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-accent);
    color: var(--tl-color-background);
    font-size: var(--tl-type-size-micro);
    font-weight: var(--tl-type-weight-semibold);
    pointer-events: none;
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

  .nota-explorar {
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }

  .nota-explorar a {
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
