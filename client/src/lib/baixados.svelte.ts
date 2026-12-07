import { downloadsList, downloadsRemove } from './ipc/commands';
import { codigoDoErro, engineIndisponivel, mensagemDoErro } from './ipc/falha';
import type { DownloadsRemoveResult, LibraryItem, LibraryPage } from './ipc/types';

// Ponto único dos baixados offline: lista real do dispatch e remoção por
// track_id numérico, com o mesmo vocabulário de erro e login das coleções.
export function idBaixadoParaRemocao(id: string): number | null {
  const trackId = Number(id);
  if (!Number.isSafeInteger(trackId) || trackId <= 0) return null;
  return trackId;
}

interface DependenciasBaixados {
  listar: () => Promise<LibraryPage>;
  remover: (trackId: number) => Promise<DownloadsRemoveResult>;
}

export class Baixados {
  itens = $state<LibraryItem[]>([]);
  total = $state(0);
  carregando = $state(false);
  erro = $state<string | null>(null);
  offline = $state(false);
  exigeLogin = $state(false);
  removendo = $state<string | null>(null);

  #pedido = 0;

  constructor(private readonly deps: DependenciasBaixados) {}

  async carregar(manter = false): Promise<void> {
    const pedido = ++this.#pedido;
    this.carregando = true;
    this.erro = null;
    this.offline = false;
    if (!manter) {
      this.itens = [];
      this.total = 0;
      this.exigeLogin = false;
    }
    try {
      const pagina = await this.deps.listar();
      if (pedido !== this.#pedido) return;
      this.itens = pagina.items;
      this.total = pagina.total;
      this.exigeLogin = false;
    } catch (falha) {
      if (pedido !== this.#pedido) return;
      if (manter && this.itens.length > 0) return;
      if (codigoDoErro(falha) === 'unauthorized') {
        this.exigeLogin = true;
        this.erro = null;
        this.offline = false;
      } else {
        this.erro = mensagemDoErro(falha, 'A biblioteca não respondeu à consulta.');
        this.offline = engineIndisponivel(falha, this.erro);
      }
    } finally {
      if (pedido === this.#pedido) this.carregando = false;
    }
  }

  async remover(id: string): Promise<boolean> {
    const trackId = idBaixadoParaRemocao(id);
    if (trackId === null || this.removendo !== null) return false;
    this.removendo = id;
    try {
      const resultado = await this.deps.remover(trackId);
      if (!resultado.removed) return false;
      this.itens = this.itens.filter((faixa) => faixa.id !== id);
      this.total = Math.max(0, this.total - 1);
      return true;
    } catch (falha) {
      this.erro = mensagemDoErro(falha, 'Não foi possível remover o download.');
      this.offline = engineIndisponivel(falha, this.erro);
      return false;
    } finally {
      if (this.removendo === id) this.removendo = null;
    }
  }

  reiniciar(): void {
    this.#pedido += 1;
    this.itens = [];
    this.total = 0;
    this.carregando = false;
    this.erro = null;
    this.offline = false;
    this.exigeLogin = false;
    this.removendo = null;
  }
}

export const baixados = new Baixados({ listar: downloadsList, remover: downloadsRemove });
