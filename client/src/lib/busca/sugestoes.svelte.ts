import { catalogSuggest } from '../ipc/commands';
import type { CatalogSuggestion } from '../ipc/types';

// Ponto único das sugestões do campo de busca: debounce curto para não
// martelar o shell a cada tecla, termo mínimo para não sugerir com uma
// letra só, e rota direta para o detalhe do item escolhido.
export const ATRASO_SUGESTOES_MS = 200;
export const MINIMO_SUGESTAO = 2;

export function rotaDaSugestao(sugestao: CatalogSuggestion): string {
  return `/detail/${encodeURIComponent(sugestao.id)}?tipo=${encodeURIComponent(sugestao.kind)}`;
}

export class Sugestoes {
  itens = $state<CatalogSuggestion[]>([]);
  carregando = $state(false);

  #temporizador: ReturnType<typeof setTimeout> | null = null;
  #pedido = 0;

  procurar(termo: string): void {
    this.cancelar();
    const limpo = termo.trim();
    if (limpo.length < MINIMO_SUGESTAO) {
      this.itens = [];
      this.carregando = false;
      return;
    }
    this.carregando = true;
    const pedido = ++this.#pedido;
    this.#temporizador = setTimeout(() => {
      this.#temporizador = null;
      void catalogSuggest(limpo)
        .then((itens) => {
          if (pedido === this.#pedido) this.itens = itens;
        })
        .catch(() => {
          if (pedido === this.#pedido) this.itens = [];
        })
        .finally(() => {
          if (pedido === this.#pedido) this.carregando = false;
        });
    }, ATRASO_SUGESTOES_MS);
  }

  cancelar(): void {
    if (this.#temporizador !== null) {
      clearTimeout(this.#temporizador);
      this.#temporizador = null;
    }
    this.#pedido += 1;
  }

  limpar(): void {
    this.cancelar();
    this.itens = [];
    this.carregando = false;
  }
}

export const sugestoes = new Sugestoes();
