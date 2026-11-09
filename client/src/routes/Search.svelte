<script module lang="ts">
  import { catalogSearch } from '../lib/ipc/commands';
  import type { CatalogResults } from '../lib/ipc/types';

  export type FiltroBusca = 'tudo' | 'artists' | 'albums' | 'playlists' | 'tracks';

  export interface OpcaoFiltroBusca {
    id: FiltroBusca;
    rotulo: string;
  }

  export const FILTROS_BUSCA: readonly OpcaoFiltroBusca[] = [
    { id: 'tudo', rotulo: 'Tudo' },
    { id: 'artists', rotulo: 'Artistas' },
    { id: 'albums', rotulo: 'Álbuns' },
    { id: 'playlists', rotulo: 'Playlists' },
    { id: 'tracks', rotulo: 'Faixas' },
  ];

  export interface EstadoBusca {
    carregando: boolean;
    erro: string | null;
    resultados: CatalogResults | null;
  }

  export const estadoBusca = $state<EstadoBusca>({ carregando: false, erro: null, resultados: null });
  export const estadoFiltroBusca = $state({ atual: 'tudo' as FiltroBusca });

  let pedidoAtual = 0;

  export function tiposDoFiltro(filtro: FiltroBusca): string[] | undefined {
    if (filtro === 'artists') return ['artists'];
    if (filtro === 'albums') return ['albums'];
    if (filtro === 'playlists') return ['playlists'];
    if (filtro === 'tracks') return ['tracks'];
    return undefined;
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

  export async function buscarCatalogo(termo: string, filtro: FiltroBusca): Promise<void> {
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
      const tiposFiltro = tiposDoFiltro(filtro);
      const resultados = await catalogSearch(termo, tiposFiltro);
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
  import { router } from 'svelte-spa-router';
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
  const filtro = $derived(estadoFiltroBusca.atual);
  const resultados = $derived(estadoBusca.resultados);
  const imagens = $derived(resultados?.images ?? null);
  const artists = $derived(resultados?.artists ?? []);
  const albums = $derived(resultados?.albums ?? []);
  const playlists = $derived(resultados?.playlists ?? []);
  const tracks = $derived(resultados?.tracks ?? []);
  const erroTexto = $derived(estadoBusca.erro ?? '');

  const mostrarArtistas = $derived(filtro === 'tudo' || filtro === 'artists');
  const mostrarAlbuns = $derived(filtro === 'tudo' || filtro === 'albums');
  const mostrarPlaylists = $derived(filtro === 'tudo' || filtro === 'playlists');
  const mostrarFaixas = $derived(filtro === 'tudo' || filtro === 'tracks');

  const temResultados = $derived(
    artists.length > 0 || albums.length > 0 || playlists.length > 0 || tracks.length > 0,
  );

  const chips = $derived(
    FILTROS_BUSCA.map((opcao) => ({
      id: opcao.id,
      rotulo: opcao.rotulo,
      ativo: opcao.id === filtro,
    })),
  );

  function trocarFiltro(id: string): void {
    estadoFiltroBusca.atual = id as FiltroBusca;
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
    const atualFiltro = filtro;
    if (atual.trim() === '') {
      estadoBusca.carregando = false;
      estadoBusca.erro = null;
      estadoBusca.resultados = null;
      return;
    }
    void buscarCatalogo(atual, atualFiltro);
  });
</script>

<section class="rota" aria-labelledby="search-title">
  <header class="cabecalho">
    <h1 id="search-title" data-focus-key="route-search" tabindex="-1">Busca</h1>
    {#if termo.trim() !== ''}
      <p class="chamada">Resultados para “{termo.trim()}”</p>
    {/if}
  </header>

  <Filtros filtros={chips} aoAlternar={trocarFiltro} />

  {#if termo.trim() === ''}
    <Vazio
      titulo="Busque no catálogo"
      corpo="Digite o nome de um artista, álbum, playlist ou faixa no campo de busca."
    />
  {:else if estadoBusca.carregando && !temResultados}
    <p class="carregando" role="status">Buscando por “{termo.trim()}”…</p>
  {:else if estadoBusca.erro}
    <div role="alert">
      <Vazio
        tom="erro"
        titulo="Não foi possível buscar"
        corpo={erroTexto}
        acaoRotulo="Tentar de novo"
        aoAcao={() => void buscarCatalogo(termo, filtro)}
      />
    </div>
  {:else if !temResultados}
    <Vazio titulo="Nenhum resultado encontrado" corpo={`Nada encontrado para "${termo.trim()}".`} />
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
