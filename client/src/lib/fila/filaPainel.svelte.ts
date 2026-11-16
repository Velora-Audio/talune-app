import type {
  CatalogImageTemplate,
  LibraryHistoryEntry,
  LibraryHistoryPage,
  LibraryHistoryParams,
  QueueSource,
  QueueStatus,
  QueueView,
  TrackRef,
} from '../ipc/types';
import { MOLDE_DE_CAPA_LOCAL } from '../ipc/capas';
import { moverNasProximas, removerDaFila, type PlanoDeFila } from './reordenarFila';
import type { Dicionario } from '../i18n/dicionario';
import { t } from '../i18n/dicionario';
import { ptBR } from '../i18n/pt-BR';

export interface ItemFila {
  id: string;
  titulo: string | null;
  artista: string | null;
  artistaId: string | null;
  album: string | null;
  albumId: string | null;
  imagemId: string | null;
  images: CatalogImageTemplate | null;
  duracaoMs: number | null;
}

export interface EntradaFila {
  item: ItemFila;
  indice: number;
  chave: string;
  playId?: number;
}

export interface OrigemFila {
  kind: string | null;
  titulo: string | null;
  itemType: string | null;
  itemId: string | null;
}

export interface DependenciasFila {
  fila: () => Promise<QueueView>;
  faixa: (id: string) => Promise<TrackRef>;
  historico: (params?: LibraryHistoryParams) => Promise<LibraryHistoryPage>;
  tocarLista: (ids: string[], index: number) => Promise<QueueStatus>;
  tocarFaixa: (id: string) => Promise<QueueStatus>;
  definirFila: (ids: string[], index: number, origem?: QueueSource | null) => Promise<QueueStatus>;
  assinarFila: (handler: () => void) => Promise<() => void>;
  assinarHistorico: (handler: () => void) => Promise<() => void>;
  dicio?: Dicionario | null;
}

const CHAVE_ARMAZEM = 'talune.fila-aberta';

function armazem(): Storage | null {
  try {
    return globalThis.localStorage ?? null;
  } catch {
    return null;
  }
}

export function filaAbertaGravada(): boolean {
  try {
    return armazem()?.getItem(CHAVE_ARMAZEM) === 'true';
  } catch {
    return false;
  }
}

export function gravarFilaAberta(aberta: boolean): void {
  try {
    armazem()?.setItem(CHAVE_ARMAZEM, aberta ? 'true' : 'false');
  } catch {
    return;
  }
}

const ROTULOS_ORIGEM: Record<string, string> = {
  album: 'Álbum',
  artist: 'Artista',
  playlist: 'Playlist',
  library: 'Biblioteca',
  search: 'Busca',
  section: 'Seção',
};

const CHAVE_ORIGEM: Record<string, string> = {
  album: 'player.origem.album',
  artist: 'player.origem.artista',
  playlist: 'player.origem.playlist',
  library: 'player.origem.biblioteca',
  search: 'player.origem.busca',
  section: 'player.origem.secao',
};

export function rotuloContagem(total: number, dicio?: Dicionario | null): string {
  const base = dicio ?? ptBR;
  return total === 1
    ? t(base, 'player.contagem.uma')
    : t(base, 'player.contagem.outras', { n: total });
}

export function descricaoLimpeza(total: number, dicio?: Dicionario | null): string {
  const base = dicio ?? ptBR;
  return t(base, 'player.fila.limpar-desc', {
    contagem: total === 1 ? t(base, 'player.contagem.uma') : t(base, 'player.contagem.outras', { n: total }),
  });
}

export function rotuloMovimento(
  titulo: string,
  posicao: number,
  total: number,
  dicio?: Dicionario | null,
): string {
  return t(dicio ?? ptBR, 'player.fila.movida', { titulo, posicao, total });
}

export function rotuloRemocao(titulo: string, dicio?: Dicionario | null): string {
  return t(dicio ?? ptBR, 'player.fila.removida', { titulo });
}

export function rotuloOrigem(
  origem: OrigemFila | null,
  dicio?: Dicionario | null,
): string | null {
  if (origem === null) return null;
  if (dicio) {
    const chave = origem.kind === null ? null : CHAVE_ORIGEM[origem.kind];
    const rotulo = chave ? t(dicio, chave) : (origem.kind ?? null);
    const titulo =
      origem.kind === 'library'
        ? t(dicio, 'player.origem.musicas')
        : origem.kind === 'search'
          ? t(dicio, 'player.origem.busca')
          : origem.titulo;
    if (rotulo !== null && titulo !== null) return `${rotulo} · ${titulo}`;
    return rotulo ?? titulo;
  }
  const rotulo = origem.kind === null ? null : (ROTULOS_ORIGEM[origem.kind] ?? origem.kind);
  const titulo = origem.titulo;
  if (rotulo !== null && titulo !== null) return `${rotulo} · ${titulo}`;
  return rotulo ?? titulo;
}

export function tituloDoItem(item: ItemFila, dicio?: Dicionario | null): string {
  return item.titulo ?? t(dicio ?? ptBR, 'player.fila.faixa-padrao', { id: item.id });
}

function texto(valor: string | null | undefined): string | null {
  const limpo = valor?.trim() ?? '';
  return limpo.length > 0 ? limpo : null;
}

function entradasDe(itens: readonly ItemFila[]): EntradaFila[] {
  const ocorrencias = new Map<string, number>();
  return itens.map((item, indice) => {
    const ocorrencia = ocorrencias.get(item.id) ?? 0;
    ocorrencias.set(item.id, ocorrencia + 1);
    return { item, indice, chave: `${item.id}#${ocorrencia}` };
  });
}

function projetar(id: string, ref: TrackRef): ItemFila {
  return {
    id,
    titulo: texto(ref.title),
    artista: texto(ref.artist),
    artistaId: texto(ref.artistId ?? null),
    album: texto(ref.album),
    albumId: texto(ref.albumId ?? null),
    imagemId: texto(ref.imageId),
    images: ref.images ?? null,
    duracaoMs: typeof ref.durationMs === 'number' ? ref.durationMs : null,
  };
}

function entradaDaExecucao(execucao: LibraryHistoryEntry): EntradaFila {
  return {
    item: {
      id: execucao.trackId,
      titulo: texto(execucao.title),
      artista: texto(execucao.artist),
      artistaId: null,
      album: texto(execucao.album),
      albumId: texto(execucao.albumId),
      imagemId: texto(execucao.imageId),
      images: MOLDE_DE_CAPA_LOCAL,
      duracaoMs: execucao.durationMs,
    },
    indice: -1,
    chave: `execucao:${execucao.playId}`,
    playId: execucao.playId,
  };
}

function itemVazio(id: string): ItemFila {
  return {
    id,
    titulo: null,
    artista: null,
    artistaId: null,
    album: null,
    albumId: null,
    imagemId: null,
    images: null,
    duracaoMs: null,
  };
}

function mensagem(erro: unknown, dicio?: Dicionario | null): string {
  if (erro !== null && typeof erro === 'object' && 'message' in erro) {
    const texto = erro.message;
    if (typeof texto === 'string' && texto.length > 0) return texto;
  }
  return t(dicio ?? ptBR, 'player.erro-engine');
}

export class FilaPainel {
  aberta = $state(filaAbertaGravada());
  carregando = $state(false);
  ocupada = $state(false);
  confirmandoLimpeza = $state(false);
  erro = $state<string | null>(null);
  aguardandoPosicionamento = $state(false);
  aviso = $state('');
  indice = $state(0);
  itens = $state.raw<ItemFila[]>([]);
  execucoes = $state.raw<LibraryHistoryEntry[]>([]);
  historicoCarregando = $state(false);
  historicoCarregandoMais = $state(false);
  historicoTemMais = $state(false);
  erroHistorico = $state<string | null>(null);
  origem = $state.raw<OrigemFila | null>(null);
  entradas = $derived(entradasDe(this.itens));
  historico = $derived(this.execucoes.map(entradaDaExecucao));
  atual = $derived(this.entradas[this.indice] ?? null);
  proximas = $derived(this.entradas.slice(this.indice + 1));

  #fonte: QueueSource | null = null;
  #versao = 0;
  #versaoHistorico = 0;
  #cursorHistorico: string | null = null;
  #geracaoEventos = 0;
  #pararEventos: (() => void) | null = null;
  #pararHistorico: (() => void) | null = null;
  #cache = new Map<string, ItemFila>();

  constructor(private readonly deps: DependenciasFila) {}

  async abrir(): Promise<void> {
    if (this.aberta) return;
    this.aberta = true;
    gravarFilaAberta(true);
    await this.#ativar();
  }

  async iniciar(): Promise<void> {
    if (!this.aberta || this.#pararEventos !== null || this.carregando) return;
    await this.#ativar();
  }

  fechar(): void {
    if (!this.aberta) return;
    this.aberta = false;
    gravarFilaAberta(false);
    this.confirmandoLimpeza = false;
    this.carregando = false;
    this.aguardandoPosicionamento = false;
    this.itens = [];
    this.execucoes = [];
    this.historicoCarregando = false;
    this.historicoCarregandoMais = false;
    this.historicoTemMais = false;
    this.erroHistorico = null;
    this.indice = 0;
    this.origem = null;
    this.#cursorHistorico = null;
    this.#versao += 1;
    this.#versaoHistorico += 1;
    this.#desassinarEventos();
  }

  alternar(): void {
    if (this.aberta) this.fechar();
    else void this.abrir();
  }

  async carregar(): Promise<void> {
    if (!this.aberta) return;
    const versao = ++this.#versao;
    this.carregando = true;
    this.erro = null;
    try {
      const fila = await this.deps.fila();
      if (versao !== this.#versao || !this.aberta) return;
      this.indice = fila.index;
      this.#fonte = fila.source;
      this.origem = {
        kind: texto(fila.sourceKind),
        titulo: texto(fila.sourceTitle),
        itemType: texto(fila.sourceItemType),
        itemId: texto(fila.sourceItemId),
      };
      const itens = await Promise.all(fila.trackIds.map((id) => this.#item(id)));
      if (versao !== this.#versao || !this.aberta) return;
      this.itens = itens;
    } catch (erro) {
      if (versao === this.#versao && this.aberta) this.erro = mensagem(erro, this.deps.dicio);
    } finally {
      if (versao === this.#versao) this.carregando = false;
    }
  }

  async tocar(indice: number): Promise<void> {
    if (this.ocupada) return;
    if (indice < 0 || indice >= this.itens.length) return;
    this.ocupada = true;
    this.erro = null;
    try {
      await this.deps.tocarLista(
        this.itens.map((item) => item.id),
        indice,
      );
      await this.carregar();
    } catch (erro) {
      this.erro = mensagem(erro, this.deps.dicio);
    } finally {
      this.ocupada = false;
    }
  }

  async tocarHistorico(playId: number): Promise<void> {
    if (this.ocupada) return;
    const execucao = this.execucoes.find((candidata) => candidata.playId === playId);
    if (execucao === undefined) return;
    this.ocupada = true;
    this.erro = null;
    try {
      await this.deps.tocarFaixa(execucao.trackId);
      await this.carregar();
    } catch (erro) {
      this.erro = mensagem(erro, this.deps.dicio);
    } finally {
      this.ocupada = false;
    }
  }

  async recarregarHistorico(): Promise<void> {
    await this.#buscarHistorico(null, false);
  }

  async carregarMaisHistorico(): Promise<boolean> {
    const cursor = this.#cursorHistorico;
    if (
      !this.aberta ||
      !this.historicoTemMais ||
      this.historicoCarregando ||
      this.historicoCarregandoMais ||
      cursor === null
    ) {
      return false;
    }
    await this.#buscarHistorico(cursor, true);
    return this.erroHistorico === null;
  }

  confirmarPosicionamento(): void {
    this.aguardandoPosicionamento = false;
  }

  async mover(de: number, para: number): Promise<boolean> {
    const item = this.itens[de];
    const plano = moverNasProximas(
      this.itens.map((candidato) => candidato.id),
      this.indice,
      de,
      para,
    );
    if (item === undefined || plano === null) return false;
    const proximas = this.itens.length - this.indice - 1;
    return this.#reenviar(plano, rotuloMovimento(tituloDoItem(item, this.deps.dicio), para - this.indice, proximas, this.deps.dicio));
  }

  async remover(indice: number): Promise<boolean> {
    const item = this.itens[indice];
    const plano = removerDaFila(
      this.itens.map((candidato) => candidato.id),
      this.indice,
      indice,
    );
    if (item === undefined || plano === null) return false;
    return this.#reenviar(plano, rotuloRemocao(tituloDoItem(item, this.deps.dicio), this.deps.dicio));
  }

  pedirLimpeza(): void {
    if (this.ocupada || this.itens.length === 0) return;
    this.confirmandoLimpeza = true;
  }

  cancelarLimpeza(): void {
    this.confirmandoLimpeza = false;
  }

  async limpar(): Promise<void> {
    if (this.ocupada) return;
    this.ocupada = true;
    this.erro = null;
    try {
      await this.deps.definirFila([], 0);
      this.confirmandoLimpeza = false;
      this.fechar();
    } catch (erro) {
      this.erro = mensagem(erro, this.deps.dicio);
    } finally {
      this.ocupada = false;
    }
  }

  async #reenviar(plano: PlanoDeFila, aviso: string): Promise<boolean> {
    if (this.ocupada) return false;
    this.ocupada = true;
    this.erro = null;
    this.aviso = '';
    try {
      await this.deps.definirFila(plano.ids, plano.indice, this.#fonte);
      await this.carregar();
      if (this.erro !== null) return false;
      this.aviso = aviso;
      return true;
    } catch (erro) {
      this.erro = mensagem(erro, this.deps.dicio);
      return false;
    } finally {
      this.ocupada = false;
    }
  }

  async #ativar(): Promise<void> {
    this.erro = null;
    this.aguardandoPosicionamento = true;
    this.#assinarEventos();
    await Promise.all([this.carregar(), this.recarregarHistorico()]);
  }

  async #buscarHistorico(cursor: string | null, acrescentar: boolean): Promise<void> {
    if (!this.aberta) return;
    const versao = ++this.#versaoHistorico;
    if (acrescentar) this.historicoCarregandoMais = true;
    else this.historicoCarregando = true;
    this.erroHistorico = null;
    try {
      const pagina = await this.deps.historico({ limit: 50, cursor });
      if (versao !== this.#versaoHistorico || !this.aberta) return;
      const novas = [...pagina.items].reverse();
      this.execucoes = acrescentar ? [...novas, ...this.execucoes] : novas;
      this.#cursorHistorico = pagina.nextCursor ?? null;
      this.historicoTemMais = this.#cursorHistorico !== null;
    } catch (erro) {
      if (versao === this.#versaoHistorico && this.aberta) {
        this.erroHistorico = mensagem(erro, this.deps.dicio);
      }
    } finally {
      if (versao === this.#versaoHistorico) {
        this.historicoCarregando = false;
        this.historicoCarregandoMais = false;
      }
    }
  }

  async #item(id: string): Promise<ItemFila> {
    const guardado = this.#cache.get(id);
    if (guardado !== undefined) return guardado;
    try {
      const item = projetar(id, await this.deps.faixa(id));
      this.#cache.set(id, item);
      return item;
    } catch {
      return itemVazio(id);
    }
  }

  #assinarEventos(): void {
    if (this.#pararEventos !== null || this.#pararHistorico !== null) return;
    const geracao = ++this.#geracaoEventos;
    this.deps
      .assinarFila(() => {
        if (this.aberta) void this.carregar();
      })
      .then((parar) => {
        if (this.aberta && geracao === this.#geracaoEventos) this.#pararEventos = parar;
        else parar();
      })
      .catch(() => undefined);
    this.deps
      .assinarHistorico(() => {
        if (this.aberta) void this.recarregarHistorico();
      })
      .then((parar) => {
        if (this.aberta && geracao === this.#geracaoEventos) this.#pararHistorico = parar;
        else parar();
      })
      .catch(() => undefined);
  }

  #desassinarEventos(): void {
    this.#geracaoEventos += 1;
    this.#pararEventos?.();
    this.#pararEventos = null;
    this.#pararHistorico?.();
    this.#pararHistorico = null;
  }
}
