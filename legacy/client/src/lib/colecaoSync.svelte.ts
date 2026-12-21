import { librarySync } from './ipc/commands';
import { codigoDoErro, engineIndisponivel, mensagemDoErro } from './ipc/falha';
import type { LibrarySync } from './ipc/types';

export type EstadoColecaoSync = 'desconhecido' | 'sincronizando' | 'sincronizado' | 'falha';

interface DependenciasColecaoSync {
  sincronizar: (modo: string) => Promise<LibrarySync>;
}

export class SincronizacaoColecao {
  estado = $state<EstadoColecaoSync>('desconhecido');
  resposta = $state<LibrarySync | null>(null);
  erro = $state<string | null>(null);
  offline = $state(false);
  exigeLogin = $state(false);
  sincronizada = $derived(this.estado === 'sincronizado');

  #voo: Promise<LibrarySync | null> | null = null;
  #resolverVoo: ((valor: LibrarySync | null) => void) | null = null;
  #geracao = 0;

  constructor(private readonly deps: DependenciasColecaoSync) {}

  garantir(): Promise<LibrarySync | null> {
    if (this.estado === 'sincronizado') return Promise.resolve(this.resposta);
    if (this.estado === 'sincronizando') return this.#voo ?? Promise.resolve(null);
    if (this.estado === 'falha') return Promise.resolve(null);
    return this.#decolar();
  }

  atualizar(): Promise<LibrarySync | null> {
    if (this.estado === 'sincronizando') return this.#voo ?? Promise.resolve(null);
    return this.#decolar();
  }

  cancelar(): void {
    if (this.estado !== 'sincronizando') return;
    this.#geracao += 1;
    this.estado = 'desconhecido';
    this.erro = null;
    this.offline = false;
    this.exigeLogin = false;
    this.#resolverVoo?.(null);
    this.#voo = null;
    this.#resolverVoo = null;
  }

  reiniciar(): void {
    this.#geracao += 1;
    this.estado = 'desconhecido';
    this.resposta = null;
    this.erro = null;
    this.offline = false;
    this.exigeLogin = false;
    this.#resolverVoo?.(null);
    this.#voo = null;
    this.#resolverVoo = null;
  }

  async #decolar(): Promise<LibrarySync | null> {
    const geracao = this.#geracao;
    this.estado = 'sincronizando';
    this.erro = null;
    this.offline = false;
    this.exigeLogin = false;
    let resolver!: (valor: LibrarySync | null) => void;
    const voo = new Promise<LibrarySync | null>((externo) => {
      resolver = externo;
    });
    this.#voo = voo;
    this.#resolverVoo = resolver;
    try {
      const resposta = await this.deps.sincronizar('full');
      if (geracao === this.#geracao) {
        this.resposta = resposta;
        this.estado = 'sincronizado';
      }
      resolver(this.resposta);
    } catch (falha) {
      if (geracao === this.#geracao) {
        this.erro = mensagemDoErro(falha, 'A sincronização não terminou.');
        this.offline = engineIndisponivel(falha, this.erro);
        this.exigeLogin = codigoDoErro(falha) === 'unauthorized';
        this.estado = 'falha';
      }
      resolver(null);
    } finally {
      if (geracao === this.#geracao) {
        this.#voo = null;
        this.#resolverVoo = null;
      }
    }
    return voo;
  }
}

export const colecaoSync = new SincronizacaoColecao({ sincronizar: (modo) => librarySync(modo) });
