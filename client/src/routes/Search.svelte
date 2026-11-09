<script module lang="ts">
  import { catalogSearch } from '../lib/ipc/commands';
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

  export interface OpcaoEscopoBusca {
    id: SearchScope;
    rotulo: string;
  }

  export const ESCOPOS_BUSCA: readonly OpcaoEscopoBusca[] = [
    { id: 'catalog', rotulo: 'Tudo' },
    { id: 'library', rotulo: 'Minha biblioteca' },
  ];

  export interface EstadoBusca {
    carregando: boolean;
    erro: string | null;
    resultados: CatalogResults | null;
  }

  export const estadoBusca = $state<EstadoBusca>({ carregando: false, erro: null, resultados: null });
  export const estadoEscopoBusca = $state({ atual: 'catalog' as SearchScope });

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

  export function urlDaBusca(termo: string, filtro: FiltroBusca): string {
    const limpo = termo.trim();
    const parametros = new URLSearchParams();
    if (limpo !== '') parametros.set('q', limpo);
    if (filtro !== 'tudo') parametros.set('tipo', filtro);
    const consulta = parametros.toString();
    return consulta === '' ? '/search' : `/search?${consulta}`;
  }

  export function rotuloDoEscopo(escopo: SearchScope): string {
    return ESCOPOS_BUSCA.find((opcao) => opcao.id === escopo)?.rotulo ?? 'Tudo';
  }

  export function descreverErroBusca(erro: unknown): string {
    if (typeof erro === 'object' && erro !== null) {
      const mensagem = (erro as { message?: unknown }).message;
      if (typeof mensagem === 'string' && mensagem.trim().length > 0) {
        return mensagem;
      }
    }
    return 'O catálogo não respondeu à busca.';
  }

  export async function buscarCatalogo(termo: string, escopo: SearchScope): Promise<void> {
    const pedido = ++pedidoAtual;
    if (termo.trim() === '') {
      estadoBusca.carregando = false;
      estadoBusca.erro = null;
      estadoBusca.resultados = null;
      return;
    }
    estadoBusca.carregando = true;
    estadoBusca.erro = null;
    try {
      const resultados = await catalogSearch(termo, escopo);
      if (pedido !== pedidoAtual) return;
      estadoBusca.resultados = resultados;
      estadoBusca.carregando = false;
    } catch (erro) {
      if (pedido !== pedidoAtual) return;
      estadoBusca.resultados = null;
      estadoBusca.erro = descreverErroBusca(erro);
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
  import LinhaFaixa from '../components/comum/LinhaFaixa.svelte';
  import Filtros from '../components/comum/Filtros.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import { catalogAlbum, catalogArtist, catalogPlaylist } from '../lib/ipc/commands';
  import { origemDaBusca, origemDaColecao } from '../lib/tocador/origem';
  import type { CatalogDetailItem } from '../lib/ipc/types';

  const tocador = getTocador();

  let selecionada: string | null = $state(null);

  const termo = $derived(new URLSearchParams(router.querystring ?? '').get('q') ?? '');
  const filtro = $derived(filtroDoTipo(new URLSearchParams(router.querystring ?? '').get('tipo')));
  const escopo = $derived(estadoEscopoBusca.atual);
  const naBiblioteca = $derived(escopo === 'library');
  const resultados = $derived(estadoBusca.resultados);
  const imagens = $derived(resultados?.images ?? null);
  const artists = $derived(resultados?.artists ?? []);
  const albums = $derived(resultados?.albums ?? []);
  const playlists = $derived(resultados?.playlists ?? []);
  const tracks = $derived(resultados?.tracks ?? []);
  const erroTexto = $derived(estadoBusca.erro ?? '');
  const conviteTitulo = $derived(naBiblioteca ? 'Busque na sua biblioteca' : 'Busque no catálogo');
  const conviteCorpo = $derived(
    naBiblioteca
      ? 'Digite o nome de um artista, álbum, playlist ou faixa que esteja na sua biblioteca.'
      : 'Digite o nome de um artista, álbum, playlist ou faixa no campo de busca.',
  );
  const erroTitulo = $derived(
    naBiblioteca ? 'Não foi possível buscar na sua biblioteca' : 'Não foi possível buscar',
  );
  const vazioCorpo = $derived(
    naBiblioteca
      ? `Nada na sua biblioteca para “${termo.trim()}”.`
      : `Nada encontrado para “${termo.trim()}”.`,
  );

  const mostrarArtistas = $derived(filtro === 'tudo' || filtro === 'artists');
  const mostrarAlbuns = $derived(filtro === 'tudo' || filtro === 'albums');
  const mostrarPlaylists = $derived(filtro === 'tudo' || filtro === 'playlists');
  const mostrarFaixas = $derived(filtro === 'tudo' || filtro === 'tracks');

  const temResultados = $derived(
    artists.length > 0 || albums.length > 0 || playlists.length > 0 || tracks.length > 0,
  );

  const contagens = $derived<Record<FiltroBusca, number>>({
    tudo: artists.length + albums.length + playlists.length + tracks.length,
    artists: artists.length,
    albums: albums.length,
    playlists: playlists.length,
    tracks: tracks.length,
  });

  const opcaoFiltro = $derived(opcaoDoFiltro(filtro));

  const categoriaVazia = $derived(filtro !== 'tudo' && contagens[filtro] === 0);

  const categoriaVaziaCorpo = $derived(
    `Nada encontrado para “${termo.trim()}” em ${opcaoFiltro.rotulo.toLowerCase()}.`,
  );

  const chips = $derived(
    FILTROS_BUSCA.map((opcao) => ({
      id: opcao.id,
      rotulo: opcao.rotulo,
      ativo: opcao.id === filtro,
      contagem: contagens[opcao.id],
    })),
  );

  function trocarFiltro(id: string): void {
    const escolhido = filtroDoTipo(id);
    if (escolhido === filtro) return;
    void push(urlDaBusca(termo, escolhido));
  }

  function trocarEscopo(id: string): void {
    const escolhido: SearchScope = id === 'library' ? 'library' : 'catalog';
    if (escolhido === estadoEscopoBusca.atual) return;
    estadoEscopoBusca.atual = escolhido;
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

  function itensDe(itens: CatalogDetailItem[]): ItemTrilho[] {
    return itens.map((item) => ({
      id: item.id,
      titulo: item.title,
      subtitulo: item.subtitle,
      imagemId: item.imageId,
      tipo: item.type,
      tier: item.qualityTier,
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
      estadoBusca.resultados = null;
      return;
    }
    void buscarCatalogo(atual, atualEscopo);
  });
</script>

<section class="rota" aria-labelledby="search-title">
  <header class="cabecalho">
    <h1 id="search-title" data-focus-key="route-search" tabindex="-1">Busca</h1>
    {#if termo.trim() !== ''}
      <p class="chamada">Resultados para “{termo.trim()}”</p>
    {/if}
  </header>

  <div class="controles">
    <div
      class="escopos"
      role="radiogroup"
      aria-label="Escopo da busca"
      tabindex="-1"
      onkeydown={navegarEscopos}
    >
      {#each ESCOPOS_BUSCA as opcao (opcao.id)}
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
      <p class="carregando" role="status">Buscando por “{termo.trim()}”…</p>
    {:else if estadoBusca.erro}
      <div role="alert">
        <Vazio
          tom="erro"
          titulo={erroTitulo}
          corpo={erroTexto}
          acaoRotulo="Tentar de novo"
          aoAcao={() => void buscarCatalogo(termo, escopo)}
        />
      </div>
    {:else if !temResultados}
      <Vazio titulo="Nenhum resultado encontrado" corpo={vazioCorpo} />
    {:else if categoriaVazia}
      <Vazio titulo={opcaoFiltro.vazio} corpo={categoriaVaziaCorpo} />
    {:else}
      <div class="secoes">
        {#if mostrarArtistas && artists.length > 0}
          <GradePaginada
            titulo="Artistas"
            itens={itensDe(artists)}
            images={imagens}
            aoAbrirItem={abrirItem}
            aoTocarItem={(item) => void tocarItem(item)}
          />
        {/if}

        {#if mostrarAlbuns && albums.length > 0}
          <GradePaginada
            titulo="Álbuns"
            itens={itensDe(albums)}
            images={imagens}
            aoAbrirItem={abrirItem}
            aoTocarItem={(item) => void tocarItem(item)}
          />
        {/if}

        {#if mostrarPlaylists && playlists.length > 0}
          <GradePaginada
            titulo="Playlists"
            itens={itensDe(playlists)}
            images={imagens}
            aoAbrirItem={abrirItem}
            aoTocarItem={(item) => void tocarItem(item)}
          />
        {/if}

        {#if mostrarFaixas && tracks.length > 0}
          <section class="secao-faixas" aria-label="Faixas">
            <h2 class="subtitulo-secao">Faixas</h2>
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

  .cabecalho {
    display: block grid;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .chamada {
    max-inline-size: 60ch;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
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

  .carregando {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }
</style>
