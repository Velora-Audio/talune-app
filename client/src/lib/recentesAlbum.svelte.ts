import { libraryRecentAlbums } from './ipc/commands';
import { codigoDoErro, engineIndisponivel, mensagemDoErro } from './ipc/falha';
import type {
  LibraryRecentAlbumEntry,
  LibraryRecentAlbumsPage,
  LibraryRecentAlbumsParams,
} from './ipc/types';

const LIMITE_GRADE = 50;
const LIMITE_BUSCA = 100;

interface DependenciasRecentesAlbum {
  listar: (params?: LibraryRecentAlbumsParams) => Promise<LibraryRecentAlbumsPage>;
}

export class RecentesAlbum {
  entradas = $state.raw<LibraryRecentAlbumEntry[]>([]);
  total = $state(0);
  carregando = $state(false);
  carregandoMais = $state(false);
  erro = $state<string | null>(null);
  offline = $state(false);
  codigo = $state<string | null>(null);
  temMais = $derived(this.entradas.length < this.total);

  #pedido = 0;

  constructor(private readonly deps: DependenciasRecentesAlbum) {}

  async carregarPrimeira(manter = false): Promise<void> {
    const pedido = ++this.#pedido;
    this.carregando = true;
    this.carregandoMais = false;
    this.erro = null;
    this.offline = false;
    this.codigo = null;
    if (!manter) {
      this.entradas = [];
      this.total = 0;
    }
    try {
      const pagina = await this.deps.listar({ limit: LIMITE_GRADE, offset: 0 });
      if (pedido !== this.#pedido) return;
      this.entradas = pagina.items;
      this.total = pagina.total;
    } catch (falha) {
      if (pedido !== this.#pedido) return;
      if (manter && this.entradas.length > 0) return;
      this.erro = mensagemDoErro(falha, 'A biblioteca não respondeu à consulta.');
      this.offline = engineIndisponivel(falha, this.erro);
      this.codigo = codigoDoErro(falha);
    } finally {
      if (pedido === this.#pedido) this.carregando = false;
    }
  }

  async carregarMais(): Promise<void> {
    if (this.carregando || this.carregandoMais || !this.temMais) return;
    const pedido = this.#pedido;
    this.carregandoMais = true;
    this.erro = null;
    this.offline = false;
    this.codigo = null;
    try {
      const pagina = await this.deps.listar({
        limit: LIMITE_GRADE,
        offset: this.entradas.length,
      });
      if (pedido !== this.#pedido) return;
      this.entradas = [...this.entradas, ...pagina.items];
      this.total = pagina.total;
    } catch (falha) {
      if (pedido !== this.#pedido) return;
      this.erro = mensagemDoErro(falha, 'A biblioteca não respondeu à consulta.');
      this.offline = engineIndisponivel(falha, this.erro);
      this.codigo = codigoDoErro(falha);
    } finally {
      if (pedido === this.#pedido) this.carregandoMais = false;
    }
  }

  async buscarEntrada(albumId: string): Promise<LibraryRecentAlbumEntry | null> {
    const guardada = this.entradas.find((entrada) => entrada.album.id === albumId);
    if (guardada !== undefined) return guardada;

    let offset = 0;
    while (true) {
      const pagina = await this.deps.listar({ limit: LIMITE_BUSCA, offset });
      const entrada = pagina.items.find((candidata) => candidata.album.id === albumId);
      if (entrada !== undefined) return entrada;
      offset += pagina.items.length;
      if (pagina.items.length === 0 || offset >= pagina.total) return null;
    }
  }
}

export const recentesAlbum = new RecentesAlbum({ listar: libraryRecentAlbums });
