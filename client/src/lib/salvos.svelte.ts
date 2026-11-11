import { SvelteMap, SvelteSet } from 'svelte/reactivity';
import { libraryRemove, librarySave } from './ipc/commands';
import { codigoDoErro, mensagemDoErro } from './ipc/falha';
import type { LibrarySaveKind, LibrarySaveResult } from './ipc/types';

interface DependenciasSalvos {
  salvar: (tipo: LibrarySaveKind, id: string) => Promise<LibrarySaveResult>;
  remover: (tipo: LibrarySaveKind, id: string) => Promise<LibrarySaveResult>;
}

function chaveDe(tipo: LibrarySaveKind, id: string): string {
  return `${tipo}:${id}`;
}

export class Salvos {
  erro = $state<string | null>(null);
  codigo = $state<string | null>(null);

  #respostas = new SvelteMap<string, boolean>();
  #pendentes = new SvelteSet<string>();

  constructor(private readonly deps: DependenciasSalvos) {}

  estado(tipo: LibrarySaveKind, id: string, base: boolean | null | undefined = false): boolean {
    return this.#respostas.get(chaveDe(tipo, id)) ?? base ?? false;
  }

  pendente(tipo: LibrarySaveKind, id: string): boolean {
    return this.#pendentes.has(chaveDe(tipo, id));
  }

  async alternar(
    tipo: LibrarySaveKind,
    id: string,
    base: boolean | null | undefined = false,
  ): Promise<boolean | null> {
    const chave = chaveDe(tipo, id);
    if (this.#pendentes.has(chave)) return null;
    const salvar = !this.estado(tipo, id, base);
    this.#pendentes.add(chave);
    this.erro = null;
    this.codigo = null;
    try {
      const resultado = await (salvar ? this.deps.salvar(tipo, id) : this.deps.remover(tipo, id));
      this.#respostas.set(chave, resultado.saved);
      return resultado.saved;
    } catch (falha) {
      this.erro = mensagemDoErro(falha, 'A biblioteca não respondeu ao pedido.');
      this.codigo = codigoDoErro(falha);
      return null;
    } finally {
      this.#pendentes.delete(chave);
    }
  }

  esquecer(): void {
    this.#respostas.clear();
    this.#pendentes.clear();
    this.erro = null;
    this.codigo = null;
  }
}

export const salvos = new Salvos({
  salvar: (tipo, id) => librarySave(tipo, id),
  remover: (tipo, id) => libraryRemove(tipo, id),
});
