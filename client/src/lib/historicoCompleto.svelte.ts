import { libraryHistory } from './ipc/commands';
import { codigoDoErro, engineIndisponivel, mensagemDoErro } from './ipc/falha';
import type { LibraryHistoryEntry, LibraryHistoryPage, LibraryHistoryParams } from './ipc/types';

export const LIMITE_PAGINA_HISTORICO = 50;

const MENSAGEM_PADRAO = 'Não foi possível carregar o histórico.';

interface DependenciasHistorico {
  listar: (params?: LibraryHistoryParams) => Promise<LibraryHistoryPage>;
}

export class HistoricoCompleto {
  entradas = $state.raw<LibraryHistoryEntry[]>([]);
  cursor = $state<string | null>(null);
  carregando = $state(false);
  carregandoMais = $state(false);
  erro = $state<string | null>(null);
  erroMais = $state<string | null>(null);
  offline = $state(false);
  codigo = $state<string | null>(null);
  temMais = $derived(this.cursor !== null);

  #pedido = 0;

  constructor(private readonly deps: DependenciasHistorico) {}

  async carregarPrimeira(): Promise<void> {
    const pedido = ++this.#pedido;
    this.carregando = true;
    this.carregandoMais = false;
    this.erro = null;
    this.erroMais = null;
    this.offline = false;
    this.codigo = null;
    this.entradas = [];
    this.cursor = null;
    try {
      const pagina = await this.deps.listar({ limit: LIMITE_PAGINA_HISTORICO });
      if (pedido !== this.#pedido) return;
      this.entradas = pagina.items;
      this.cursor = pagina.nextCursor ?? null;
    } catch (falha) {
      if (pedido !== this.#pedido) return;
      this.erro = mensagemDoErro(falha, MENSAGEM_PADRAO);
      this.offline = engineIndisponivel(falha, this.erro);
      this.codigo = codigoDoErro(falha);
    } finally {
      if (pedido === this.#pedido) this.carregando = false;
    }
  }

  async carregarMais(): Promise<void> {
    const cursor = this.cursor;
    if (cursor === null || this.carregando || this.carregandoMais) return;
    const pedido = this.#pedido;
    this.carregandoMais = true;
    this.erroMais = null;
    try {
      const pagina = await this.deps.listar({ limit: LIMITE_PAGINA_HISTORICO, cursor });
      if (pedido !== this.#pedido) return;
      const vistas = new Set(this.entradas.map((entrada) => entrada.playId));
      this.entradas = [
        ...this.entradas,
        ...pagina.items.filter((entrada) => !vistas.has(entrada.playId)),
      ];
      this.cursor = pagina.nextCursor ?? null;
    } catch (falha) {
      if (pedido !== this.#pedido) return;
      this.erroMais = mensagemDoErro(falha, MENSAGEM_PADRAO);
    } finally {
      if (pedido === this.#pedido) this.carregandoMais = false;
    }
  }
}

export const historicoCompleto = new HistoricoCompleto({ listar: libraryHistory });
