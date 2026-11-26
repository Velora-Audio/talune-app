import {
  onUpdaterStatus,
  updaterAdiar,
  updaterAutoSet,
  updaterBaixarInstalar,
  updaterEstado,
  updaterInstalar,
  updaterReiniciar,
  updaterVerificar,
} from './commands';
import type { UpdaterEstado, UpdaterFase } from './types';

interface DependenciasAtualizador {
  ler: () => Promise<UpdaterEstado>;
  verificar: () => Promise<UpdaterEstado>;
  baixar: () => Promise<UpdaterEstado>;
  instalar: () => Promise<UpdaterEstado>;
  reiniciar: () => Promise<void>;
  adiar: () => Promise<UpdaterEstado>;
  definirAuto: (automatico: boolean) => Promise<{ automatico: boolean }>;
  assinar: (aoMudar: (estado: UpdaterEstado) => void) => Promise<() => void>;
}

function codigoDoErro(erro: unknown): string {
  if (typeof erro === 'object' && erro !== null) {
    const codigo = (erro as { code?: unknown }).code;
    if (typeof codigo === 'string' && codigo !== '') return codigo;
  }
  return 'update_check_failed';
}

export class Atualizador {
  fase = $state<UpdaterFase>('ocioso');
  versao = $state<string | null>(null);
  notas = $state<string | null>(null);
  progresso = $state<number | null>(null);
  erroCodigo = $state<string | null>(null);
  automatico = $state(true);
  ocupado = $state(false);

  #leitura: Promise<void> | null = null;
  #desinscrever: (() => void) | null = null;

  constructor(private readonly deps: DependenciasAtualizador) {}

  carregar(): Promise<void> {
    this.#leitura ??= this.ler();
    return this.#leitura;
  }

  assinar(): void {
    if (this.#desinscrever !== null) return;
    this.deps
      .assinar((estado) => this.aplicar(estado))
      .then((desinscrever) => {
        this.#desinscrever = desinscrever;
      })
      .catch(() => undefined);
  }

  parar(): void {
    this.#desinscrever?.();
    this.#desinscrever = null;
  }

  async verificar(): Promise<boolean> {
    if (this.ocupado) return false;
    this.ocupado = true;
    try {
      this.aplicar(await this.deps.verificar());
      return this.fase !== 'erro';
    } catch (erro) {
      this.erroCodigo = codigoDoErro(erro);
      this.fase = 'erro';
      return false;
    } finally {
      this.ocupado = false;
    }
  }

  async baixarInstalar(): Promise<boolean> {
    if (this.ocupado) return false;
    this.ocupado = true;
    try {
      this.aplicar(await this.deps.baixar());
      return this.fase === 'pronto' || this.fase === 'baixando';
    } catch (erro) {
      this.erroCodigo = codigoDoErro(erro);
      this.fase = 'erro';
      return false;
    } finally {
      this.ocupado = false;
    }
  }

  async adiar(): Promise<void> {
    try {
      this.aplicar(await this.deps.adiar());
    } catch {
      this.fase = 'ocioso';
    }
  }

  async instalarAgora(): Promise<boolean> {
    if (this.ocupado) return false;
    this.ocupado = true;
    try {
      this.aplicar(await this.deps.instalar());
      return this.fase === 'reiniciar' || this.fase === 'pronto';
    } catch (erro) {
      this.erroCodigo = codigoDoErro(erro);
      this.fase = 'erro';
      return false;
    } finally {
      this.ocupado = false;
    }
  }

  async reiniciarAgora(): Promise<boolean> {
    try {
      await this.deps.reiniciar();
      return true;
    } catch {
      return false;
    }
  }

  async definirAutomatico(ligado: boolean): Promise<boolean> {
    this.erroCodigo = null;
    try {
      const opcao = await this.deps.definirAuto(ligado);
      this.automatico = opcao.automatico;
      return true;
    } catch {
      return false;
    }
  }

  private async ler(): Promise<void> {
    try {
      this.aplicar(await this.deps.ler());
    } catch {
      this.#leitura = null;
    }
  }

  private aplicar(estado: UpdaterEstado): void {
    this.fase = estado.fase;
    this.versao = estado.versao;
    this.notas = estado.notas;
    this.progresso = estado.progresso;
    this.erroCodigo = estado.erro;
    this.automatico = estado.automatico;
  }
}

export const atualizador = new Atualizador({
  ler: updaterEstado,
  verificar: updaterVerificar,
  baixar: updaterBaixarInstalar,
  instalar: updaterInstalar,
  reiniciar: updaterReiniciar,
  adiar: updaterAdiar,
  definirAuto: updaterAutoSet,
  assinar: onUpdaterStatus,
});
