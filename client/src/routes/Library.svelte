<script module lang="ts">
  import type { LibraryKind, LibrarySort, LibrarySync } from '../lib/ipc/types';
  import { engineIndisponivel, mensagemDoErro } from '../lib/ipc/falha';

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
    mixes: {
      id: 'mixes',
      rotulo: 'Mixes e rádios',
      descricao: 'Mixes e rádios ainda não têm método no contrato da biblioteca.',
      kind: null,
      modo: 'wip',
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
</script>

<script lang="ts">
  import Botao from '../components/comum/Botao.svelte';
  import Cartao from '../components/comum/Cartao.svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import LinhaFaixa from '../components/comum/LinhaFaixa.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import { libraryQuery, librarySync } from '../lib/ipc/commands';
  import type { LibraryItem } from '../lib/ipc/types';
  import { getTocador } from '../lib/tocador/Tocador.svelte';

  let { params }: { params?: { colecao?: string } } = $props();

  const tocador = getTocador();
  const LIMITE = 50;

  const definicao = $derived(definirColecao(params?.colecao));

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

  $effect(() => {
    const colecao = definicao;
    const ordem = ordenacao;
    if (colecao.kind === null) {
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
    const kind = definicao.kind;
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
      if (definicao.kind !== null) {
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
