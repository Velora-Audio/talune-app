import { janelaFecharOcultaSet } from '../ipc/commands';

const CHAVE = 'talune.fechar-continua-tocando';
const LIGADO = 'ligado';
const DESLIGADO = 'desligado';

function lerGravado(): boolean {
  try {
    return globalThis.localStorage?.getItem(CHAVE) === LIGADO;
  } catch {
    return false;
  }
}

class FecharContinuaTocando {
  ligado = $state(lerGravado());
  erro = $state(false);

  async definir(valor: boolean): Promise<boolean> {
    const anterior = this.ligado;
    this.ligado = valor;
    this.gravar(valor);
    this.erro = false;
    try {
      await janelaFecharOcultaSet(valor);
      return true;
    } catch {
      this.ligado = anterior;
      this.gravar(anterior);
      this.erro = true;
      return false;
    }
  }

  async sincronizar(): Promise<void> {
    try {
      await janelaFecharOcultaSet(this.ligado);
      this.erro = false;
    } catch {
      this.erro = true;
    }
  }

  private gravar(valor: boolean): void {
    try {
      globalThis.localStorage?.setItem(CHAVE, valor ? LIGADO : DESLIGADO);
    } catch {
      return;
    }
  }
}

export const fecharContinuaTocando = new FecharContinuaTocando();
