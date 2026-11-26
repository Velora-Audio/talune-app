import { libraryRecents, onLibraryRecentsChanged } from './ipc/commands';
import { itensTocadosRecentemente, type ItemRecente } from './ipc/recentes';
import type { LibraryRecentDay } from './ipc/types';

const DIAS_LIDOS = 7;
const ENTRADAS_LIDAS = 12;

interface DependenciasTocados {
  ler: (dias: number, entradas: number) => Promise<LibraryRecentDay[]>;
  assinar: (aoMudar: () => void) => Promise<() => void>;
}

export class TocadosRecentemente {
  itens = $state<ItemRecente[]>([]);

  #sessao = 0;
  #pedido = 0;
  #desinscrever: (() => void) | null = null;

  constructor(private readonly deps: DependenciasTocados) {}

  iniciar(): void {
    this.parar();
    const sessao = this.#sessao;
    this.#recarregar(sessao);
    this.deps
      .assinar(() => this.#recarregar(sessao))
      .then((desinscrever) => {
        if (sessao === this.#sessao) this.#desinscrever = desinscrever;
        else desinscrever();
      })
      .catch(() => undefined);
  }

  parar(): void {
    this.#sessao += 1;
    this.#desinscrever?.();
    this.#desinscrever = null;
    this.itens = [];
  }

  #recarregar(sessao: number): void {
    if (sessao !== this.#sessao) return;
    this.#pedido += 1;
    const pedido = this.#pedido;
    this.deps
      .ler(DIAS_LIDOS, ENTRADAS_LIDAS)
      .then((dias) => {
        if (sessao === this.#sessao && pedido === this.#pedido) {
          this.itens = itensTocadosRecentemente(dias);
        }
      })
      .catch(() => undefined);
  }
}

export const tocadosRecentemente = new TocadosRecentemente({
  ler: libraryRecents,
  assinar: onLibraryRecentsChanged,
});
