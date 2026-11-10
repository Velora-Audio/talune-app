<script module lang="ts">
  import { catalogAlbum, catalogArtist, catalogExplore, catalogPlaylist, queuePlay, queueTrack } from '../lib/ipc/commands';
  import { engineIndisponivel, mensagemDoErro } from '../lib/ipc/falha';
  import { derivarRegiao, idiomaDoNavegador } from '../lib/ipc/regiao';
  import type { CatalogHomeItem, CatalogHomePage, CatalogHomeSection } from '../lib/ipc/types';
  import type { ItemTrilho } from '../components/comum/Trilho.svelte';
  import { origemDaColecao, origemDaSecao } from '../lib/tocador/origem';

  export interface EstadoExplorar {
    carregando: boolean;
    pagina: CatalogHomePage | null;
    erro: string | null;
    offline: boolean;
  }

  export const LIMITE_EXPLORAR = 20;

  export const estadoExplorar = $state<EstadoExplorar>({
    carregando: true,
    pagina: null,
    erro: null,
    offline: false,
  });

  let pedidoAtual = 0;

  export function itemDoTrilho(item: CatalogHomeItem): ItemTrilho {
    return {
      id: item.id,
      titulo: item.title,
      subtitulo: item.subtitle,
      imagemId: item.imageId,
      tipo: item.type,
      tier: item.qualityTier,
      artistaId: item.artistId ?? null,
      albumId: item.albumId ?? null,
      explicito: item.explicit,
    };
  }

  export function secoesDeDescoberta(
    pagina: CatalogHomePage | null,
    logada: boolean,
  ): CatalogHomeSection[] {
    return (pagina?.sections ?? []).filter(
      (secao) => secao.items.length > 0 && (logada || !secao.requiresSession),
    );
  }

  export function temVideo(secao: CatalogHomeSection): boolean {
    return secao.items.some((item) => item.type === 'video');
  }

  export function idDaSecao(id: string): string {
    return `explorar-${id}`;
  }

  export async function carregarExplorar(): Promise<void> {
    const pedido = ++pedidoAtual;
    estadoExplorar.carregando = true;
    estadoExplorar.erro = null;
    estadoExplorar.offline = false;
    estadoExplorar.pagina = null;
    const { country, locale } = derivarRegiao(idiomaDoNavegador());

    try {
      const pagina = await catalogExplore({ limit: LIMITE_EXPLORAR, country, locale });
      if (pedido !== pedidoAtual) return;
      estadoExplorar.pagina = pagina;
      estadoExplorar.carregando = false;
    } catch (erro) {
      if (pedido !== pedidoAtual) return;
      estadoExplorar.erro = mensagemDoErro(erro, 'O core não respondeu ao pedido do Explorar.');
      estadoExplorar.offline = engineIndisponivel(erro, estadoExplorar.erro);
      estadoExplorar.carregando = false;
    }
  }

  export function recarregarExplorar(): void {
    void carregarExplorar();
  }
</script>

<script lang="ts">
  import Icone from '../components/Icone.svelte';
  import Trilho, { destinoFaixaNoAlbum } from '../components/comum/Trilho.svelte';
  import Cartao from '../components/comum/Cartao.svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import { sessaoAuth } from '../lib/ipc/sessaoAuth.svelte';
  import { recargaDeCapas } from '../lib/ipc/recargaDeCapas.svelte';
  import { getTocador } from '../lib/tocador/Tocador.svelte';

  const tocador = getTocador();
  const logada = $derived(sessaoAuth.logada);
  const pagina = $derived(estadoExplorar.pagina);
  const imagens = $derived(pagina?.images ?? null);
  const secoes = $derived(secoesDeDescoberta(pagina, logada));
  const convite = $derived(
    logada ? null : (pagina?.sections.find((secao) => secao.requiresSession) ?? null),
  );

  function itensDe(secao: CatalogHomeSection): ItemTrilho[] {
    return secao.items.map(itemDoTrilho);
  }

  function abrirItem(id: string, tipo?: string, albumId?: string | null): void {
    if (tipo === 'track' && albumId) {
      location.hash = destinoFaixaNoAlbum(albumId, id);
      return;
    }
    const query = tipo ? `?tipo=${tipo}` : '';
    location.hash = `#/detail/${id}${query}`;
  }

  async function tocarItem(item: ItemTrilho): Promise<void> {
    if (item.tipo === 'video') return;
    try {
      if (item.tipo === 'track') {
        await queueTrack(item.id);
        await queuePlay(item.id, origemDaSecao('Explorar'));
        await tocador.atualizar();
        return;
      }
      const tipoColecao =
        item.tipo === 'artist' ? 'artist' : item.tipo === 'playlist' ? 'playlist' : 'album';
      const detalhe =
        tipoColecao === 'artist'
          ? await catalogArtist(item.id)
          : tipoColecao === 'playlist'
            ? await catalogPlaylist(item.id)
            : await catalogAlbum(item.id);
      const secaoFaixas = detalhe.sections.find(
        (secao) => secao.kind === 'tracks' || secao.kind === 'top_tracks',
      );
      const ids = (secaoFaixas?.items ?? [])
        .filter((faixa) => faixa.type === 'track')
        .map((faixa) => faixa.id)
        .filter((id) => id.length > 0);
      const origem = origemDaColecao(tipoColecao, item.id, item.titulo);
      if (!(await tocador.tocarLista(ids, 0, origem))) {
        abrirItem(item.id, item.tipo, item.albumId ?? null);
      }
    } catch {
      abrirItem(item.id, item.tipo, item.albumId ?? null);
    }
  }

  function irParaSecao(id: string): void {
    const alvo = document.getElementById(idDaSecao(id));
    if (!alvo) return;
    const reduzido =
      typeof window.matchMedia === 'function' &&
      window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    alvo.scrollIntoView({ behavior: reduzido ? 'auto' : 'smooth', block: 'start' });
  }

  let geracaoDeCapas = recargaDeCapas.geracao;

  $effect(() => {
    recargaDeCapas.rearmar();
    void carregarExplorar();
  });

  $effect(() => {
    const geracao = recargaDeCapas.geracao;
    if (geracao !== geracaoDeCapas) {
      geracaoDeCapas = geracao;
      void carregarExplorar();
    }
  });
</script>

{#snippet cartao(item: ItemTrilho)}
  {#if item.tipo === 'video'}
    <figure class="video" data-tipo="video">
      <div class="video-quadro" aria-hidden="true">
        <Icone nome="video" tamanho="grande" />
        <span class="video-selo">Vídeo</span>
      </div>

      <figcaption class="video-texto">
        <p class="video-titulo">{item.titulo}</p>

        {#if item.subtitulo}
          <p class="video-subtitulo">{item.subtitulo}</p>
        {/if}
      </figcaption>
    </figure>
  {:else}
    <Cartao
      titulo={item.titulo}
      subtitulo={item.subtitulo}
      imagemId={item.imagemId}
      images={imagens}
      tipo={item.tipo}
      artistaId={item.artistaId}
      tier={item.tier}
      explicito={item.explicito}
      aoAbrir={() => abrirItem(item.id, item.tipo, item.albumId ?? null)}
      aoAbrirArtista={item.artistaId ? () => abrirItem(item.artistaId!, 'artist') : null}
      aoTocar={() => void tocarItem(item)}
    />
  {/if}
{/snippet}

<section class="rota" aria-labelledby="explore-title">
  <h1 id="explore-title" class="tl-visualmente-oculto" data-focus-key="route-explore" tabindex="-1">Explorar</h1>

  {#if estadoExplorar.carregando}
    <Esqueleto variante="trilhos" rotulo="Carregando o Explorar" />
  {:else if estadoExplorar.erro}
    <Falha
      mensagem={estadoExplorar.erro}
      offline={estadoExplorar.offline}
      aoTentarDeNovo={recarregarExplorar}
    />
  {:else if secoes.length === 0 && !convite}
    <Vazio
      titulo="O catálogo não trouxe nada para explorar"
      corpo="O core respondeu ao Explorar sem seções."
      acaoRotulo="Tentar de novo"
      aoAcao={recarregarExplorar}
    />
  {:else}
    {#if secoes.length > 0}
      <nav class="indice" aria-label="Seções do Explorar">
        <p class="indice-rotulo">Nesta página</p>

        <ul class="indice-lista">
          {#each secoes as secao (secao.id)}
            <li>
              <button class="pilula" type="button" onclick={() => irParaSecao(secao.id)}>
                {secao.title}
              </button>
            </li>
          {/each}
        </ul>
      </nav>
    {/if}

    <div class="secoes">
      {#each secoes as secao (secao.id)}
        <div id={idDaSecao(secao.id)} class="secao">
          <Trilho
            titulo={secao.title}
            tituloVisivel={false}
            itens={itensDe(secao)}
            aoAbrirItem={abrirItem}
            cartao={cartao}
          />

          {#if temVideo(secao)}
            <p class="nota-video">
              Vídeos aparecem só para descoberta: o molde 16:9 e a reprodução chegam quando o
              contrato do cliente os tiver.
            </p>
          {/if}
        </div>
      {/each}

      {#if convite}
        <article class="convite" aria-labelledby="explore-convite">
          <p class="convite-chamada">{convite.title}</p>

          <div class="convite-corpo">
            <h2 id="explore-convite" class="convite-titulo">Sua conta abre esta descoberta</h2>

            <p class="convite-texto">
              Esta seção do Explorar só chega com sessão. Entre com a sua conta TIDAL para ver o
              que o core preparou para você.
            </p>

            <a class="convite-acao" href="#/auth">Entrar com TIDAL</a>
          </div>
        </article>
      {/if}

      <p class="nota-busca">
        Procurando algo específico? <a href="#/search">Buscar no catálogo</a>.
      </p>
    </div>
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

  .indice {
    display: block grid;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .indice-rotulo {
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-label-size);
    font-weight: var(--tl-type-label-weight);
    letter-spacing: var(--tl-type-label-tracking);
    line-height: var(--tl-type-label-line-height);
    text-transform: var(--tl-type-label-transform);
  }

  .indice-lista {
    display: block flex;
    flex-wrap: wrap;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .pilula {
    display: inline flex;
    align-items: center;
    min-block-size: var(--tl-size-control-height-desktop);
    padding-inline: var(--tl-space-md);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-surface);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    white-space: nowrap;
    cursor: pointer;

    &:hover {
      background-color: var(--tl-color-surface-overlay);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
      color: var(--tl-color-text-primary);
    }
  }

  .secoes {
    display: block grid;
    gap: var(--tl-space-xxl);
    min-inline-size: 0;
  }

  .secao {
    display: block grid;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
    scroll-margin-block-start: var(--tl-space-xl);
  }

  .nota-video {
    max-inline-size: 60ch;
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-wrap: pretty;
  }

  .video {
    display: block grid;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
    margin: 0;
  }

  .video-quadro {
    position: relative;
    display: block grid;
    place-items: center;
    aspect-ratio: 16 / 9;
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-muted);
    overflow: hidden;
  }

  .video-selo {
    position: absolute;
    inset-block-end: var(--tl-space-xs);
    inset-inline-start: var(--tl-space-xs);
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-xs);
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-background);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-size-micro);
    font-weight: var(--tl-type-weight-semibold);
  }

  .video-texto {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .video-titulo {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }

  .video-subtitulo {
    overflow: hidden;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-overflow: ellipsis;
    white-space: nowrap;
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

  .nota-busca {
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }

  .nota-busca a {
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
    .pilula,
    .convite-acao {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .pilula,
    .convite-acao {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
