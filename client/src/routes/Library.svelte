<script module lang="ts">
  import type { EntradaMenu } from '../components/comum/MenuContexto.svelte';
  import type { ItemTrilho } from '../components/comum/Trilho.svelte';
  import { libraryQuery } from '../lib/ipc/commands';
  import { codigoDoErro, engineIndisponivel } from '../lib/ipc/falha';
  import type { ItemSalvarMaisTarde } from '../lib/ipc/salvarMaisTarde';
  import { baixados } from '../lib/baixados.svelte';
  import { colecaoSync } from '../lib/colecaoSync.svelte';
  import { descreverErroBiblioteca, rotuloTotal } from '../lib/colecaoTexto';
  import type { Dicionario } from '../lib/i18n/dicionario';
  import { t as traduzir } from '../lib/i18n/dicionario';
  import { rotuloDeTitulo } from '../lib/rotulo';
  import type { LibraryItem, LibraryKind, LibrarySort } from '../lib/ipc/types';

  export type ModoColecao = 'grade' | 'lista' | 'wip' | 'salvar';

  export const ACAO_SALVAR = 'salvar-mais-tarde';

  export type IdAbaSalvar = 'todas' | 'albuns' | 'faixas' | 'artistas' | 'playlists' | 'videos';

  export interface AbaSalvar {
    id: IdAbaSalvar;
    kind: string | null;
  }

  export const ABAS_SALVAR: readonly AbaSalvar[] = [
    { id: 'todas', kind: null },
    { id: 'albuns', kind: 'albums' },
    { id: 'faixas', kind: 'tracks' },
    { id: 'artistas', kind: 'artists' },
    { id: 'playlists', kind: 'playlists' },
    { id: 'videos', kind: 'videos' },
  ];

  export function filtrarSalvar(
    itens: readonly ItemSalvarMaisTarde[],
    aba: IdAbaSalvar,
  ): ItemSalvarMaisTarde[] {
    const definicao = ABAS_SALVAR.find((candidata) => candidata.id === aba);
    if (!definicao || !definicao.kind) return [...itens];
    return itens.filter((item) => item.kind === definicao.kind);
  }

  export function entradasSalvarFaixa(salva: boolean, dicio: Dicionario): EntradaMenu[] {
    return [
      { tipo: 'separador', id: 'separador-salvar' },
      {
        tipo: 'item',
        id: ACAO_SALVAR,
        rotulo: traduzir(dicio, salva ? 'salvar.menu.remover' : 'salvar.menu.adicionar'),
      },
    ];
  }

  export type SecaoOffline = 'albums' | 'artists' | 'tracks' | 'playlists';

  // Chip offline por seção: conta só o pronto (baixados.itens), sem persistir.
  export function contarOfflinePorSecao(
    itens: readonly { type: string | null }[],
  ): Record<SecaoOffline, number> {
    const contas: Record<SecaoOffline, number> = { albums: 0, artists: 0, tracks: 0, playlists: 0 };
    for (const item of itens) {
      if (item.type === 'album') contas.albums += 1;
      else if (item.type === 'artist') contas.artists += 1;
      else if (item.type === 'track') contas.tracks += 1;
      else if (item.type === 'playlist') contas.playlists += 1;
    }
    return contas;
  }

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
    { id: 'added', rotulo: 'Data de adição' },
    { id: 'alphabetical', rotulo: 'A–Z' },
    { id: 'release', rotulo: 'Lançamento' },
    { id: 'artist', rotulo: 'Artista' },
  ];

  export const ORDENACOES_POR_KIND: Record<KindCarrossel, readonly LibrarySort[]> = {
    albums: ['added', 'alphabetical', 'artist', 'release'],
    artists: ['added', 'alphabetical'],
    tracks: ['added', 'alphabetical', 'artist'],
    playlists: ['added', 'alphabetical'],
  };

  export function ordenacoesDe(kind: LibraryKind | null): readonly OrdenacaoBiblioteca[] {
    const ids = kind === null ? [] : (ORDENACOES_POR_KIND[kind as KindCarrossel] ?? []);
    return ids.flatMap((id) => ORDENACOES.filter((opcao) => opcao.id === id));
  }

  export function entradasDeOrdenacao(kind: LibraryKind | null, atual: LibrarySort): EntradaMenu[] {
    const opcoes = ordenacoesDe(kind);
    const efetiva = opcoes.some((opcao) => opcao.id === atual) ? atual : 'added';
    return opcoes.map((opcao) => ({
      tipo: 'item',
      id: opcao.id,
      rotulo: opcao.rotulo,
      selecionado: opcao.id === efetiva,
    }));
  }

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
      rotulo: 'Músicas',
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
      descricao: 'Itens guardados para ouvir mais tarde.',
      kind: null,
      modo: 'salvar',
    },
    baixados: {
      id: 'baixados',
      rotulo: 'Baixados',
      descricao: 'Faixas disponíveis offline neste dispositivo.',
      kind: null,
      modo: 'lista',
    },
  };

  export function definirColecao(slug: string | undefined): DefinicaoColecao {
    return COLECOES[slug ?? 'albuns'] ?? COLECOES.albuns!;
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

  export const sessaoHub = $state({ exigeLogin: false });

  export function esvaziarHub(): void {
    for (const grupo of GRUPOS_HUB) {
      if (grupo.kind === null) continue;
      estadoHub[grupo.kind] = carrosselVazio();
    }
    sessaoHub.exigeLogin = false;
  }

  export function rotaTudoDe(id: IdGrupoHub): string {
    return GRUPOS_HUB.find((grupo) => grupo.id === id)?.rotaTudo ?? '#/library';
  }

  export function itemDaBiblioteca(item: LibraryItem): ItemTrilho {
    return {
      id: item.id,
      titulo: rotuloDeTitulo(item.id, item.title),
      subtitulo: item.subtitle,
      imagemId: item.imageId,
      tipo: item.type,
      artistaId: item.artistId,
      albumId: item.albumId,
      explicito: item.explicit,
    };
  }

  export async function carregarGrupoHub(kind: KindCarrossel, manter = false): Promise<void> {
    const estado = estadoHub[kind];
    if (estado.carregando) return;
    estado.carregando = true;
    estado.erro = null;
    estado.offline = false;
    try {
      const pagina = await libraryQuery({ kind, limit: LIMITE_CARROSSEL, offset: 0, sort: 'added' });
      estado.itens = pagina.items.map(itemDaBiblioteca);
    } catch (falha) {
      if (codigoDoErro(falha) === 'unauthorized') {
        estado.itens = [];
        sessaoHub.exigeLogin = true;
      }
      if (!manter || estado.itens.length === 0) {
        estado.erro = descreverErroBiblioteca(falha);
        estado.offline = engineIndisponivel(falha, estado.erro);
      }
    } finally {
      estado.carregando = false;
    }
  }

  export async function carregarHub(manter = false): Promise<void> {
    sessaoHub.exigeLogin = false;
    const kinds = GRUPOS_HUB.flatMap((grupo) => (grupo.kind === null ? [] : [grupo.kind]));
    await Promise.all(kinds.map((kind) => carregarGrupoHub(kind, manter)));
  }
</script>

<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import Botao from '../components/comum/Botao.svelte';
  import Cartao from '../components/comum/Cartao.svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import CabecalhoColunas from '../components/comum/CabecalhoColunas.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import Icone from '../components/Icone.svelte';
  import LinhaFaixa from '../components/comum/LinhaFaixa.svelte';
  import MenuContexto from '../components/comum/MenuContexto.svelte';
  import Trilho from '../components/comum/Trilho.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import VerTudo from '../components/comum/VerTudo.svelte';
  import {
    ACAO_TOCAR,
    destinoDaAcaoDoMenu,
    entradasDoMenuFaixa,
  } from '../lib/colecaoMenu';
  import Filtros from '../components/comum/Filtros.svelte';
  import { dicionarioAtivo, formatarNumero, idiomaAtual, t } from '../lib/i18n/index';
  import { salvarMaisTardeDefinir, salvarMaisTardeListar } from '../lib/ipc/salvarMaisTarde';
  import { TIPO_CARGA, cargaParaTexto } from '../components/nav/PastaArvore.svelte';
  import {
    abaDoSlug,
    contagensDaColecao,
    filtrosDasAbas,
    rotaDaAba,
    subtituloDoAlbum,
    type IdAbaColecao,
  } from '../lib/abasColecao';
  import { ORIGEM_MUSICAS, reproduzirColecaoCompleta, type ModoReproducao } from '../lib/colecaoTocar';
  import { tocarEntradaDeRecentes, tocarItemDeColecao } from '../lib/tocarCartao';
  import { MOLDE_DE_CAPA_LOCAL } from '../lib/ipc/capas';
  import { recentesAlbum } from '../lib/recentesAlbum.svelte';
  import { salvos } from '../lib/salvos.svelte';
  import { sessaoAuth } from '../lib/ipc/sessaoAuth.svelte';
  import { getTocador } from '../lib/tocador/Tocador.svelte';
  import { itemDoRecente, rotaDoAlbumRecente } from './LibraryRecentes.svelte';
  import { playlistCreate } from '../lib/ipc/commands';

  let { params }: { params?: { colecao?: string } } = $props();

  const tocador = getTocador();
  const dicio = $derived(dicionarioAtivo());
  const idioma = $derived(idiomaAtual.atual);
  const LIMITE = 50;

  const slug = $derived(params?.colecao?.trim() ?? '');
  const definicao = $derived(slug === '' ? null : definirColecao(slug));
  const ehHub = $derived(definicao === null);

  let ordenacao = $state<LibrarySort>('added');
  let itens = $state<LibraryItem[]>([]);
  let novaPlaylistNome = $state('');
  let criandoPlaylist = $state(false);
  let erroPlaylist = $state<string | null>(null);

  async function criarPlaylist(): Promise<void> {
    const nome = novaPlaylistNome.trim();
    if (!nome || criandoPlaylist) return;
    criandoPlaylist = true;
    erroPlaylist = null;
    try {
      await playlistCreate(nome);
      novaPlaylistNome = '';
      await carregarHub(true);
    } catch {
      erroPlaylist = 'Não foi possível criar a playlist.';
    } finally {
      criandoPlaylist = false;
    }
  }
  let total = $state(0);
  let carregando = $state(false);
  let carregandoMais = $state(false);
  let erro = $state<string | null>(null);
  let offline = $state(false);
  let preparando = $state(false);
  let preparandoLista = $state(false);
  let selecionada = $state<string | null>(null);
  let menu = $state<{ faixa: LibraryItem; x: number; y: number } | null>(null);
  let menuOrdem = $state<{ x: number; y: number } | null>(null);
  let preparandoFila = $state(false);
  let erroFila = $state<string | null>(null);
  let ocupadoId = $state<string | null>(null);
  let pedidoAtual = 0;
  let salvarItens = $state<{ kind: string; id: string }[]>([]);
  let salvarNext = $state<string | null>(null);
  let salvarCarregando = $state(false);
  let salvarCarregandoMais = $state(false);
  let salvarErro = $state<string | null>(null);
  let salvarOffline = $state(false);
  let salvarAba = $state<IdAbaSalvar>('todas');
  let salvarIds = $state<Set<string>>(new Set());
  let salvarIdsProntos = $state(false);
  let offlinePronto = $state(false);

  let exigeLoginLista = $state(false);

  const semSessaoHub = $derived(colecaoSync.exigeLogin || sessaoHub.exigeLogin);

  const ordenacoesDisponiveis = $derived(ordenacoesDe(definicao?.kind ?? null));
  const ordenacaoEfetiva = $derived(
    ordenacoesDisponiveis.some((opcao) => opcao.id === ordenacao) ? ordenacao : 'added',
  );
  const rotuloColecao = $derived(
    definicao === null ? null : t(dicio, `biblioteca.colecao.${definicao.id}`),
  );
  const descricaoColecao = $derived(
    definicao === null ? null : t(dicio, `biblioteca.colecaoDescricao.${definicao.id}`),
  );
  const entradasOrdem = $derived(
    entradasDeOrdenacao(definicao?.kind ?? null, ordenacaoEfetiva).map((opcao) =>
      opcao.tipo === 'item' ? { ...opcao, rotulo: t(dicio, `biblioteca.ordem.${opcao.id}`) } : opcao,
    ),
  );
  const abaAtiva = $derived(definicao?.kind ? abaDoSlug(definicao.id) : null);
  const contagens = $derived.by(() => {
    const base = contagensDaColecao(colecaoSync.resposta);
    if (abaAtiva !== null && itens.length > 0) base[abaAtiva] = total;
    return base;
  });
  const filtrosAbas = $derived(
    filtrosDasAbas(abaAtiva ?? '', contagens, (id) => t(dicio, `biblioteca.colecao.${id}`)),
  );
  const temMais = $derived(itens.length < total);
  const offlinePorSecao = $derived(contarOfflinePorSecao(baixados.itens));
  const offlineDaLista = $derived(
    definicao?.kind && definicao.kind !== 'favorites'
      ? (offlinePorSecao[definicao.kind] ?? 0)
      : 0,
  );
  const salvarFiltrados = $derived(filtrarSalvar(salvarItens, salvarAba));
  const filtrosSalvar = $derived(
    ABAS_SALVAR.map((aba) => ({
      id: aba.id,
      rotulo: t(dicio, `salvar.aba.${aba.id}`),
      ativo: aba.id === salvarAba,
      contagem: filtrarSalvar(salvarItens, aba.id).length,
    })),
  );

  function abrirAba(id: string): void {
    const aba = abaDoSlug(id);
    if (aba !== null && aba !== abaAtiva) location.hash = rotaDaAba(aba as IdAbaColecao);
  }
  const sincronizando = $derived(colecaoSync.estado === 'sincronizando');

  const hubVazia = $derived(
    recentesAlbum.entradas.length === 0 &&
    GRUPOS_HUB.every((grupo) => grupo.kind === null || estadoHub[grupo.kind].itens.length === 0),
  );
  const itensRecentes = $derived(
    recentesAlbum.entradas.slice(0, LIMITE_CARROSSEL).map((entrada) => itemDoRecente(entrada.album)),
  );

  onMount(() => {
    if (ehHub) void prepararHub();
  });

  $effect(() => {
    if (!ehHub) return;
    untrack(() => void prepararHub());
  });

  $effect(() => {
    if (sessaoHub.exigeLogin || exigeLoginLista) sessaoAuth.encerrar();
  });

  $effect(() => {
    const colecao = definicao;
    const ordem = ordenacaoEfetiva;
    if (
      colecao === null ||
      (colecao.kind === null && colecao.id !== 'baixados' && colecao.id !== 'salvar')
    ) {
      pedidoAtual += 1;
      itens = [];
      total = 0;
      carregando = false;
      carregandoMais = false;
      erro = null;
      offline = false;
      exigeLoginLista = false;
      return;
    }
    if (colecao.id === 'salvar') {
      pedidoAtual += 1;
      itens = [];
      total = 0;
      untrack(() => void carregarSalvar());
      return;
    }
    const kind = colecao.kind;
    if (kind === null) {
      untrack(() => void baixados.carregar());
      return;
    }
    offlinePronto = false;
    untrack(() => {
      void baixados.carregar().finally(() => {
        offlinePronto = true;
      });
      if (kind === 'tracks') void garantirSalvarIds();
      void prepararLista(kind, ordem);
    });
  });

  function sincronizacaoPendente(): boolean {
    const estado = colecaoSync.estado;
    return estado === 'desconhecido' || estado === 'sincronizando';
  }

  async function prepararHub(): Promise<void> {
    if (preparando) return;
    preparando = true;
    try {
      await Promise.all([recentesAlbum.carregarPrimeira(), carregarHub(), baixados.carregar()]);
      if (sincronizacaoPendente()) {
        const resposta = await colecaoSync.garantir();
        if (resposta !== null) {
          await Promise.all([recentesAlbum.carregarPrimeira(true), carregarHub(true)]);
        }
      }
    } finally {
      preparando = false;
    }
  }

  async function prepararLista(
    kind: NonNullable<DefinicaoColecao['kind']>,
    sort: (typeof ORDENACOES)[number]['id'],
  ): Promise<void> {
    preparandoLista = true;
    try {
      await carregarPrimeira(kind, sort);
      if (sincronizacaoPendente()) {
        const resposta = await colecaoSync.garantir();
        if (resposta !== null) await carregarPrimeira(kind, sort, true);
      }
    } finally {
      preparandoLista = false;
    }
  }

  function abrirMenu(id: string, ancora: { x: number; y: number }): void {
    const faixa = itens.find((candidata) => candidata.id === id);
    if (faixa) menu = { faixa, ...ancora };
  }

  function acionarMenu(acao: string): void {
    const aberto = menu;
    menu = null;
    if (!aberto) return;
    if (acao === ACAO_TOCAR) {
      void tocarFaixa(itens.findIndex((candidata) => candidata.id === aberto.faixa.id));
      return;
    }
    if (acao === ACAO_SALVAR) {
      void alternarSalvarFaixa(aberto.faixa);
      return;
    }
    const destino = destinoDaAcaoDoMenu(acao, aberto.faixa);
    if (destino) location.hash = destino;
  }

  function chaveSalvar(kind: string, id: string): string {
    return `${kind}:${id}`;
  }

  async function garantirSalvarIds(): Promise<void> {
    if (salvarIdsProntos) return;
    salvarIdsProntos = true;
    try {
      const pagina = await salvarMaisTardeListar();
      salvarIds = new Set(pagina.items.map((item) => chaveSalvar(item.kind, item.id)));
    } catch {
      salvarIdsProntos = false;
    }
  }

  async function alternarSalvarFaixa(faixa: LibraryItem): Promise<void> {
    const chave = chaveSalvar('tracks', faixa.id);
    const salvar = !salvarIds.has(chave);
    try {
      await salvarMaisTardeDefinir('tracks', faixa.id, salvar);
      const proximos = new Set(salvarIds);
      if (salvar) proximos.add(chave);
      else proximos.delete(chave);
      salvarIds = proximos;
    } catch {
      erroFila = t(dicio, 'salvar.erro');
    }
  }

  async function carregarSalvar(): Promise<void> {
    salvarCarregando = true;
    salvarErro = null;
    salvarOffline = false;
    try {
      const pagina = await salvarMaisTardeListar();
      salvarItens = pagina.items;
      salvarNext = pagina.next;
      salvarIds = new Set(pagina.items.map((item) => chaveSalvar(item.kind, item.id)));
      salvarIdsProntos = pagina.next === null;
    } catch (falha) {
      salvarErro = descreverErroBiblioteca(falha);
      salvarOffline = engineIndisponivel(falha, salvarErro);
    } finally {
      salvarCarregando = false;
    }
  }

  async function carregarMaisSalvar(): Promise<void> {
    if (!salvarNext || salvarCarregandoMais) return;
    salvarCarregandoMais = true;
    try {
      const pagina = await salvarMaisTardeListar(salvarNext);
      salvarItens = [...salvarItens, ...pagina.items];
      salvarNext = pagina.next;
      const proximos = new Set(salvarIds);
      for (const item of pagina.items) proximos.add(chaveSalvar(item.kind, item.id));
      salvarIds = proximos;
      if (pagina.next === null) salvarIdsProntos = true;
    } catch (falha) {
      salvarErro = descreverErroBiblioteca(falha);
      salvarOffline = engineIndisponivel(falha, salvarErro);
    } finally {
      salvarCarregandoMais = false;
    }
  }

  async function tirarSalvar(item: { kind: string; id: string }): Promise<void> {
    try {
      await salvarMaisTardeDefinir(item.kind, item.id, false);
      salvarItens = salvarItens.filter(
        (candidato) => !(candidato.kind === item.kind && candidato.id === item.id),
      );
      const proximos = new Set(salvarIds);
      proximos.delete(chaveSalvar(item.kind, item.id));
      salvarIds = proximos;
    } catch (falha) {
      salvarErro = descreverErroBiblioteca(falha);
      salvarOffline = engineIndisponivel(falha, salvarErro);
    }
  }

  function rotuloKindSalvar(kind: string): string {
    const aba = ABAS_SALVAR.find((candidata) => candidata.kind === kind);
    if (!aba) return kind;
    return t(dicio, `salvar.aba.${aba.id}`);
  }

  function aoArrastarFaixa(evento: DragEvent, id: string): void {
    evento.dataTransfer?.setData(TIPO_CARGA, cargaParaTexto({ tipo: 'faixa', id }));
    if (evento.dataTransfer) evento.dataTransfer.effectAllowed = 'copy';
  }

  function aoArrastarPlaylist(evento: DragEvent, id: string): void {
    evento.dataTransfer?.setData(TIPO_CARGA, cargaParaTexto({ tipo: 'playlist', id }));
    if (evento.dataTransfer) evento.dataTransfer.effectAllowed = 'move';
  }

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

  async function tocarRecente(item: ItemTrilho): Promise<void> {
    if (ocupadoId !== null) return;
    const achado = recentesAlbum.entradas.find((candidata) => candidata.album.id === item.id);
    if (!achado) return;
    ocupadoId = item.id;
    try {
      await tocarEntradaDeRecentes(tocador, achado, () => abrirRecente(item.id));
    } finally {
      if (ocupadoId === item.id) ocupadoId = null;
    }
  }

  async function tocarGrupo(item: ItemTrilho): Promise<void> {
    if (item.tipo !== 'album' && item.tipo !== 'artist' && item.tipo !== 'playlist') return;
    if (ocupadoId !== null) return;
    ocupadoId = item.id;
    try {
      await tocarItemDeColecao(tocador, item.tipo, item.id, item.titulo, () => abrirHub(item.id));
    } finally {
      if (ocupadoId === item.id) ocupadoId = null;
    }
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
      ORIGEM_MUSICAS,
    );
  }

  async function carregarPrimeira(
    kind: NonNullable<DefinicaoColecao['kind']>,
    sort: (typeof ORDENACOES)[number]['id'],
    manter = false,
  ): Promise<void> {
    const pedido = ++pedidoAtual;
    carregando = true;
    carregandoMais = false;
    erro = null;
    offline = false;
    if (!manter) {
      itens = [];
      total = 0;
      selecionada = null;
    }
    try {
      const pagina = await libraryQuery({ kind, limit: LIMITE, offset: 0, sort });
      if (pedido !== pedidoAtual) return;
      itens = pagina.items;
      total = pagina.total;
      exigeLoginLista = false;
    } catch (falha) {
      if (pedido !== pedidoAtual) return;
      if (manter && itens.length > 0) return;
      if (codigoDoErro(falha) === 'unauthorized') {
        exigeLoginLista = true;
        erro = null;
        offline = false;
      } else {
        erro = descreverErroBiblioteca(falha, t(dicio, 'biblioteca.erro.consulta'));
        offline = engineIndisponivel(falha, erro);
      }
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
        sort: ordenacaoEfetiva,
      });
      if (pedido !== pedidoAtual) return;
      const vistos = new Set(itens.map((item) => item.id));
      itens = [...itens, ...pagina.items.filter((item) => !vistos.has(item.id))];
      total = pagina.total;
      exigeLoginLista = false;
    } catch (falha) {
      if (pedido === pedidoAtual) {
        if (codigoDoErro(falha) === 'unauthorized') {
          exigeLoginLista = true;
          if (itens.length === 0) {
            erro = descreverErroBiblioteca(falha, t(dicio, 'biblioteca.erro.consulta'));
            offline = engineIndisponivel(falha, erro);
          }
        } else {
          erro = descreverErroBiblioteca(falha, t(dicio, 'biblioteca.erro.consulta'));
          offline = engineIndisponivel(falha, erro);
        }
      }
    } finally {
      if (pedido === pedidoAtual) carregandoMais = false;
    }
  }

  async function sincronizar(): Promise<void> {
    if (colecaoSync.estado === 'sincronizando') return;
    await colecaoSync.atualizar();
    if (definicao?.id === 'baixados') {
      await baixados.carregar(true);
    } else if (definicao?.kind) {
      await carregarPrimeira(definicao.kind, ordenacaoEfetiva, true);
    }
    await Promise.all([recentesAlbum.carregarPrimeira(true), carregarHub(true)]);
  }

  function abrirMenuOrdem(evento: MouseEvent): void {
    if (menuOrdem !== null) {
      menuOrdem = null;
      return;
    }
    const caixa = evento.currentTarget instanceof HTMLElement
      ? evento.currentTarget.getBoundingClientRect()
      : null;
    menuOrdem = { x: caixa?.left ?? evento.clientX, y: caixa?.bottom ?? evento.clientY };
  }

  function escolherOrdenacao(id: string): void {
    const opcao = ordenacoesDisponiveis.find((candidata) => candidata.id === id);
    if (opcao) ordenacao = opcao.id;
  }

  async function sortearColecao(): Promise<void> {
    const kind = definicao?.kind ?? null;
    if (kind === null || preparandoFila) return;
    preparandoFila = true;
    erroFila = null;
    try {
      if (!(await tocador.tocarEscopo(kind))) {
        erroFila = t(dicio, 'biblioteca.erro.consulta');
      }
    } finally {
      preparandoFila = false;
    }
  }

  async function reproduzirColecao(modo: ModoReproducao): Promise<void> {
    const kind = definicao?.kind ?? null;
    if (kind === null || preparandoFila) return;
    preparandoFila = true;
    erroFila = null;
    try {
      await reproduzirColecaoCompleta(tocador, libraryQuery, kind, ordenacaoEfetiva, modo);
    } catch (falha) {
      erroFila = descreverErroBiblioteca(falha, t(dicio, 'biblioteca.erro.consulta'));
    } finally {
      preparandoFila = false;
    }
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
      ORIGEM_MUSICAS,
    );
  }

  async function tocarBaixado(indice: number): Promise<void> {
    const faixa = baixados.itens[indice];
    if (!faixa) return;
    if (faixa.id === tocador.faixaId) {
      await tocador.alternarReproducao();
      return;
    }
    await tocador.tocarLista(
      baixados.itens.map((item) => item.id),
      indice,
      ORIGEM_MUSICAS,
    );
  }

  function removerBaixado(id: string): void {
    void baixados.remover(id);
  }
</script>

{#snippet chipOffline(n: number)}
  <p class="chip-offline">
    <Icone nome="baixados" tamanho="pequeno" />
    <span>{t(dicio, 'colecao.offline.chip', { n: formatarNumero(n, idioma) })}</span>
  </p>
{/snippet}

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
  aguardando = false,
  corpoVazio: string,
  ocupado: string | null = null,
  offlineProntos: number | null = null,
)}
  {#if (carregando || aguardando) && itens.length === 0}
    <div class="grupo">
      <h2 class="titulo-grupo">{titulo}</h2>
      {#if (offlineProntos ?? 0) > 0}{@render chipOffline(offlineProntos ?? 0)}{/if}
      <Esqueleto variante="grade" rotulo={t(dicio, 'biblioteca.carrossel.carregando', { titulo })} quantidade={4} />
    </div>
  {:else if erro}
    <div class="grupo">
      <h2 class="titulo-grupo">{titulo}</h2>
      {#if (offlineProntos ?? 0) > 0}{@render chipOffline(offlineProntos ?? 0)}{/if}
      <Falha mensagem={erro} offline={offline} aoTentarDeNovo={aoRecarregar} />
      <VerTudo href={rotaTudo} rotulo={t(dicio, 'comum.ver-tudo-em', { titulo })} />
    </div>
  {:else if itens.length === 0}
    <div class="grupo">
      <h2 class="titulo-grupo">{titulo}</h2>
      {#if (offlineProntos ?? 0) > 0}{@render chipOffline(offlineProntos ?? 0)}{/if}
      <Vazio titulo={t(dicio, 'biblioteca.carrossel.vazio', { titulo })} corpo={corpoVazio} />
      <VerTudo href={rotaTudo} rotulo={t(dicio, 'comum.ver-tudo-em', { titulo })} />
    </div>
  {:else}
    <div class="grupo">
      {#if (offlineProntos ?? 0) > 0}{@render chipOffline(offlineProntos ?? 0)}{/if}
      <Trilho
        titulo={titulo}
        itens={itens}
        images={MOLDE_DE_CAPA_LOCAL}
        verTudo={rotaTudo}
        aoAbrirItem={aoAbrirItem}
        aoTocarItem={aoTocarItem}
        ocupadoId={ocupado}
      />
    </div>
  {/if}
{/snippet}

{#if definicao === null}
  <section class="rota" aria-labelledby="library-title">
    <h1 id="library-title" class="tl-visualmente-oculto" data-focus-key="route-library" tabindex="-1">{t(dicio, 'biblioteca.titulo')}</h1>

    {#if !semSessaoHub}
      <form
        class="nova-playlist"
        onsubmit={(evento) => {
          evento.preventDefault();
          void criarPlaylist();
        }}
      >
        <label>
          Nova playlist
          <input
            type="text"
            bind:value={novaPlaylistNome}
            placeholder="Nome da playlist"
            disabled={criandoPlaylist}
          />
        </label>
        <Botao
          desabilitado={criandoPlaylist || novaPlaylistNome.trim() === ''}
          aoClicar={() => void criarPlaylist()}
        >Criar</Botao>
        {#if erroPlaylist}
          <p class="erro" role="alert">{erroPlaylist}</p>
        {/if}
      </form>
    {/if}

    {#if sincronizando}
      <div class="sincronizacao" role="status">
        <p>{t(dicio, 'biblioteca.sincronizando')}</p>
        <Botao aoClicar={() => colecaoSync.cancelar()}>{t(dicio, 'biblioteca.cancelar')}</Botao>
      </div>
    {:else if semSessaoHub}
      <article class="convite" aria-labelledby="library-convite">
        <p class="convite-chamada">{t(dicio, 'so-com-sessao')}</p>
        <div class="convite-corpo">
          <h2 id="library-convite" class="convite-titulo">{t(dicio, 'entre-sincronizar')}</h2>
          <p class="convite-texto">
            {t(dicio, 'biblioteca.convite.colecao')}
          </p>
          <a class="convite-acao" href="#/auth">{t(dicio, 'entrar-tidal')}</a>
        </div>
      </article>
    {:else if colecaoSync.estado === 'falha' && hubVazia}
      <Falha
        mensagem={colecaoSync.erro ?? t(dicio, 'biblioteca.sinc.falha')}
        offline={colecaoSync.offline}
        aoTentarDeNovo={() => void prepararHub()}
      />
    {:else if colecaoSync.estado === 'falha'}
      <p class="erro" role="alert">{colecaoSync.erro ?? t(dicio, 'biblioteca.sinc.falha')}</p>
    {/if}

    {#if !semSessaoHub}
    {#if hubVazia && colecaoSync.sincronizada}
      <Vazio
        titulo={t(dicio, 'biblioteca.vazia.titulo')}
        corpo={t(dicio, 'biblioteca.vazia.corpo')}
      />
      <p class="nota-explorar">{t(dicio, 'biblioteca.explorar.convite')} <a href="#/explore">{t(dicio, 'biblioteca.explorar.link')}</a>.</p>
      <nav class="mais-colecoes" aria-label={t(dicio, 'biblioteca.maisColecoes')}>
        <a class="ver-colecoes" href="#/library/mixes">{t(dicio, 'biblioteca.mixes.link')}</a>
        <a class="ver-colecoes" href="#/library/uploads">Envios</a>
        <a class="ver-colecoes" href="#/library/atividade">Minha atividade</a>
      </nav>
    {:else}
    <div class="carrosseis">
      {@render carrossel(
        t(dicio, 'biblioteca.grupo.recentes'),
        rotaTudoDe('recentes'),
        itensRecentes,
        recentesAlbum.carregando,
        recentesAlbum.erro,
        recentesAlbum.offline,
        () => void recentesAlbum.carregarPrimeira(),
        abrirRecente,
        (item) => void tocarRecente(item),
        sincronizando || preparando,
        t(dicio, 'biblioteca.carrossel.semItensRecentes'),
        ocupadoId,
        null,
      )}
      {@render carrossel(
        t(dicio, 'biblioteca.grupo.artistas'),
        rotaTudoDe('artistas'),
        estadoHub.artists.itens,
        estadoHub.artists.carregando,
        estadoHub.artists.erro,
        estadoHub.artists.offline,
        () => void carregarGrupoHub('artists'),
        abrirHub,
        (item) => void tocarGrupo(item),
        sincronizando || preparando,
        t(dicio, 'biblioteca.carrossel.semItens'),
        ocupadoId,
        offlinePorSecao.artists,
      )}
      {@render carrossel(
        t(dicio, 'biblioteca.grupo.albuns'),
        rotaTudoDe('albuns'),
        estadoHub.albums.itens,
        estadoHub.albums.carregando,
        estadoHub.albums.erro,
        estadoHub.albums.offline,
        () => void carregarGrupoHub('albums'),
        abrirHub,
        (item) => void tocarGrupo(item),
        sincronizando || preparando,
        t(dicio, 'biblioteca.carrossel.semItens'),
        ocupadoId,
        offlinePorSecao.albums,
      )}
      {@render carrossel(
        t(dicio, 'biblioteca.grupo.faixas'),
        rotaTudoDe('faixas'),
        estadoHub.tracks.itens,
        estadoHub.tracks.carregando,
        estadoHub.tracks.erro,
        estadoHub.tracks.offline,
        () => void carregarGrupoHub('tracks'),
        abrirHub,
        (item) => void tocarHub(item),
        sincronizando || preparando,
        t(dicio, 'biblioteca.carrossel.semItens'),
        undefined,
        offlinePorSecao.tracks,
      )}
      {@render carrossel(
        t(dicio, 'biblioteca.grupo.playlists'),
        rotaTudoDe('playlists'),
        estadoHub.playlists.itens,
        estadoHub.playlists.carregando,
        estadoHub.playlists.erro,
        estadoHub.playlists.offline,
        () => void carregarGrupoHub('playlists'),
        abrirHub,
        (item) => void tocarGrupo(item),
        sincronizando || preparando,
        t(dicio, 'biblioteca.carrossel.semItens'),
        ocupadoId,
        offlinePorSecao.playlists,
      )}

      <nav class="mais-colecoes" aria-label={t(dicio, 'biblioteca.maisColecoes')}>
        <a class="ver-colecoes" href="#/library/mixes">{t(dicio, 'biblioteca.mixes.link')}</a>
        <a class="ver-colecoes" href="#/library/uploads">Envios</a>
        <a class="ver-colecoes" href="#/library/atividade">Minha atividade</a>
      </nav>
    </div>
    {/if}
    {/if}
  </section>
{:else}
  <section class="rota" aria-labelledby="library-title">
  <header class="cabecalho-colecao">
    <div class="titulos">
      <h1 id="library-title" class="titulo-colecao" data-focus-key="route-library" tabindex="-1">{rotuloColecao}</h1>
      {#if definicao.kind && itens.length > 0}
        <p class="total">{rotuloTotal(total, dicio, idioma)}</p>
      {:else if definicao.id === 'baixados' && baixados.total > 0}
        <p class="total">{rotuloTotal(baixados.total, dicio, idioma)}</p>
      {/if}
      {#if definicao.kind && offlineDaLista > 0}
        {@render chipOffline(offlineDaLista)}
      {:else if definicao.kind && offlinePronto && !baixados.erro}
        <p class="offline-vazio">{t(dicio, 'colecao.offline.vazio')}</p>
      {/if}
    </div>

    {#if definicao.kind}
      <div class="acoes">
        {#if definicao.modo === 'lista'}
          <Botao
            variante="primario"
            desabilitado={itens.length === 0 || preparandoFila}
            aoClicar={() => void reproduzirColecao('ordem')}
          >
            {t(dicio, 'biblioteca.reproduzir')}
          </Botao>
          <Botao
            variante="secundario"
            desabilitado={itens.length === 0 || preparandoFila}
            aoClicar={() => void reproduzirColecao('aleatorio')}
          >
            {t(dicio, 'biblioteca.aleatorio')}
          </Botao>
        {:else if definicao.kind}
          <Botao
            variante="secundario"
            desabilitado={itens.length === 0 || preparandoFila}
            aoClicar={() => void sortearColecao()}
          >
            {t(dicio, 'biblioteca.aleatorio')}
          </Botao>
        {/if}
        <Botao variante="secundario" desabilitado={sincronizando} aoClicar={() => void sincronizar()}>
          {sincronizando ? t(dicio, 'biblioteca.atualizando') : t(dicio, 'biblioteca.atualizar')}
        </Botao>
        <button
          type="button"
          class="botao-ordem"
          aria-label={t(dicio, 'biblioteca.ordenar.rotulo', { colecao: rotuloColecao ?? '' })}
          aria-haspopup="menu"
          aria-expanded={menuOrdem !== null}
          onclick={abrirMenuOrdem}
        >
          <Icone nome="reticencias" />
        </button>
      </div>
    {/if}
  </header>

  {#if abaAtiva !== null}
    <Filtros
      filtros={filtrosAbas}
      aoAlternar={abrirAba}
      rotulo={t(dicio, 'biblioteca.abas.rotulo')}
      idPrefixo="colecao-aba"
      painelId="colecao-painel"
    />
  {/if}

  {#if menuOrdem !== null && definicao.kind}
    <MenuContexto
      rotulo={t(dicio, 'biblioteca.ordenar.rotulo', { colecao: rotuloColecao ?? '' })}
      titulo={t(dicio, 'biblioteca.ordenar.titulo')}
      subtitulo={rotuloColecao}
      itens={entradasOrdem}
      x={menuOrdem.x}
      y={menuOrdem.y}
      aoAcionar={escolherOrdenacao}
      aoFechar={() => {
        menuOrdem = null;
      }}
    />
  {/if}

  {#if exigeLoginLista && itens.length > 0}
    <p class="erro" role="alert">{t(dicio, 'so-com-sessao')} <a class="ver-colecoes" href="#/auth">{t(dicio, 'entrar-tidal')}</a></p>
  {:else if colecaoSync.estado === 'falha' && itens.length > 0}
    <p class="erro" role="alert">{colecaoSync.erro ?? t(dicio, 'biblioteca.sinc.falha')}</p>
  {/if}

  {#if sincronizando && itens.length === 0}
    <div class="sincronizacao" role="status">
      <p>{t(dicio, 'biblioteca.sincronizando')}</p>
      <Botao aoClicar={() => colecaoSync.cancelar()}>{t(dicio, 'biblioteca.cancelar')}</Botao>
    </div>
  {/if}

  <div
    class="painel"
    id="colecao-painel"
    role={abaAtiva !== null ? 'tabpanel' : undefined}
    aria-labelledby={abaAtiva !== null ? `colecao-aba-${abaAtiva}` : undefined}
  >
  {#if definicao.modo === 'wip'}
    <Vazio titulo={t(dicio, 'biblioteca.emConstrucao')} corpo={descricaoColecao} glifo="aviso" />
  {:else if definicao.id === 'salvar'}
    <Filtros
      filtros={filtrosSalvar}
      aoAlternar={(id) => {
        salvarAba = id as IdAbaSalvar;
      }}
      rotulo={rotuloColecao ?? ''}
      idPrefixo="salvar-aba"
      painelId="salvar-painel"
    />
    <div class="painel-salvar" id="salvar-painel" role="tabpanel" aria-labelledby={`salvar-aba-${salvarAba}`}>
      {#if salvarCarregando && salvarItens.length === 0}
        <Esqueleto variante="lista" rotulo={t(dicio, 'carregando')} quantidade={6} />
      {:else if salvarErro && salvarItens.length === 0}
        <Falha
          mensagem={salvarErro}
          offline={salvarOffline}
          aoTentarDeNovo={() => void carregarSalvar()}
        />
      {:else if salvarFiltrados.length === 0}
        <Vazio titulo={t(dicio, 'salvar.vazio.titulo')} corpo={t(dicio, 'salvar.vazio.corpo')} />
      {:else if salvarAba === 'videos'}
        <ul class="salvar-videos">
          {#each salvarFiltrados as item (item.id)}
            <li class="salvar-video">
              <span class="salvar-video-id">{item.id}</span>
              <Botao
                variante="secundario"
                rotulo={t(dicio, 'salvar.menu.remover')}
                aoClicar={() => void tirarSalvar(item)}
              >
                {t(dicio, 'salvar.menu.remover')}
              </Botao>
            </li>
          {/each}
        </ul>
      {:else}
        <ul class="salvar-lista">
          {#each salvarFiltrados as item (item.id)}
            <li class="salvar-linha">
              <span class="salvar-kind">{rotuloKindSalvar(item.kind)}</span>
              <span class="salvar-id">{item.id}</span>
              <Botao
                variante="secundario"
                rotulo={t(dicio, 'salvar.menu.remover')}
                aoClicar={() => void tirarSalvar(item)}
              >
                {t(dicio, 'salvar.menu.remover')}
              </Botao>
            </li>
          {/each}
        </ul>
      {/if}
      {#if salvarNext}
        <div class="mais">
          <Botao desabilitado={salvarCarregandoMais} aoClicar={() => void carregarMaisSalvar()}>
            {salvarCarregandoMais ? t(dicio, 'carregando') : t(dicio, 'carregar-mais')}
          </Botao>
        </div>
      {/if}
    </div>
  {:else if definicao.id === 'baixados'}
    {#if (baixados.carregando || sincronizando) && baixados.itens.length === 0}
      <Esqueleto variante="lista" rotulo={t(dicio, 'carregando')} quantidade={6} />
    {:else if baixados.erro && baixados.itens.length === 0}
      <Falha
        mensagem={baixados.erro}
        offline={baixados.offline}
        aoTentarDeNovo={() => void baixados.carregar()}
      />
    {:else if baixados.itens.length === 0}
      {#if baixados.exigeLogin || colecaoSync.exigeLogin}
        <article class="convite" aria-labelledby="library-convite-lista">
          <p class="convite-chamada">{t(dicio, 'so-com-sessao')}</p>
          <div class="convite-corpo">
            <h2 id="library-convite-lista" class="convite-titulo">{t(dicio, 'entre-sincronizar')}</h2>
            <p class="convite-texto">
              {t(dicio, 'biblioteca.convite.colecao')}
            </p>
            <a class="convite-acao" href="#/auth">{t(dicio, 'entrar-tidal')}</a>
          </div>
        </article>
      {:else}
        <Vazio
          titulo={t(dicio, 'nada-por-aqui')}
          corpo={t(dicio, 'biblioteca.vazia.corpo')}
        />
      {/if}
    {:else}
      {#if baixados.erro}
        <p class="erro" role="alert">{baixados.erro}</p>
      {/if}
      <CabecalhoColunas album={false} />
      <div class="lista-faixas">
        {#each baixados.itens as faixa, indice (faixa.id)}
          <div
            class="linha-baixado"
            role="group"
            aria-label={rotuloDeTitulo(faixa.id, faixa.title)}
            draggable="true"
            ondragstart={(evento) => aoArrastarFaixa(evento, faixa.id)}
          >
            <LinhaFaixa
              id={faixa.id}
              titulo={rotuloDeTitulo(faixa.id, faixa.title)}
              numero={indice + 1}
              artista={faixa.subtitle}
              imagemId={faixa.imageId}
              images={MOLDE_DE_CAPA_LOCAL}
              duracaoMs={faixa.durationMs}
              artistaId={faixa.artistId}
              explicito={faixa.explicit}
              colunas
              mostrarAlbum={false}
              tocando={tocador.faixaId === faixa.id && tocador.tocando}
              selecionada={selecionada === faixa.id}
              aoSelecionar={(id) => {
                selecionada = id;
              }}
              aoTocar={() => void tocarBaixado(indice)}
            />
            <Botao
              variante="secundario"
              desabilitado={baixados.removendo !== null}
              rotulo={t(dicio, 'biblioteca.baixados.remover-titulo', {
                titulo: rotuloDeTitulo(faixa.id, faixa.title),
              })}
              aoClicar={() => removerBaixado(faixa.id)}
            >
              {t(dicio, 'biblioteca.baixados.remover')}
            </Botao>
          </div>
        {/each}
      </div>
    {/if}
  {:else if (preparandoLista || carregando || sincronizando) && itens.length === 0}
    <Esqueleto
      variante={definicao.modo === 'lista' ? 'lista' : 'grade'}
      rotulo={t(dicio, 'carregando')}
      quantidade={6}
    />
  {:else if erro}
    <Falha
      mensagem={erro}
      offline={offline}
      aoTentarDeNovo={() => {
        if (definicao.kind !== null) void carregarPrimeira(definicao.kind, ordenacaoEfetiva);
      }}
    />
  {:else if itens.length === 0}
    {#if exigeLoginLista || colecaoSync.exigeLogin}
      <article class="convite" aria-labelledby="library-convite-lista">
        <p class="convite-chamada">{t(dicio, 'so-com-sessao')}</p>
        <div class="convite-corpo">
          <h2 id="library-convite-lista" class="convite-titulo">{t(dicio, 'entre-sincronizar')}</h2>
          <p class="convite-texto">
            {t(dicio, 'biblioteca.convite.colecao')}
          </p>
          <a class="convite-acao" href="#/auth">{t(dicio, 'entrar-tidal')}</a>
        </div>
      </article>
    {:else if colecaoSync.estado === 'falha'}
      <Falha
        mensagem={colecaoSync.erro ?? t(dicio, 'biblioteca.sinc.falha')}
        offline={colecaoSync.offline}
        aoTentarDeNovo={() => void sincronizar()}
      />
    {:else}
      <Vazio
        titulo={t(dicio, 'nada-por-aqui')}
        corpo={t(dicio, 'biblioteca.vazia.corpo')}
      />
    {/if}
  {:else}
    {#if salvos.erro}
      <p class="erro" role="alert">{salvos.erro}</p>
    {/if}
    {#if erroFila}
      <p class="erro" role="alert">{erroFila}</p>
    {/if}

    {#if definicao.modo === 'lista'}
      <CabecalhoColunas album={false} favorito menu />
      <div class="lista-faixas">
        {#each itens as faixa, indice (faixa.id)}
          <div
            class="arrastavel"
            role="group"
            aria-label={rotuloDeTitulo(faixa.id, faixa.title)}
            draggable="true"
            ondragstart={(evento) => aoArrastarFaixa(evento, faixa.id)}
          >
            <LinhaFaixa
              id={faixa.id}
              titulo={rotuloDeTitulo(faixa.id, faixa.title)}
              numero={indice + 1}
              artista={faixa.subtitle}
              imagemId={faixa.imageId}
              images={MOLDE_DE_CAPA_LOCAL}
              duracaoMs={faixa.durationMs}
              artistaId={faixa.artistId}
              explicito={faixa.explicit}
              colunas
              mostrarAlbum={false}
              favorita={salvos.estado('track', faixa.id, faixa.saved)}
              aoFavoritar={(id) => void salvos.alternar('track', id, faixa.saved)}
              aoAbrirMenu={abrirMenu}
              tocando={tocador.faixaId === faixa.id && tocador.tocando}
              selecionada={selecionada === faixa.id}
              aoSelecionar={(id) => {
                selecionada = id;
              }}
              aoTocar={() => void tocarFaixa(indice)}
            />
          </div>
        {/each}
      </div>

      {#if menu !== null}
        {@const aberto = menu}
        <MenuContexto
          rotulo={t(dicio, 'biblioteca.acoes.faixa', { titulo: rotuloDeTitulo(aberto.faixa.id, aberto.faixa.title) })}
          titulo={rotuloDeTitulo(aberto.faixa.id, aberto.faixa.title)}
          subtitulo={aberto.faixa.subtitle}
          itens={[
            ...entradasDoMenuFaixa(aberto.faixa),
            ...entradasSalvarFaixa(salvarIds.has(chaveSalvar('tracks', aberto.faixa.id)), dicio),
          ]}
          x={aberto.x}
          y={aberto.y}
          aoAcionar={acionarMenu}
          aoFechar={() => {
            menu = null;
          }}
        />
      {/if}
    {:else}
      <div class="grade">
        {#each itens as item (item.id)}
          <div
            class="arrastavel"
            role="group"
            aria-label={rotuloDeTitulo(item.id, item.title)}
            draggable={item.type === 'playlist'}
            ondragstart={(evento) => {
              if (item.type === 'playlist') aoArrastarPlaylist(evento, item.id);
            }}
          >
            <Cartao
              titulo={rotuloDeTitulo(item.id, item.title)}
              subtitulo={item.type === 'album' ? subtituloDoAlbum(item) : item.subtitle}
              imagemId={item.imageId}
              images={MOLDE_DE_CAPA_LOCAL}
              tipo={item.type}
              artistaId={item.artistId}
              explicito={item.explicit}
              aoAbrir={() => abrirItem(item)}
              aoAbrirArtista={item.artistId
                ? () => {
                    location.hash = `#/detail/${encodeURIComponent(item.artistId!)}?tipo=artist`;
                  }
                : null}
            />
          </div>
        {/each}
      </div>
    {/if}

    {#if temMais}
      <div class="mais">
        <Botao desabilitado={carregandoMais} aoClicar={() => void carregarMais()}>
          {carregandoMais ? t(dicio, 'carregando') : t(dicio, 'carregar-mais')}
        </Botao>
      </div>
    {/if}
  {/if}
  </div>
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

  .cabecalho-colecao {
    display: block flex;
    flex-wrap: wrap;
    align-items: end;
    justify-content: space-between;
    gap: var(--tl-space-md) var(--tl-space-lg);
    min-inline-size: 0;
  }

  .titulos {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .titulo-colecao,
  .titulo-grupo {
    font-size: var(--tl-type-heading-size);
    font-weight: var(--tl-type-heading-weight);
    line-height: var(--tl-type-heading-line-height);
    letter-spacing: var(--tl-type-heading-tracking);
    text-wrap: balance;
  }

  .titulo-colecao:focus-visible {
    outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
    outline-offset: var(--tl-size-focus-offset);
    border-radius: var(--tl-radius-sm);
  }

  .total {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }

  .acoes {
    display: block flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--tl-space-sm);
    margin-inline-start: auto;
  }

  .botao-ordem {
    display: inline grid;
    place-items: center;
    inline-size: var(--tl-size-control-height-desktop);
    block-size: var(--tl-size-control-height-desktop);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);

    &:hover,
    &[aria-expanded='true'] {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .grupo {
    display: block grid;
    gap: var(--tl-space-md);
    min-inline-size: 0;
  }

  .erro {
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
  }

  .sincronizacao {
    display: block flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
    padding-block: var(--tl-space-md);
    padding-inline: var(--tl-space-lg);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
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

  .painel {
    container: painel-colecao / inline-size;
    display: block grid;
    gap: var(--tl-space-lg);
    min-inline-size: 0;
  }

  .grade {
    display: block grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(var(--tl-space-xxxl) * 4), 1fr));
    gap: var(--tl-space-md);
    inline-size: 100%;
    min-inline-size: 0;

    @container painel-colecao (width <= 30rem) { /* token-pendente: limiar da grade estreita, pedir token ao talune-design */
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: var(--tl-space-sm);
    }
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
    text-decoration: underline;
    text-underline-offset: var(--tl-space-xxs);

    &:hover {
      color: var(--tl-color-accent-bright);
    }

    &:focus-visible {
      color: var(--tl-color-accent-bright);
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .lista-faixas {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .linha-baixado {
    display: block grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .mais {
    display: block flex;
    justify-content: center;
    padding-block-start: var(--tl-space-sm);
  }

  @media (prefers-reduced-motion: no-preference) {
    .botao-ordem {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }

  @media (pointer: coarse) {
    .botao-ordem {
      inline-size: var(--tl-size-control-height-mobile);
      block-size: var(--tl-size-control-height-mobile);
    }

    .convite-acao {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }

  .nova-playlist {
    display: block flex;
    align-items: end;
    gap: var(--tl-space-md);
    padding-block: var(--tl-space-md);
    padding-inline: var(--tl-space-page);
  }

  .nova-playlist input {
    display: block flow;
    margin-block-start: var(--tl-space-xs);
    padding-block: var(--tl-space-sm);
    padding-inline: var(--tl-space-md);
  }

  .chip-offline {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xs);
    inline-size: fit-content;
    margin: 0;
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-size-micro);
  }

  .offline-vazio {
    margin: 0;
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-size-micro);
  }

  .arrastavel {
    display: block flow;
    min-inline-size: 0;
  }

  .painel-salvar {
    display: block grid;
    gap: var(--tl-space-md);
    min-inline-size: 0;
  }

  .salvar-lista {
    display: block grid;
    gap: var(--tl-space-xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .salvar-linha {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
  }

  .salvar-kind {
    flex: none;
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-size-micro);
  }

  .salvar-id {
    flex: 1 1 auto;
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
  }

  .salvar-videos {
    display: block grid;
    grid-template-columns: repeat(auto-fill, minmax(var(--tl-size-rail-collapsed), 1fr));
    gap: var(--tl-space-md);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .salvar-video {
    display: block grid;
    gap: var(--tl-space-xs);
    align-content: end;
    padding: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
    aspect-ratio: 16 / 9;
  }

  .salvar-video-id {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-size-micro);
  }
</style>
