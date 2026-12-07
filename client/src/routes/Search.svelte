<script module lang="ts">
  import { catalogSearch } from '../lib/ipc/commands';
  import { codigoDoErro, engineIndisponivel, mensagemDoErro } from '../lib/ipc/falha';
  import { buscasRecentes } from '../lib/busca/buscasRecentes.svelte';
  import type { CatalogResults, SearchScope } from '../lib/ipc/types';

  export type FiltroBusca = 'tudo' | 'artists' | 'albums' | 'playlists' | 'tracks';

  export interface OpcaoFiltroBusca {
    id: FiltroBusca;
    rotulo: string;
    vazio: string;
  }

  export const FILTROS_BUSCA: readonly OpcaoFiltroBusca[] = [
    { id: 'tudo', rotulo: 'Tudo', vazio: 'Nenhum resultado encontrado' },
    { id: 'artists', rotulo: 'Artistas', vazio: 'Nenhum artista encontrado' },
    { id: 'albums', rotulo: 'Álbuns', vazio: 'Nenhum álbum encontrado' },
    { id: 'playlists', rotulo: 'Playlists', vazio: 'Nenhuma playlist encontrada' },
    { id: 'tracks', rotulo: 'Faixas', vazio: 'Nenhuma faixa encontrada' },
  ];

  export interface EstadoBusca {
    carregando: boolean;
    erro: string | null;
    offline: boolean;
    exigeLogin: boolean;
    resultados: CatalogResults | null;
  }

  export const estadoBusca = $state<EstadoBusca>({
    carregando: false,
    erro: null,
    offline: false,
    exigeLogin: false,
    resultados: null,
  });
  let pedidoAtual = 0;

  export function filtroDoTipo(valor: string | null): FiltroBusca {
    return FILTROS_BUSCA.find((opcao) => opcao.id === valor)?.id ?? 'tudo';
  }

  export function opcaoDoFiltro(filtro: FiltroBusca): OpcaoFiltroBusca {
    return (
      FILTROS_BUSCA.find((opcao) => opcao.id === filtro) ?? {
        id: 'tudo',
        rotulo: 'Tudo',
        vazio: 'Nenhum resultado encontrado',
      }
    );
  }

  export function urlDaBusca(termo: string, filtro: FiltroBusca, escopo: SearchScope): string {
    const limpo = termo.trim();
    const parametros = new URLSearchParams();
    if (limpo !== '') parametros.set('q', limpo);
    if (filtro !== 'tudo') parametros.set('tipo', filtro);
    if (escopo !== 'catalog') parametros.set('escopo', escopo);
    const consulta = parametros.toString();
    return consulta === '' ? '/search' : `/search?${consulta}`;
  }

  export function descreverErroBusca(erro: unknown): string {
    return mensagemDoErro(erro, 'O catálogo não respondeu à busca.');
  }

  export async function buscarCatalogo(termo: string, escopo: SearchScope): Promise<void> {
    const pedido = ++pedidoAtual;
    if (termo.trim() === '') {
      estadoBusca.carregando = false;
      estadoBusca.erro = null;
      estadoBusca.offline = false;
      estadoBusca.exigeLogin = false;
      estadoBusca.resultados = null;
      return;
    }
    buscasRecentes.registrar(termo);
    estadoBusca.carregando = true;
    estadoBusca.erro = null;
    estadoBusca.offline = false;
    estadoBusca.exigeLogin = false;
    try {
      const resultados = await catalogSearch(termo, escopo);
      if (pedido !== pedidoAtual) return;
      estadoBusca.resultados = resultados;
      estadoBusca.carregando = false;
    } catch (erro) {
      if (pedido !== pedidoAtual) return;
      estadoBusca.resultados = null;
      if (codigoDoErro(erro) === 'unauthorized') {
        estadoBusca.exigeLogin = true;
      }
      estadoBusca.erro = descreverErroBusca(erro);
      estadoBusca.offline = engineIndisponivel(erro, estadoBusca.erro);
      estadoBusca.carregando = false;
    }
  }
</script>

<script lang="ts">
  import { push, router } from 'svelte-spa-router';
  import { getTocador } from '../lib/tocador/Tocador.svelte';
  import GradePaginada, {
    destinoFaixaNoAlbum,
    type ItemTrilho,
  } from '../components/comum/GradePaginada.svelte';
  import Cartao from '../components/comum/Cartao.svelte';
  import LinhaFaixa from '../components/comum/LinhaFaixa.svelte';
  import Filtros from '../components/comum/Filtros.svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import { catalogAlbum, catalogArtist, catalogPlaylist } from '../lib/ipc/commands';
  import { ESCOPOS_BUSCA, escopoValido } from '../lib/busca/escopoBusca.svelte';
  import { origemDaBusca, origemDaColecao } from '../lib/tocador/origem';
  import { sessaoAuth } from '../lib/ipc/sessaoAuth.svelte';
  import { dicionarioAtivo, t } from '../lib/i18n/index';
  import type { CatalogDetailItem } from '../lib/ipc/types';

  const tocador = getTocador();

  let selecionada: string | null = $state(null);

  $effect(() => {
    if (estadoBusca.exigeLogin) sessaoAuth.encerrar();
  });

  const termo = $derived(new URLSearchParams(router.querystring ?? '').get('q') ?? '');
  const filtro = $derived(filtroDoTipo(new URLSearchParams(router.querystring ?? '').get('tipo')));
  const escopo = $derived(escopoValido(new URLSearchParams(router.querystring ?? '').get('escopo')));
  const naBiblioteca = $derived(escopo === 'library');
  const resultados = $derived(estadoBusca.resultados);
  const imagens = $derived(resultados?.images ?? null);
  const artists = $derived(resultados?.artists ?? []);
  const albums = $derived(resultados?.albums ?? []);
  const playlists = $derived(resultados?.playlists ?? []);
  const tracks = $derived(resultados?.tracks ?? []);
  const topo = $derived(resultados?.top ?? null);
  const dicio = $derived(dicionarioAtivo());
  const escopos = $derived(
    ESCOPOS_BUSCA.map((opcao) => ({ ...opcao, rotulo: t(dicio, `busca.escopo.${opcao.id}`) })),
  );
  const conviteTitulo = $derived(
    t(dicio, naBiblioteca ? 'busca.convite.biblioteca.titulo' : 'busca.convite.catalogo.titulo'),
  );
  const conviteCorpo = $derived(
    t(dicio, naBiblioteca ? 'busca.convite.biblioteca.corpo' : 'busca.convite.catalogo.corpo'),
  );
  const erroTitulo = $derived(t(dicio, naBiblioteca ? 'busca.erro.biblioteca' : 'busca.erro.catalogo'));
  const vazioCorpo = $derived(
    t(dicio, naBiblioteca ? 'busca.vazio.biblioteca' : 'busca.vazio.catalogo', {
      termo: termo.trim(),
    }),
  );

  const mostrarArtistas = $derived(filtro === 'tudo' || filtro === 'artists');
  const mostrarAlbuns = $derived(filtro === 'tudo' || filtro === 'albums');
  const mostrarPlaylists = $derived(filtro === 'tudo' || filtro === 'playlists');
  const mostrarFaixas = $derived(filtro === 'tudo' || filtro === 'tracks');

  const temResultados = $derived(
    topo !== null || artists.length > 0 || albums.length > 0 || playlists.length > 0 || tracks.length > 0,
  );

  const contagens = $derived<Record<FiltroBusca, number>>({
    tudo: artists.length + albums.length + playlists.length + tracks.length,
    artists: artists.length,
    albums: albums.length,
    playlists: playlists.length,
    tracks: tracks.length,
  });

  const filtroRotulo = $derived(t(dicio, `busca.filtro.${filtro}`));
  const filtroVazio = $derived(t(dicio, `busca.filtro.${filtro}.vazio`));

  const categoriaVazia = $derived(filtro !== 'tudo' && contagens[filtro] === 0);

  const categoriaVaziaCorpo = $derived(
    t(dicio, 'busca.vazio.categoria', { termo: termo.trim(), filtro: filtroRotulo.toLowerCase() }),
  );

  const chips = $derived(
    FILTROS_BUSCA.map((opcao) => ({
      id: opcao.id,
      rotulo: t(dicio, `busca.filtro.${opcao.id}`),
      ativo: opcao.id === filtro,
      contagem: contagens[opcao.id],
    })),
  );

  function trocarFiltro(id: string): void {
    const escolhido = filtroDoTipo(id);
    if (escolhido === filtro) return;
    void push(urlDaBusca(termo, escolhido, escopo));
  }

  function trocarEscopo(id: string): void {
    const escolhido = escopoValido(id);
    if (escolhido === escopo) return;
    estadoBusca.resultados = null;
    void push(urlDaBusca(termo, filtro, escolhido));
  }

  function navegarEscopos(evento: KeyboardEvent): void {
    const teclas = ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End'];
    if (!teclas.includes(evento.key)) return;
    const alvo = evento.target;
    if (!(alvo instanceof HTMLElement) || alvo.getAttribute('role') !== 'radio') return;
    const grupo = evento.currentTarget;
    if (!(grupo instanceof HTMLElement)) return;
    const opcoes = [...grupo.querySelectorAll<HTMLElement>('[role="radio"]')];
    const atual = opcoes.indexOf(alvo);
    if (atual === -1 || opcoes.length === 0) return;
    evento.preventDefault();
    const avancar = evento.key === 'ArrowRight' || evento.key === 'ArrowDown';
    const indice =
      evento.key === 'Home'
        ? 0
        : evento.key === 'End'
          ? opcoes.length - 1
          : (atual + (avancar ? 1 : -1) + opcoes.length) % opcoes.length;
    const opcao = ESCOPOS_BUSCA[indice];
    const proxima = opcoes[indice];
    if (!opcao || !proxima) return;
    trocarEscopo(opcao.id);
    proxima.focus();
  }

  function itemDeTopo(item: CatalogDetailItem): ItemTrilho {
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

  function itensDe(itens: CatalogDetailItem[]): ItemTrilho[] {
    return itens.map((item) => ({
      id: item.id,
      titulo: item.title,
      subtitulo: item.subtitle,
      imagemId: item.imageId,
      tipo: item.type,
      artistaId: item.artistId ?? null,
      albumId: item.albumId ?? null,
      explicito: item.explicit,
    }));
  }

  function abrirItem(itemId: string, itemTipo?: string, albumId?: string | null): void {
    if (itemTipo === 'track' && albumId) {
      location.hash = destinoFaixaNoAlbum(albumId, itemId);
      return;
    }
    location.hash = `#/detail/${encodeURIComponent(itemId)}${itemTipo ? `?tipo=${itemTipo}` : ''}`;
  }

  async function tocarItem(item: ItemTrilho): Promise<void> {
    try {
      if (item.tipo === 'track') {
        await tocador.tocarLista([item.id], 0, origemDaBusca());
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

  async function tocarFaixaBusca(indice: number): Promise<void> {
    const faixa = tracks[indice];
    if (!faixa) return;
    if (faixa.trackId === tocador.faixaId) {
      await tocador.alternarReproducao();
      return;
    }
    await tocador.tocarLista(
      tracks.map((t) => t.trackId),
      indice,
      origemDaBusca(),
    );
  }

  $effect(() => {
    const atual = termo;
    const atualEscopo = escopo;
    if (atual.trim() === '') {
      estadoBusca.carregando = false;
      estadoBusca.erro = null;
      estadoBusca.exigeLogin = false;
      estadoBusca.resultados = null;
      return;
    }
    void buscarCatalogo(atual, atualEscopo);
  });
</script>

<section class="rota" aria-labelledby="search-title">
  <h1 id="search-title" class="tl-visualmente-oculto" data-focus-key="route-search" tabindex="-1">{t(dicio, 'busca.titulo')}</h1>

  <div class="controles">
    <div
      class="escopos"
      role="radiogroup"
      aria-label={t(dicio, 'busca.escopo.rotulo')}
      tabindex="-1"
      onkeydown={navegarEscopos}
    >
      {#each escopos as opcao (opcao.id)}
        <button
          class="escopo"
          type="button"
          role="radio"
          aria-checked={opcao.id === escopo}
          tabindex={opcao.id === escopo ? 0 : -1}
          onclick={() => trocarEscopo(opcao.id)}
        >{opcao.rotulo}</button>
      {/each}
    </div>

    <Filtros
      filtros={chips}
      aoAlternar={trocarFiltro}
      idPrefixo="busca-aba"
      painelId="busca-painel"
    />
  </div>

  <div
    id="busca-painel"
    class="painel"
    role="tabpanel"
    aria-labelledby={`busca-aba-${filtro}`}
  >
    {#if termo.trim() === ''}
      <Vazio titulo={conviteTitulo} corpo={conviteCorpo} />
    {:else if estadoBusca.carregando && !temResultados}
      <Esqueleto variante="lista" rotulo={t(dicio, 'busca.buscando', { termo: termo.trim() })} quantidade={6} />
    {:else if estadoBusca.exigeLogin && naBiblioteca}
      <article class="convite" aria-labelledby="busca-convite">
        <p class="convite-chamada">{t(dicio, 'so-com-sessao')}</p>
        <div class="convite-corpo">
          <h2 id="busca-convite" class="convite-titulo">{t(dicio, 'entre-sincronizar')}</h2>
          <p class="convite-texto">{t(dicio, 'biblioteca.convite.colecao')}</p>
          <a class="convite-acao" href="#/auth">{t(dicio, 'entrar-tidal')}</a>
        </div>
      </article>
    {:else if estadoBusca.erro}
      <Falha
        mensagem={estadoBusca.erro}
        offline={estadoBusca.offline}
        titulo={erroTitulo}
        aoTentarDeNovo={() => void buscarCatalogo(termo, escopo)}
      />
    {:else if !temResultados}
      <Vazio titulo={t(dicio, 'busca.filtro.tudo.vazio')} corpo={vazioCorpo} />
    {:else if categoriaVazia}
      <Vazio titulo={filtroVazio} corpo={categoriaVaziaCorpo} />
    {:else}
      <div class="secoes">
        {#if topo}
          <section class="top-hit" aria-label={t(dicio, 'busca.top.titulo')}>
            <h2 class="subtitulo-secao">{t(dicio, 'busca.top.titulo')}</h2>
            <div class="top-hit-cartao">
              <Cartao
                titulo={topo.title}
                subtitulo={topo.subtitle}
                imagemId={topo.imageId}
                images={imagens}
                tipo={topo.type}
                artistaId={topo.artistId}
                explicito={topo.explicit}
                aoAbrir={() => abrirItem(topo.id, topo.type, topo.albumId)}
                aoAbrirArtista={topo.artistId ? () => abrirItem(topo.artistId!, 'artist') : null}
                aoTocar={() => void tocarItem(itemDeTopo(topo))}
              />
            </div>
          </section>
        {/if}
        {#if mostrarArtistas && artists.length > 0}
          <GradePaginada
            titulo={t(dicio, 'busca.filtro.artists')}
            itens={itensDe(artists)}
            images={imagens}
            aoAbrirItem={abrirItem}
            aoTocarItem={(item) => void tocarItem(item)}
          />
        {/if}

        {#if mostrarAlbuns && albums.length > 0}
          <GradePaginada
            titulo={t(dicio, 'busca.filtro.albums')}
            itens={itensDe(albums)}
            images={imagens}
            aoAbrirItem={abrirItem}
            aoTocarItem={(item) => void tocarItem(item)}
          />
        {/if}

        {#if mostrarPlaylists && playlists.length > 0}
          <GradePaginada
            titulo={t(dicio, 'busca.filtro.playlists')}
            itens={itensDe(playlists)}
            images={imagens}
            aoAbrirItem={abrirItem}
            aoTocarItem={(item) => void tocarItem(item)}
          />
        {/if}

        {#if mostrarFaixas && tracks.length > 0}
          <section class="secao-faixas" aria-label={t(dicio, 'busca.filtro.tracks')}>
            <h2 class="subtitulo-secao">{t(dicio, 'busca.filtro.tracks')}</h2>
            <div class="lista-faixas">
              {#each tracks as faixa, indice (faixa.trackId)}
                <LinhaFaixa
                  id={faixa.trackId}
                  titulo={faixa.title}
                  artista={faixa.artistName}
                  imagemId={faixa.imageId}
                  images={imagens}
                  duracaoMs={faixa.durationMs}
                  explicito={faixa.explicit}
                  tocando={tocador.faixaId === faixa.trackId && tocador.tocando}
                  selecionada={selecionada === faixa.trackId}
                  aoSelecionar={(id) => (selecionada = id)}
                  aoTocar={() => void tocarFaixaBusca(indice)}
                />
              {/each}
            </div>
          </section>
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

  .controles {
    display: block flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .escopos {
    display: inline flex;
    align-items: center;
    gap: var(--tl-space-xxs);
    padding: var(--tl-space-xxs);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    min-inline-size: 0;
  }

  .escopo {
    display: inline flex;
    align-items: center;
    min-block-size: var(--tl-size-control-height-desktop);
    padding-inline: var(--tl-space-lg);
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    white-space: nowrap;

    &:hover {
      background: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }

    &[aria-checked='true'] {
      background: var(--tl-color-accent-tint);
      color: var(--tl-color-accent);
    }
  }

  @media (pointer: coarse) {
    .escopo {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }

  .painel {
    display: block grid;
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

  .secoes {
    display: block grid;
    gap: var(--tl-space-xxl);
    min-inline-size: 0;
  }

  .secao-faixas {
    display: block grid;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .top-hit {
    display: block grid;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .top-hit-cartao {
    max-inline-size: var(--tl-size-cover-row);
    min-inline-size: 0;
  }

  .subtitulo-secao {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-size-subheading);
    font-weight: var(--tl-type-weight-bold);
    text-wrap: balance;
  }

  .lista-faixas {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }
</style>
