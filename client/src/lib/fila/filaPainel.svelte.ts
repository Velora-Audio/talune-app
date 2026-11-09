import type { CatalogImageTemplate, QueueStatus, QueueView, TrackRef } from '../ipc/types';

export interface ItemFila {
  id: string;
  titulo: string | null;
  artista: string | null;
  album: string | null;
  albumId: string | null;
  imagemId: string | null;
  images: CatalogImageTemplate | null;
  duracaoMs: number | null;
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
  tocarLista: (ids: string[], index: number) => Promise<QueueStatus>;
  definirFila: (ids: string[], index: number) => Promise<QueueStatus>;
  assinarFila: (handler: () => void) => Promise<() => void>;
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

export function rotuloContagem(total: number): string {
  return total === 1 ? '1 faixa' : `${total} faixas`;
}

export function descricaoLimpeza(total: number): string {
  return `Isto remove ${rotuloContagem(total)} da fila. A reprodução para.`;
}

export function rotuloOrigem(origem: OrigemFila | null): string | null {
  if (origem === null) return null;
  const rotulo = origem.kind === null ? null : (ROTULOS_ORIGEM[origem.kind] ?? origem.kind);
  const titulo = origem.titulo;
  if (rotulo !== null && titulo !== null) return `${rotulo} · ${titulo}`;
  return rotulo ?? titulo;
}

export function tituloDoItem(item: ItemFila): string {
  return item.titulo ?? `Faixa ${item.id}`;
}

function texto(valor: string | null | undefined): string | null {
  const limpo = valor?.trim() ?? '';
  return limpo.length > 0 ? limpo : null;
}

function projetar(id: string, ref: TrackRef): ItemFila {
  return {
    id,
    titulo: texto(ref.title),
    artista: texto(ref.artist),
    album: texto(ref.album),
    albumId: texto(ref.albumId ?? null),
    imagemId: texto(ref.imageId),
    images: ref.images ?? null,
    duracaoMs: typeof ref.durationMs === 'number' ? ref.durationMs : null,
  };
}

function itemVazio(id: string): ItemFila {
  return {
    id,
    titulo: null,
    artista: null,
    album: null,
    albumId: null,
    imagemId: null,
    images: null,
    duracaoMs: null,
  };
}

function mensagem(erro: unknown): string {
  if (erro !== null && typeof erro === 'object' && 'message' in erro) {
    const texto = erro.message;
    if (typeof texto === 'string' && texto.length > 0) return texto;
  }
  return 'erro no engine';
}

export class FilaPainel {
  aberta = $state(filaAbertaGravada());
  carregando = $state(false);
  ocupada = $state(false);
  confirmandoLimpeza = $state(false);
  erro = $state<string | null>(null);
  indice = $state(0);
  itens = $state.raw<ItemFila[]>([]);
  origem = $state.raw<OrigemFila | null>(null);

  #versao = 0;
  #geracaoEventos = 0;
  #pararEventos: (() => void) | null = null;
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
    this.itens = [];
    this.indice = 0;
    this.origem = null;
    this.#versao += 1;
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
      if (versao === this.#versao && this.aberta) this.erro = mensagem(erro);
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
      this.erro = mensagem(erro);
    } finally {
      this.ocupada = false;
    }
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
      await this.carregar();
    } catch (erro) {
      this.erro = mensagem(erro);
    } finally {
      this.ocupada = false;
    }
  }

  async #ativar(): Promise<void> {
    this.erro = null;
    this.#assinarEventos();
    await this.carregar();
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
  }

  #desassinarEventos(): void {
    this.#geracaoEventos += 1;
    this.#pararEventos?.();
    this.#pararEventos = null;
  }
}
