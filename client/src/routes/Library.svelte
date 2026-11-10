<script module lang="ts">
  import type { ItemTrilho } from '../components/comum/Trilho.svelte';
  import { libraryQuery, librarySync } from '../lib/ipc/commands';
  import { engineIndisponivel, mensagemDoErro } from '../lib/ipc/falha';
  import type { LibraryItem, LibraryKind, LibrarySort, LibrarySync } from '../lib/ipc/types';

  export type ModoColecao = 'grade' | 'lista' | 'wip';

  export interface DefinicaoColecao {
    id: string;
    rotulo: string;
    descricao: string | null;
    kind: LibraryKind | null;
    modo: ModoColecao;
  }

  export interface OrdenacaoBiblioteca {
    id: LibrarySort;
    rotulo: string;
  }

  export const ORDENACOES: readonly OrdenacaoBiblioteca[] = [
    { id: 'added', rotulo: 'Adicionados' },
    { id: 'alphabetical', rotulo: 'A–Z' },
    { id: 'release', rotulo: 'Lançamento' },
    { id: 'artist', rotulo: 'Artista' },
  ];

  const COLECOES: Record<string, DefinicaoColecao> = {
    albuns: {
      id: 'albuns',
      rotulo: 'Álbuns',
      descricao: 'Álbuns salvos na sua biblioteca.',
      kind: 'albums',
      modo: 'grade',
    },
    artistas: {
      id: 'artistas',
      rotulo: 'Artistas',
      descricao: 'Perfis que você segue.',
      kind: 'artists',
      modo: 'grade',
    },
    faixas: {
      id: 'faixas',
      rotulo: 'Faixas',
      descricao: 'Faixas salvas na sua biblioteca.',
      kind: 'tracks',
      modo: 'lista',
    },
    playlists: {
      id: 'playlists',
      rotulo: 'Playlists',
      descricao: 'Playlists salvas na sua biblioteca.',
      kind: 'playlists',
      modo: 'grade',
    },
    videos: {
      id: 'videos',
      rotulo: 'Vídeos',
      descricao: 'Vídeos ainda não têm método no contrato da biblioteca.',
      kind: null,
      modo: 'wip',
    },
    compras: {
      id: 'compras',
      rotulo: 'Compras',
      descricao: 'Compras ainda não têm método no contrato da biblioteca.',
      kind: null,
      modo: 'wip',
    },
    salvar: {
      id: 'salvar',
      rotulo: 'Salvar para depois',
      descricao: 'Salvar para depois ainda não tem método no contrato da biblioteca.',
      kind: null,
      modo: 'wip',
    },
    baixados: {
      id: 'baixados',
      rotulo: 'Baixados',
      descricao: 'Baixados ainda não têm método no contrato da biblioteca.',
      kind: null,
      modo: 'wip',
    },
  };

  export function definirColecao(slug: string | undefined): DefinicaoColecao {
    return COLECOES[slug ?? 'albuns'] ?? COLECOES.albuns!;
  }

  export function descreverErroBiblioteca(erro: unknown): string {
    return mensagemDoErro(erro, 'A biblioteca não respondeu à consulta.');
  }

  export function rotuloTotal(total: number): string {
    return total === 1 ? '1 item' : `${total} itens`;
  }

  export function descreverEstatisticas(stats: LibrarySync): string {
    return `Sincronizado: ${stats.tracks} faixas · ${stats.albums} álbuns · ${stats.artists} artistas · ${stats.playlists} playlists`;
  }

  export type KindCarrossel = 'artists' | 'albums' | 'tracks' | 'playlists';

  export type IdGrupoHub = 'recentes' | 'artistas' | 'albuns' | 'faixas' | 'playlists';

  export interface GrupoHub {
    id: IdGrupoHub;
    titulo: string;
    rotaTudo: string;
    kind: KindCarrossel | null;
  }

  export const GRUPOS_HUB: readonly GrupoHub[] = [
    { id: 'recentes', titulo: 'Adições recentes', rotaTudo: '#/library/recentes', kind: null },
    { id: 'artistas', titulo: 'Artistas', rotaTudo: '#/library/artistas/tudo', kind: 'artists' },
    { id: 'albuns', titulo: 'Álbuns', rotaTudo: '#/library/albuns/tudo', kind: 'albums' },
    { id: 'faixas', titulo: 'Músicas', rotaTudo: '#/library/faixas/tudo', kind: 'tracks' },
    { id: 'playlists', titulo: 'Playlists', rotaTudo: '#/library/playlists/tudo', kind: 'playlists' },
  ];

  export const LIMITE_CARROSSEL = 10;

  export interface EstadoCarrossel {
    itens: ItemTrilho[];
    carregando: boolean;
    erro: string | null;
    offline: boolean;
  }

  function carrosselVazio(): EstadoCarrossel {
    return { itens: [], carregando: false, erro: null, offline: false };
  }

  export const estadoHub = $state<Record<KindCarrossel, EstadoCarrossel>>({
    artists: carrosselVazio(),
    albums: carrosselVazio(),
    tracks: carrosselVazio(),
    playlists: carrosselVazio(),
  });

  export function rotaTudoDe(id: IdGrupoHub): string {
    return GRUPOS_HUB.find((grupo) => grupo.id === id)?.rotaTudo ?? '#/library';
  }

  export function itemDaBiblioteca(item: LibraryItem): ItemTrilho {
    return {
      id: item.id,
      titulo: item.title,
      subtitulo: item.subtitle,
      imagemId: item.imageId,
      tipo: item.type,
      tier: item.qualityTier,
      artistaId: item.artistId,
      albumId: item.albumId,
      explicito: item.explicit,
    };
  }

  export async function carregarGrupoHub(kind: KindCarrossel): Promise<void> {
    const estado = estadoHub[kind];
    if (estado.carregando) return;
    estado.carregando = true;
    estado.erro = null;
    estado.offline = false;
    try {
      const pagina = await libraryQuery({ kind, limit: LIMITE_CARROSSEL, offset: 0, sort: 'added' });
      estado.itens = pagina.items.map(itemDaBiblioteca);
    } catch (falha) {
      estado.erro = descreverErroBiblioteca(falha);
      estado.offline = engineIndisponivel(falha, estado.erro);
    } finally {
      estado.carregando = false;
    }
  }

  export async function carregarHub(): Promise<void> {
    const kinds = GRUPOS_HUB.flatMap((grupo) => (grupo.kind === null ? [] : [grupo.kind]));
    await Promise.all(kinds.map((kind) => carregarGrupoHub(kind)));
  }
</script>

<script lang="ts">
  import Botao from '../components/comum/Botao.svelte';
  import Cartao from '../components/comum/Cartao.svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import LinhaFaixa from '../components/comum/LinhaFaixa.svelte';
  import Trilho from '../components/comum/Trilho.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import { recentesAlbum } from '../lib/recentesAlbum.svelte';
  import { getTocador } from '../lib/tocador/Tocador.svelte';
  import { itemDoRecente, rotaDoAlbumRecente } from './LibraryRecentes.svelte';

  let { params }: { params?: { colecao?: string } } = $props();

  const tocador = getTocador();
  const LIMITE = 50;

  const slug = $derived(params?.colecao?.trim() ?? '');
  const definicao = $derived(slug === '' ? null : definirColecao(slug));
  const ehHub = $derived(definicao === null);

  let ordenacao = $state('added' as (typeof ORDENACOES)[number]['id']);
  let itens = $state<LibraryItem[]>([]);
  let total = $state(0);
  let carregando = $state(false);
  let carregandoMais = $state(false);
  let erro = $state<string | null>(null);
  let offline = $state(false);
  let sincronizando = $state(false);
  let erroSincronizacao = $state<string | null>(null);
  let sincronizado = $state<LibrarySync | null>(null);
  let selecionada = $state<string | null>(null);
  let pedidoAtual = 0;

  const temMais = $derived(itens.length < total);
  const estatisticas = $derived(sincronizado ? descreverEstatisticas(sincronizado) : '');
  const itensRecentes = $derived(
    recentesAlbum.entradas.slice(0, LIMITE_CARROSSEL).map((entrada) => itemDoRecente(entrada.album)),
  );

  $effect(() => {
    if (!ehHub) return;
    if (recentesAlbum.entradas.length === 0 && !recentesAlbum.carregando) {
      void recentesAlbum.carregarPrimeira();
    }
    void carregarHub();
  });

  $effect(() => {
    const colecao = definicao;
    const ordem = ordenacao;
    if (colecao === null || colecao.kind === null) {
      pedidoAtual += 1;
      itens = [];
      total = 0;
      carregando = false;
      carregandoMais = false;
      erro = null;
      offline = false;
      return;
    }
    void carregarPrimeira(colecao.kind, ordem);
  });

  function abrirRecente(id: string): void {
    const entrada = recentesAlbum.entradas.find((candidata) => candidata.album.id === id);
    location.hash = `#${entrada ? rotaDoAlbumRecente(entrada) : `/detail/${encodeURIComponent(id)}?tipo=album`}`;
  }

  function abrirHub(id: string): void {
    const achado = GRUPOS_HUB.flatMap((grupo) =>
      grupo.kind === null ? [] : estadoHub[grupo.kind].itens,
    ).find((candidato) => candidato.id === id);
    if (!achado) return;
    if (achado.tipo === 'track' && achado.albumId) {
      location.hash = `#/detail/${encodeURIComponent(achado.albumId)}?tipo=album&faixa=${encodeURIComponent(id)}`;
      return;
    }
    location.hash = `#/detail/${encodeURIComponent(id)}?tipo=${achado.tipo}`;
  }

  async function tocarHub(item: ItemTrilho): Promise<void> {
    const faixas = estadoHub.tracks.itens;
    const indice = faixas.findIndex((faixa) => faixa.id === item.id);
    if (indice < 0) return;
    if (item.id === tocador.faixaId) {
      await tocador.alternarReproducao();
      return;
    }
    await tocador.tocarLista(
      faixas.map((faixa) => faixa.id),
      indice,
      { kind: 'library', title: 'Músicas' },
    );
  }

  async function carregarPrimeira(
    kind: NonNullable<DefinicaoColecao['kind']>,
    sort: (typeof ORDENACOES)[number]['id'],
  ): Promise<void> {
    const pedido = ++pedidoAtual;
    carregando = true;
    carregandoMais = false;
    erro = null;
    offline = false;
    itens = [];
    total = 0;
    selecionada = null;
    try {
      const pagina = await libraryQuery({ kind, limit: LIMITE, offset: 0, sort });
      if (pedido !== pedidoAtual) return;
      itens = pagina.items;
      total = pagina.total;
    } catch (falha) {
      if (pedido !== pedidoAtual) return;
      erro = descreverErroBiblioteca(falha);
      offline = engineIndisponivel(falha, erro);
    } finally {
      if (pedido === pedidoAtual) carregando = false;
    }
  }

  async function carregarMais(): Promise<void> {
    const kind = definicao?.kind ?? null;
    if (kind === null || carregandoMais || !temMais) return;
    const pedido = pedidoAtual;
    carregandoMais = true;
    erro = null;
    offline = false;
    try {
      const pagina = await libraryQuery({
        kind,
        limit: LIMITE,
        offset: itens.length,
        sort: ordenacao,
      });
      if (pedido !== pedidoAtual) return;
      const vistos = new Set(itens.map((item) => item.id));
      itens = [...itens, ...pagina.items.filter((item) => !vistos.has(item.id))];
      total = pagina.total;
    } catch (falha) {
      if (pedido === pedidoAtual) {
        erro = descreverErroBiblioteca(falha);
        offline = engineIndisponivel(falha, erro);
      }
    } finally {
      if (pedido === pedidoAtual) carregandoMais = false;
    }
  }

  async function sincronizar(): Promise<void> {
    if (sincronizando) return;
    sincronizando = true;
    erroSincronizacao = null;
    try {
      sincronizado = await librarySync('full');
      if (definicao?.kind) {
        await carregarPrimeira(definicao.kind, ordenacao);
      }
    } catch (falha) {
      erroSincronizacao = descreverErroBiblioteca(falha);
    } finally {
      sincronizando = false;
    }
  }

  function trocarOrdenacao(evento: Event): void {
    const elemento = evento.currentTarget;
    if (!(elemento instanceof HTMLSelectElement)) return;
    ordenacao = elemento.value as (typeof ORDENACOES)[number]['id'];
  }

  function abrirItem(item: LibraryItem): void {
    if (item.type === 'track' && item.albumId) {
      location.hash = `#/detail/${encodeURIComponent(item.albumId)}?tipo=album&faixa=${encodeURIComponent(item.id)}`;
      return;
    }
    location.hash = `#/detail/${encodeURIComponent(item.id)}?tipo=${item.type}`;
  }

  async function tocarFaixa(indice: number): Promise<void> {
    const faixa = itens[indice];
    if (!faixa) return;
    if (faixa.id === tocador.faixaId) {
      await tocador.alternarReproducao();
      return;
    }
    await tocador.tocarLista(
      itens.map((item) => item.id),
      indice,
      { kind: 'library', title: 'Músicas' },
    );
  }
</script>

{#snippet carrossel(
  titulo: string,
  rotaTudo: string,
  itens: ItemTrilho[],
  carregando: boolean,
  erro: string | null,
  offline: boolean,
  aoRecarregar: () => void,
  aoAbrirItem: (id: string) => void,
  aoTocarItem: ((item: ItemTrilho) => void) | null,
)}
  {#if carregando && itens.length === 0}
    <Esqueleto variante="grade" rotulo={`Carregando ${titulo}…`} quantidade={4} />
  {:else if erro}
    <Falha mensagem={erro} offline={offline} aoTentarDeNovo={aoRecarregar} />
  {:else if itens.length === 0}
    <Vazio titulo={`Nada em ${titulo}`} corpo="A biblioteca não devolveu itens para este grupo." />
  {:else}
    <Trilho
      titulo={titulo}
      tituloVisivel={false}
      itens={itens}
      verTudo={rotaTudo}
      aoAbrirItem={aoAbrirItem}
      aoTocarItem={aoTocarItem}
    />
  {/if}
{/snippet}

{#if definicao === null}
  <section class="rota" aria-labelledby="library-title">
    <h1 id="library-title" class="tl-visualmente-oculto" data-focus-key="route-library" tabindex="-1">Coleção</h1>

    <div class="carrosseis">
      {@render carrossel(
        'Adições recentes',
        rotaTudoDe('recentes'),
        itensRecentes,
        recentesAlbum.carregando,
        recentesAlbum.erro,
        recentesAlbum.offline,
        () => void recentesAlbum.carregarPrimeira(),
        abrirRecente,
        null,
      )}
      {@render carrossel(
        'Artistas',
        rotaTudoDe('artistas'),
        estadoHub.artists.itens,
        estadoHub.artists.carregando,
        estadoHub.artists.erro,
        estadoHub.artists.offline,
        () => void carregarGrupoHub('artists'),
        abrirHub,
        null,
      )}
      {@render carrossel(
        'Álbuns',
        rotaTudoDe('albuns'),
        estadoHub.albums.itens,
        estadoHub.albums.carregando,
        estadoHub.albums.erro,
        estadoHub.albums.offline,
        () => void carregarGrupoHub('albums'),
        abrirHub,
        null,
      )}
      {@render carrossel(
        'Músicas',
        rotaTudoDe('faixas'),
        estadoHub.tracks.itens,
        estadoHub.tracks.carregando,
        estadoHub.tracks.erro,
        estadoHub.tracks.offline,
        () => void carregarGrupoHub('tracks'),
        abrirHub,
        (item) => void tocarHub(item),
      )}
      {@render carrossel(
        'Playlists',
        rotaTudoDe('playlists'),
        estadoHub.playlists.itens,
        estadoHub.playlists.carregando,
        estadoHub.playlists.erro,
        estadoHub.playlists.offline,
        () => void carregarGrupoHub('playlists'),
        abrirHub,
        null,
      )}

      <nav class="mais-colecoes" aria-label="Mais coleções">
        <a class="ver-colecoes" href="#/library/mixes">Mixes e rádios</a>
      </nav>
    </div>
  </section>
{:else}
  <section class="rota" aria-labelledby="library-title">
  <header class="cabecalho">
    <div class="titulos">
      <h1 id="library-title" data-focus-key="route-library" tabindex="-1">{definicao.rotulo}</h1>
      {#if definicao.descricao}
        <p class="descricao">{definicao.descricao}</p>
      {/if}
    </div>

    {#if definicao.kind}
      <div class="controles">
        <label class="ordenacao">
          <span class="ordenacao-rotulo">Ordem</span>
          <select class="ordenacao-selecao" value={ordenacao} onchange={trocarOrdenacao}>
            {#each ORDENACOES as opcao (opcao.id)}
              <option value={opcao.id}>{opcao.rotulo}</option>
            {/each}
          </select>
        </label>
        <Botao
          variante="primario"
          desabilitado={sincronizando}
          aoClicar={() => void sincronizar()}
        >
          {sincronizando ? 'Sincronizando…' : 'Sincronizar'}
        </Botao>
      </div>
    {/if}
  </header>

  {#if estatisticas}
    <p class="estatisticas" role="status">{estatisticas}</p>
  {/if}

  {#if erroSincronizacao}
    <p class="erro" role="alert">{erroSincronizacao}</p>
  {/if}

  {#if definicao.modo === 'wip'}
    <Vazio titulo="Em construção" corpo={definicao.descricao} glifo="aviso" />
  {:else if carregando && itens.length === 0}
    <Esqueleto
      variante={definicao.modo === 'lista' ? 'lista' : 'grade'}
      rotulo="Carregando…"
      quantidade={6}
    />
  {:else if erro}
    <Falha
      mensagem={erro}
      offline={offline}
      aoTentarDeNovo={() => {
        if (definicao.kind !== null) void carregarPrimeira(definicao.kind, ordenacao);
      }}
    />
  {:else if itens.length === 0}
    <Vazio
      titulo="Nada por aqui"
      corpo="A biblioteca não devolveu itens para esta coleção."
      acaoRotulo="Sincronizar"
      aoAcao={() => void sincronizar()}
    />
  {:else}
    <p class="total">{rotuloTotal(total)}</p>

    {#if definicao.modo === 'lista'}
      <div class="lista-faixas">
        {#each itens as faixa, indice (faixa.id)}
          <LinhaFaixa
            id={faixa.id}
            titulo={faixa.title}
            numero={indice + 1}
            artista={faixa.subtitle}
            imagemId={faixa.imageId}
            duracaoMs={faixa.durationMs}
            artistaId={faixa.artistId}
            explicito={faixa.explicit}
            tocando={tocador.faixaId === faixa.id && tocador.tocando}
            selecionada={selecionada === faixa.id}
            aoSelecionar={(id) => {
              selecionada = id;
            }}
            aoTocar={() => void tocarFaixa(indice)}
          />
        {/each}
      </div>
    {:else}
      <div class="grade">
        {#each itens as item (item.id)}
          <Cartao
            titulo={item.title}
            subtitulo={item.subtitle}
            imagemId={item.imageId}
            tipo={item.type}
            tier={item.qualityTier}
            artistaId={item.artistId}
            explicito={item.explicit}
            aoAbrir={() => abrirItem(item)}
            aoAbrirArtista={item.artistId
              ? () => {
                  location.hash = `#/detail/${encodeURIComponent(item.artistId!)}?tipo=artist`;
                }
              : null}
          />
        {/each}
      </div>
    {/if}

    {#if temMais}
      <div class="mais">
        <Botao desabilitado={carregandoMais} aoClicar={() => void carregarMais()}>
          {carregandoMais ? 'Carregando…' : 'Carregar mais'}
        </Botao>
      </div>
    {/if}
  {/if}
</section>
{/if}

<style>
  .rota {
    display: block grid;
    gap: var(--tl-space-xl);
    min-inline-size: 0;
    max-inline-size: var(--tl-size-content-max);
    margin-inline: auto;
  }

  .cabecalho {
    display: block flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--tl-space-md);
    min-inline-size: 0;
  }

  .titulos {
    display: block grid;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .descricao {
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
  }

  .ordenacao {
    display: inline flex;
    align-items: center;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .ordenacao-rotulo {
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-label-size);
    font-weight: var(--tl-type-label-weight);
    letter-spacing: var(--tl-type-label-tracking);
    text-transform: var(--tl-type-label-transform);
  }

  .ordenacao-selecao {
    min-block-size: var(--tl-size-control-height-desktop);
    max-inline-size: 100%;
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background: var(--tl-color-surface-raised);
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
  }

  .estatisticas,
  .total {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }

  .erro {
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
  }

  .grade {
    display: block grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(var(--tl-space-xxxl) * 4), 1fr));
    gap: var(--tl-space-md);
    inline-size: 100%;
    min-inline-size: 0;
  }

  .carrosseis {
    display: block grid;
    gap: var(--tl-space-xxl);
    min-inline-size: 0;
  }

  .mais-colecoes {
    display: block flex;
    justify-content: start;
  }

  .ver-colecoes {
    color: var(--tl-color-accent);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);

    &:hover,
    &:focus-visible {
      color: var(--tl-color-accent-bright);
    }
  }

  .lista-faixas {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .mais {
    display: block flex;
    justify-content: center;
    padding-block-start: var(--tl-space-sm);
  }

  @media (pointer: coarse) {
    .ordenacao-selecao {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }
</style>
