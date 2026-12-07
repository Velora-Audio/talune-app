<script module lang="ts">
  import {
    catalogAlbum,
    catalogArtist,
    catalogHome,
    catalogPlaylist,
    libraryRecents,
    queuePlay,
    queueTrack,
  } from '../lib/ipc/commands';
  import { MOLDE_DE_CAPA_LOCAL } from '../lib/ipc/capas';
  import { itemDoUltimoOuvido } from '../lib/ipc/recentes';
  import { derivarRegiao } from '../lib/ipc/regiao';
  import { idiomaAtual } from '../lib/i18n/idioma.svelte';
  import { sessaoAuth } from '../lib/ipc/sessaoAuth.svelte';
  import { codigoDoErro, engineIndisponivel, mensagemDoErro } from '../lib/ipc/falha';
  import type { CatalogHomeItem, CatalogHomePage, FeedHome } from '../lib/ipc/types';
  import type { ItemTrilho } from '../components/comum/Trilho.svelte';
  import { origemDaColecao, origemDaSecao } from '../lib/tocador/origem';
  import { destinoDaSecaoHome } from '../lib/verTudo';
  import { homeSnapshot } from '../lib/homeSnapshot.svelte';

  export interface EstadoHome {
    carregando: boolean;
    aba: FeedHome;
    pagina: CatalogHomePage | null;
    erro: string | null;
    offline: boolean;
    exigeLogin: boolean;
  }

  export interface AbaHome {
    id: FeedHome;
    rotulo: string;
  }

  const LIMITE_HOME = 20;

  export const ABAS_HOME: readonly AbaHome[] = [
    { id: 'for_you', rotulo: 'For you' },
    { id: 'editorial', rotulo: 'Editorial' },
    { id: 'uploads', rotulo: 'Uploads' },
  ];

  export const FEEDS_SEM_FONTE: readonly FeedHome[] = ['uploads'];

  export function feedSemFonte(feed: FeedHome): boolean {
    return FEEDS_SEM_FONTE.includes(feed);
  }

  export function itemDoTrilho(item: CatalogHomeItem): ItemTrilho {
    return {
      id: item.id,
      titulo: item.title,
      subtitulo: item.subtitle,
      imagemId: item.imageId,
      tipo: item.type,
      artistaId: item.artistId ?? null,
      albumId: item.albumId ?? null,
      explicito: item.explicit,
    };
  }

  export const estadoHome = $state<EstadoHome>({
    carregando: true,
    aba: 'for_you',
    pagina: null,
    erro: null,
    offline: false,
    exigeLogin: false,
  });

  let cacheAudiencia: string | null = null;
  let cache: Partial<Record<FeedHome, CatalogHomePage>> = {};

  export { derivarRegiao };

  function audienciaDaSessao(): string {
    return sessaoAuth.logada ? 'user' : 'guest';
  }

  function descreverFalha(erro: unknown): string {
    return mensagemDoErro(erro, 'O core não respondeu ao pedido da home.');
  }

  export function trocarAba(feed: FeedHome): void {
    if (estadoHome.aba !== feed) {
      estadoHome.aba = feed;
    }
  }

  export function recarregarAba(): void {
    delete cache[estadoHome.aba];
    void carregarHome(estadoHome.aba);
  }

  export async function renovarPaginaDaAba(): Promise<void> {
    const feed = estadoHome.aba;
    if (feedSemFonte(feed)) {
      return;
    }
    const audiencia = audienciaDaSessao();
    const { country, locale } = derivarRegiao(idiomaAtual.atual);
    try {
      const pagina = await catalogHome({ feed, limit: LIMITE_HOME, country, locale });
      if (feed !== estadoHome.aba || audiencia !== audienciaDaSessao()) {
        return;
      }
      cache[feed] = pagina;
      estadoHome.pagina = pagina;
    } catch {
      delete cache[feed];
    }
  }

  export async function carregarHome(feed: FeedHome = estadoHome.aba): Promise<void> {
    if (feedSemFonte(feed)) {
      if (feed === estadoHome.aba) {
        estadoHome.pagina = null;
        estadoHome.erro = null;
        estadoHome.offline = false;
        estadoHome.exigeLogin = false;
        estadoHome.carregando = false;
      }
      return;
    }

    const audiencia = audienciaDaSessao();
    const { country, locale } = derivarRegiao(idiomaAtual.atual);

    if (cacheAudiencia !== audiencia) {
      cache = {};
      cacheAudiencia = audiencia;
    }

    const pronto = cache[feed];
    if (pronto) {
      if (feed === estadoHome.aba) {
        estadoHome.pagina = pronto;
        estadoHome.erro = null;
        estadoHome.offline = false;
        estadoHome.exigeLogin = false;
        estadoHome.carregando = false;
      }
      return;
    }

    estadoHome.carregando = true;
    estadoHome.erro = null;
    estadoHome.offline = false;
    estadoHome.exigeLogin = false;
    estadoHome.pagina = null;

    let pagina: CatalogHomePage;
    try {
      pagina = await catalogHome({ feed, limit: LIMITE_HOME, country, locale });
    } catch (erro) {
      if (feed !== estadoHome.aba || audiencia !== audienciaDaSessao()) {
        return;
      }
      estadoHome.pagina = null;
      if (codigoDoErro(erro) === 'unauthorized') {
        estadoHome.exigeLogin = true;
      } else {
        estadoHome.erro = descreverFalha(erro);
        estadoHome.offline = engineIndisponivel(erro, estadoHome.erro);
      }
      estadoHome.carregando = false;
      return;
    }

    if (feed !== estadoHome.aba || audiencia !== audienciaDaSessao()) {
      return;
    }
    cache[feed] = pagina;
    estadoHome.pagina = pagina;
    estadoHome.carregando = false;
    homeSnapshot.salvar(feed, pagina);
  }
</script>

<script lang="ts">
  import { untrack } from 'svelte';
  import HeroContinuar from '../components/comum/HeroContinuar.svelte';
  import Icone from '../components/Icone.svelte';
  import Segmentado from '../components/comum/Segmentado.svelte';
  import BotaoSegmentado from '../components/comum/BotaoSegmentado.svelte';
  import Cartao from '../components/comum/Cartao.svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import { recargaDeCapas } from '../lib/ipc/recargaDeCapas.svelte';
  import { getTocador } from '../lib/tocador/Tocador.svelte';
  import Trilho, { destinoFaixaNoAlbum } from '../components/comum/Trilho.svelte';
  import GradePaginada from '../components/comum/GradePaginada.svelte';
  import type { CatalogHomeSection } from '../lib/ipc/types';
  import { dicionarioAtivo, t } from '../lib/i18n/index';

  const dicio = $derived(dicionarioAtivo());
  const textoConviteGeral = $derived(t(dicio, 'home.convite.geral'));
  const textoConviteSecao = $derived(t(dicio, 'home.convite.secao.texto'));

  const logada = $derived(sessaoAuth.logada);
  const pagina = $derived(estadoHome.pagina);
  const secoes = $derived(pagina?.sections ?? []);
  const imagens = $derived(pagina?.images ?? null);
  const abaAtiva = $derived(estadoHome.aba);

  const trilhos = $derived(
    secoes.filter((secao) => secao.items.length > 0 && (logada || !secao.requiresSession)),
  );

  const convite = $derived(logada ? null : (secoes.find((secao) => secao.requiresSession) ?? null));

  const conviteDeVisitante = $derived(!logada && convite === null && pagina?.audience === 'guest');

  const destaque = $derived(
    logada && pagina?.audience === 'user' ? (trilhos[0]?.items[0] ?? null) : null,
  );

  const secaoDoDestaque = $derived(
    destaque ? (trilhos.find((secao) => secao.items[0]?.id === destaque.id) ?? null) : null,
  );

  const tocador = getTocador();

  let ultimoOuvido = $state<ItemTrilho | null>(null);

  $effect(() => {
    if (estadoHome.exigeLogin) sessaoAuth.encerrar();
  });

  $effect(() => {
    if (!logada) {
      ultimoOuvido = null;
      return;
    }
    let ativo = true;
    libraryRecents()
      .then((dias) => {
        if (ativo) ultimoOuvido = itemDoUltimoOuvido(dias);
      })
      .catch(() => {
        if (ativo) ultimoOuvido = null;
      });
    return () => {
      ativo = false;
    };
  });

  function itensDe(secao: CatalogHomeSection): ItemTrilho[] {
    return secao.items.map(itemDoTrilho);
  }

  function abrirItem(itemId: string, itemTipo?: string, albumId?: string | null): void {
    if (itemTipo === 'track' && albumId) {
      location.hash = destinoFaixaNoAlbum(albumId, itemId);
      return;
    }
    const query = itemTipo ? `?tipo=${itemTipo}` : '';
    location.hash = `#/detail/${itemId}${query}`;
  }

  function navegarAbas(evento: KeyboardEvent): void {
    if (
      evento.key !== 'ArrowLeft' &&
      evento.key !== 'ArrowRight' &&
      evento.key !== 'Home' &&
      evento.key !== 'End'
    ) {
      return;
    }
    const alvo = evento.target;
    if (!(alvo instanceof HTMLElement) || alvo.getAttribute('role') !== 'tab') return;
    const lista = evento.currentTarget;
    if (!(lista instanceof HTMLElement)) return;
    const abas = [...lista.querySelectorAll<HTMLElement>('[role="tab"]')];
    const atual = abas.indexOf(alvo);
    if (atual === -1 || abas.length === 0) return;
    evento.preventDefault();
    const indice =
      evento.key === 'Home'
        ? 0
        : evento.key === 'End'
          ? abas.length - 1
          : (atual + (evento.key === 'ArrowRight' ? 1 : -1) + abas.length) % abas.length;
    const aba = ABAS_HOME[indice];
    const proxima = abas[indice];
    if (!aba || !proxima) return;
    trocarAba(aba.id);
    proxima.focus();
  }

  async function tocarCartao(item: ItemTrilho, secaoTitulo = ''): Promise<void> {
    try {
      if (item.tipo === 'track') {
        await queueTrack(item.id);
        const origem = secaoTitulo.trim() === '' ? null : origemDaSecao(secaoTitulo);
        await queuePlay(item.id, origem);
        await tocador.atualizar();
        return;
      }
      const pagina =
        item.tipo === 'artist'
          ? await catalogArtist(item.id)
          : item.tipo === 'playlist'
            ? await catalogPlaylist(item.id)
            : await catalogAlbum(item.id);
      const secaoFaixas = pagina.sections.find((s) => s.kind === 'tracks' || s.kind === 'top_tracks');
      const ids = (secaoFaixas?.items ?? [])
        .filter((f) => f.type === 'track')
        .map((f) => f.id)
        .filter((id) => id.length > 0);
      const origem = origemDaColecao(item.tipo, item.id, item.titulo);
      if (!(await tocador.tocarLista(ids, 0, origem))) abrirItem(item.id, item.tipo, item.albumId ?? null);
    } catch {
      abrirItem(item.id, item.tipo, item.albumId ?? null);
    }
  }

  let geracaoDeCapas = recargaDeCapas.geracao;
  // O snapshot restaura uma vez por montagem, fora do tracking: restaurar a
  // cada run recria o objeto (JSON.parse) e re-dispara o efeito em loop,
  // afogando o engine com catalog.home.
  let snapshotRestaurado = false;

  $effect(() => {
    recargaDeCapas.rearmar();
    const aba = estadoHome.aba;
    if (!snapshotRestaurado) {
      snapshotRestaurado = true;
      untrack(() => {
        if (!estadoHome.pagina && !estadoHome.erro) {
          homeSnapshot.restaurar(aba);
          if (homeSnapshot.pagina) {
            estadoHome.pagina = homeSnapshot.pagina;
            estadoHome.carregando = false;
          }
        }
      });
    }
    void carregarHome(aba);
  });

  $effect(() => {
    const geracao = recargaDeCapas.geracao;
    if (geracao !== geracaoDeCapas) {
      geracaoDeCapas = geracao;
      void renovarPaginaDaAba();
    }
  });
</script>

{#snippet conviteDeLogin(chamada: string, titulo: string, texto: string)}
  <article class="convite" aria-labelledby="home-convite">
    <p class="convite-chamada">{chamada}</p>

    <div class="convite-corpo">
      <h2 id="home-convite" class="convite-titulo">{titulo}</h2>

      <p class="convite-texto">{texto}</p>

      <a class="convite-acao" href="#/auth">{t(dicio, 'home.entrar')}</a>
    </div>
  </article>
{/snippet}

{#snippet cartao(item: ItemTrilho)}
  <Cartao
    titulo={item.titulo}
    subtitulo={item.subtitulo}
    imagemId={item.imagemId}
    images={imagens}
    tipo={item.tipo}
    artistaId={item.artistaId}
    explicito={item.explicito}
    seloExtremo
    aoAbrir={() => abrirItem(item.id, item.tipo, item.albumId ?? null)}
    aoAbrirArtista={item.artistaId ? () => abrirItem(item.artistaId!, 'artist') : null}
    aoTocar={() => void tocarCartao(item)}
  />
{/snippet}

<section class="rota" aria-labelledby="home-title">
  <h1 id="home-title" class="tl-visualmente-oculto" data-focus-key="route-home" tabindex="-1">{t(dicio, 'home.titulo')}</h1>

  <Segmentado rotulo={t(dicio, 'home.feeds.rotulo')} aoTeclar={navegarAbas}>
    {#each ABAS_HOME as aba (aba.id)}
      <BotaoSegmentado
        id={`home-aba-${aba.id}`}
        texto={aba.rotulo}
        rotulo={aba.rotulo}
        papel="tab"
        selecionado={aba.id === abaAtiva}
        controle="home-painel"
        indice={aba.id === abaAtiva ? 0 : -1}
        aoClicar={() => trocarAba(aba.id)}
      />
    {/each}
  </Segmentado>

  <div id="home-painel" class="painel" role="tabpanel" aria-labelledby={`home-aba-${abaAtiva}`}>
    {#if estadoHome.carregando}
      <Esqueleto variante="trilhos" rotulo={t(dicio, 'home.carregando')} />
    {:else if feedSemFonte(abaAtiva)}
      <Vazio
        titulo={t(dicio, 'home.uploads.titulo')}
        corpo={t(dicio, 'home.uploads.corpo')}
      />
    {:else if estadoHome.exigeLogin}
      {@render conviteDeLogin(t(dicio, 'home.titulo'), t(dicio, 'home.convite.titulo'), textoConviteGeral)}
    {:else if estadoHome.erro}
      <Falha
        mensagem={estadoHome.erro}
        offline={estadoHome.offline}
        aoTentarDeNovo={() => recarregarAba()}
      />
    {:else if secoes.length === 0}
      <Vazio
        titulo={t(dicio, 'home.vazio.titulo')}
        corpo={t(dicio, 'home.vazio.corpo')}
        acaoRotulo={t(dicio, 'home.tentar')}
        aoAcao={() => recarregarAba()}
      />
    {:else}
      <div class="secoes">
        {#if ultimoOuvido}
          <HeroContinuar
            titulo={ultimoOuvido.titulo}
            subtitulo={ultimoOuvido.subtitulo}
            tipo={ultimoOuvido.tipo}
            imagemId={ultimoOuvido.imagemId}
            images={imagens ?? MOLDE_DE_CAPA_LOCAL}
            aoContinuar={() => void tocarCartao(ultimoOuvido!)}
            aoVerDetalhe={() => abrirItem(ultimoOuvido!.id, ultimoOuvido!.tipo, ultimoOuvido!.albumId ?? null)}
          />
        {:else if destaque}
          <HeroContinuar
            titulo={destaque.title}
            subtitulo={destaque.subtitle}
            tipo={destaque.type}
            imagemId={destaque.imageId}
            images={imagens}
            aoContinuar={() => void tocarCartao(itemDoTrilho(destaque), secaoDoDestaque?.title ?? '')}
            aoVerDetalhe={() => abrirItem(destaque.id, destaque.type, destaque.albumId ?? null)}
          />
        {/if}

        {#if logada}
          <a
            class="tile-musicas"
            href="#/library/faixas"
            aria-label={t(dicio, 'home.musicas.acao')}
          >
            <span class="tile-capa" aria-hidden="true">
              <Icone nome="favorito" tamanho="grande" preenchido />
            </span>
            <span class="tile-texto">
              <span class="tile-chamada">{t(dicio, 'home.musicas.chamada')}</span>
              <span class="tile-titulo">{t(dicio, 'home.musicas.titulo')}</span>
              <span class="tile-desc">{t(dicio, 'home.musicas.texto')}</span>
            </span>
          </a>
        {/if}

        {#each trilhos as secao (secao.id)}
          {#if secao.nextCursor}
            <GradePaginada
              titulo={secao.title}
              subtitulo={secao.subtitle}
              itens={itensDe(secao)}
              images={imagens}
              verTudo={destinoDaSecaoHome(secao)}
              aoAbrirItem={abrirItem}
              aoTocarItem={(item) => void tocarCartao(item, secao.title)}
            />
          {:else}
            <Trilho
              titulo={secao.title}
              subtitulo={secao.subtitle}
              itens={itensDe(secao)}
              images={imagens}
              verTudo={destinoDaSecaoHome(secao)}
              aoAbrirItem={abrirItem}
              aoTocarItem={(item) => void tocarCartao(item, secao.title)}
              cartao={cartao}
            />
          {/if}
        {/each}

        {#if convite}
          {@render conviteDeLogin(convite.title, t(dicio, 'home.convite.secao.titulo'), textoConviteSecao)}
        {:else if conviteDeVisitante}
          {@render conviteDeLogin(t(dicio, 'home.titulo'), t(dicio, 'home.convite.titulo'), textoConviteGeral)}
        {/if}
      </div>
    {/if}
  </div>
</section>

<style>
  .rota {
    display: block grid;
    gap: var(--tl-space-xl);
    min-inline-size: 0;
    max-inline-size: var(--tl-size-content-max);
    margin-inline: auto;
  }

  .painel {
    display: block grid;
    min-inline-size: 0;
  }

  .secoes {
    display: block grid;
    gap: var(--tl-space-xxl);
    min-inline-size: 0;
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

    @media (pointer: coarse) {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .convite-acao {
      transition: background-color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }

  .tile-musicas {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-md);
    padding-block: var(--tl-space-md);
    padding-inline: var(--tl-space-md);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    text-decoration: none;

    &:hover {
      background-color: var(--tl-color-overlay-hover);
    }
  }

  .tile-capa {
    display: block grid;
    place-items: center;
    flex: none;
    inline-size: var(--tl-size-cover-row);
    block-size: var(--tl-size-cover-row);
    border-radius: var(--tl-radius-art);
    background:
      linear-gradient(
        to bottom right,
        var(--tl-accent-efetivo),
        color-mix(in oklab, var(--tl-accent-efetivo) 35%, var(--tl-color-surface-raised))
      );
    color: var(--tl-color-text-primary);
  }

  .tile-texto {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .tile-chamada {
    color: var(--tl-color-accent);
    font-size: var(--tl-type-label-size);
    font-weight: var(--tl-type-label-weight);
    letter-spacing: var(--tl-type-label-tracking);
    line-height: var(--tl-type-label-line-height);
    text-transform: var(--tl-type-label-transform);
  }

  .tile-titulo {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-size);
    font-weight: var(--tl-type-weight-semibold);
  }

  .tile-desc {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
  }
</style>
