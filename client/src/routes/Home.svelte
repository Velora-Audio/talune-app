<script module lang="ts">
  import { catalogAlbum, catalogArtist, catalogHome, queuePlay, queueTrack } from '../lib/ipc/commands';
  import { sessaoAuth } from '../lib/ipc/sessaoAuth.svelte';
  import type { CatalogHomeItem, CatalogHomePage, FeedHome } from '../lib/ipc/types';
  import type { ItemTrilho } from '../components/comum/Trilho.svelte';
  import { origemDaColecao, origemDaSecao } from '../lib/tocador/origem';

  export interface EstadoHome {
    carregando: boolean;
    aba: FeedHome;
    pagina: CatalogHomePage | null;
    erro: string | null;
  }

  export interface Regiao {
    country: string | null;
    locale: string | null;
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
      tier: item.qualityTier,
      artistaId: item.artistId ?? (item.type === 'album' ? 'fake-art-01' : null),
      albumId: item.albumId ?? null,
      explicito: item.explicit,
    };
  }

  export const estadoHome = $state<EstadoHome>({
    carregando: true,
    aba: 'for_you',
    pagina: null,
    erro: null,
  });

  let cacheAudiencia: string | null = null;
  let cache: Partial<Record<FeedHome, CatalogHomePage>> = {};

  export function derivarRegiao(idioma: string): Regiao {
    const locale = idioma.trim();
    if (locale.length === 0) {
      return { country: null, locale: null };
    }
    const partes = locale.split('-');
    const regiao = partes.slice(1).find((parte) => /^([A-Za-z]{2}|\d{3})$/.test(parte));
    return { country: regiao ? regiao.toUpperCase() : null, locale };
  }

  function idiomaDoNavegador(): string {
    return typeof navigator === 'undefined' ? '' : navigator.language;
  }

  function audienciaDaSessao(): string {
    return sessaoAuth.logada ? 'user' : 'guest';
  }

  function descreverFalha(erro: unknown): string {
    if (typeof erro === 'object' && erro !== null) {
      const mensagem = (erro as { message?: unknown }).message;
      if (typeof mensagem === 'string' && mensagem.trim().length > 0) {
        return mensagem;
      }
    }
    return 'O core não respondeu ao pedido da home.';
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
    const { country, locale } = derivarRegiao(idiomaDoNavegador());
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
        estadoHome.carregando = false;
      }
      return;
    }

    const audiencia = audienciaDaSessao();
    const { country, locale } = derivarRegiao(idiomaDoNavegador());

    if (cacheAudiencia !== audiencia) {
      cache = {};
      cacheAudiencia = audiencia;
    }

    const pronto = cache[feed];
    if (pronto) {
      if (feed === estadoHome.aba) {
        estadoHome.pagina = pronto;
        estadoHome.erro = null;
        estadoHome.carregando = false;
      }
      return;
    }

    estadoHome.carregando = true;
    estadoHome.erro = null;
    estadoHome.pagina = null;

    let pagina: CatalogHomePage;
    try {
      pagina = await catalogHome({ feed, limit: LIMITE_HOME, country, locale });
    } catch (erro) {
      if (feed !== estadoHome.aba || audiencia !== audienciaDaSessao()) {
        return;
      }
      estadoHome.pagina = null;
      estadoHome.erro = descreverFalha(erro);
      estadoHome.carregando = false;
      return;
    }

    if (feed !== estadoHome.aba || audiencia !== audienciaDaSessao()) {
      return;
    }
    cache[feed] = pagina;
    estadoHome.pagina = pagina;
    estadoHome.carregando = false;
  }
</script>

<script lang="ts">
  import HeroContinuar from '../components/comum/HeroContinuar.svelte';
  import Cartao from '../components/comum/Cartao.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import { recargaDeCapas } from '../lib/ipc/recargaDeCapas.svelte';
  import { getTocador } from '../lib/tocador/Tocador.svelte';
  import Trilho, { destinoFaixaNoAlbum } from '../components/comum/Trilho.svelte';
  import type { CatalogHomeSection } from '../lib/ipc/types';

  const logada = $derived(sessaoAuth.logada);
  const pagina = $derived(estadoHome.pagina);
  const secoes = $derived(pagina?.sections ?? []);
  const imagens = $derived(pagina?.images ?? null);
  const abaAtiva = $derived(estadoHome.aba);

  const trilhos = $derived(
    secoes.filter((secao) => secao.items.length > 0 && (logada || !secao.requiresSession)),
  );

  const convite = $derived(logada ? null : (secoes.find((secao) => secao.requiresSession) ?? null));

  const destaque = $derived(
    logada && pagina?.audience === 'user' ? (trilhos[0]?.items[0] ?? null) : null,
  );

  const tocador = getTocador();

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

  function abrirSecao(): void {
    location.hash = '#/search';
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
        item.tipo === 'artist' ? await catalogArtist(item.id) : await catalogAlbum(item.id);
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

  $effect(() => {
    recargaDeCapas.rearmar();
    void carregarHome(estadoHome.aba);
  });

  $effect(() => {
    const geracao = recargaDeCapas.geracao;
    if (geracao !== geracaoDeCapas) {
      geracaoDeCapas = geracao;
      void renovarPaginaDaAba();
    }
  });
</script>

{#snippet cartao(item: ItemTrilho)}
  <Cartao
    titulo={item.titulo}
    subtitulo={item.subtitulo}
    imagemId={item.imagemId}
    images={imagens}
    tipo={item.tipo}
    artistaId={item.artistaId}
    tier={item.tier}
    explicito={item.explicito}
    seloExtremo
    aoAbrir={() => abrirItem(item.id, item.tipo, item.albumId ?? null)}
    aoAbrirArtista={item.artistaId ? () => abrirItem(item.artistaId!, 'artist') : null}
    aoTocar={() => void tocarCartao(item)}
  />
{/snippet}

<section class="rota" aria-labelledby="home-title">
  <h1 id="home-title" class="tl-visualmente-oculto" data-focus-key="route-home" tabindex="-1">Música</h1>

  <div
    class="abas"
    role="tablist"
    aria-label="Feeds da home"
    tabindex="-1"
    onkeydown={navegarAbas}
  >
    {#each ABAS_HOME as aba (aba.id)}
      <button
        class="aba"
        type="button"
        role="tab"
        id={`home-aba-${aba.id}`}
        aria-selected={aba.id === abaAtiva}
        aria-controls="home-painel"
        tabindex={aba.id === abaAtiva ? 0 : -1}
        onclick={() => trocarAba(aba.id)}
      >{aba.rotulo}</button>
    {/each}
  </div>

  <div id="home-painel" class="painel" role="tabpanel" aria-labelledby={`home-aba-${abaAtiva}`}>
    {#if estadoHome.carregando}
      <div class="esqueleto">
        <p class="tl-visualmente-oculto" role="status">Carregando a home</p>

        {#each [0, 1] as bloco (bloco)}
          <div class="esqueleto-trilho" aria-hidden="true">
            <span class="esqueleto-titulo"></span>

            <div class="esqueleto-fileira">
              {#each [0, 1, 2, 3] as lugar (lugar)}
                <span class="esqueleto-cartao"></span>
              {/each}
            </div>
          </div>
        {/each}
      </div>
    {:else if feedSemFonte(abaAtiva)}
      <Vazio
        titulo="Ainda não há uploads"
        corpo="Uploads chegam aqui quando o catálogo publicar a aba."
      />
    {:else if estadoHome.erro}
      <div role="alert">
        <Vazio
          tom="erro"
          titulo="A home não carregou"
          corpo={estadoHome.erro}
          acaoRotulo="Tentar de novo"
          aoAcao={() => recarregarAba()}
        />
      </div>
    {:else if secoes.length === 0}
      <Vazio
        titulo="Nada para mostrar ainda"
        corpo="O core respondeu a home sem seções."
        acaoRotulo="Tentar de novo"
        aoAcao={() => recarregarAba()}
      />
    {:else}
      <div class="secoes">
        {#if destaque}
          <HeroContinuar
            titulo={destaque.title}
            subtitulo={destaque.subtitle}
            imagemId={destaque.imageId}
            images={imagens}
            aoContinuar={() => abrirItem(destaque.id, destaque.type, destaque.albumId ?? null)}
            aoVerDetalhe={() => abrirItem(destaque.id, destaque.type, destaque.albumId ?? null)}
          />
        {/if}

        {#each trilhos as secao (secao.id)}
          <Trilho
            titulo={secao.title}
            subtitulo={secao.subtitle}
            itens={itensDe(secao)}
            verTudo={secao.nextCursor ? abrirSecao : null}
            aoAbrirItem={abrirItem}
            aoTocarItem={(item) => void tocarCartao(item, secao.title)}
            cartao={cartao}
          />
        {/each}

        {#if convite}
          <article class="convite" aria-labelledby="home-convite">
            <p class="convite-chamada">{convite.title}</p>

            <div class="convite-corpo">
              <h2 id="home-convite" class="convite-titulo">Sua conta abre esta seção</h2>

              <p class="convite-texto">
                Esta seção só chega com sessão. Entre com a sua conta TIDAL para ver o que o core
                preparou para você.
              </p>

              <a class="convite-acao" href="#/auth">Entrar com TIDAL</a>
            </div>
          </article>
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

  .abas {
    display: inline flex;
    align-items: center;
    justify-self: start;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
    padding: var(--tl-space-xxs);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-surface-raised);
  }

  .aba {
    display: inline flex;
    align-items: center;
    justify-content: center;
    min-block-size: var(--tl-size-control-height-desktop);
    padding-inline: var(--tl-space-md);
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    line-height: var(--tl-type-body-small-line-height);
    white-space: nowrap;

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
      color: var(--tl-color-text-primary);
    }

    &[aria-selected='true'] {
      background-color: var(--tl-color-accent-tint);
      color: var(--tl-color-accent);
    }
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

  .esqueleto {
    display: block grid;
    gap: var(--tl-space-xxl);
    min-inline-size: 0;
  }

  .esqueleto-trilho {
    display: block grid;
    gap: var(--tl-space-md);
    min-inline-size: 0;
  }

  .esqueleto-titulo {
    inline-size: calc(var(--tl-space-xxxl) * 3);
    block-size: var(--tl-space-lg);
    border-radius: var(--tl-radius-sm);
    background-color: var(--tl-color-surface-raised);
  }

  .esqueleto-fileira {
    display: block flex;
    gap: var(--tl-space-lg);
    overflow: hidden;
  }

  .esqueleto-cartao {
    flex: 0 0 calc(var(--tl-space-xxxl) * 4);
    aspect-ratio: 1;
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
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

  @media (pointer: coarse) {
    .aba {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .aba {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }

    .convite-acao {
      transition: background-color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
