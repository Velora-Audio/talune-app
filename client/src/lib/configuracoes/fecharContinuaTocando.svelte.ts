import { janelaFecharOcultaGet, janelaFecharOcultaSet } from '../ipc/commands';

const CHAVE_ANTIGA = 'talune.fechar-continua-tocando';
const LIGADO = 'ligado';

function lerAntigo(): boolean {
  try {
    return globalThis.localStorage?.getItem(CHAVE_ANTIGA) === LIGADO;
  } catch {
    return false;
  }
}

function apagarAntigo(): void {
  try {
    globalThis.localStorage?.removeItem(CHAVE_ANTIGA);
  } catch {
    return;
  }
}

class FecharContinuaTocando {
  ligado = $state(false);
  erro = $state(false);

  async carregar(): Promise<void> {
    try {
      const { oculta } = await janelaFecharOcultaGet();
      if (oculta || !lerAntigo()) {
        this.ligado = oculta;
      } else {
        const migrada = await janelaFecharOcultaSet(true);
        this.ligado = migrada.oculta;
      }
      this.erro = false;
    } catch {
      this.erro = true;
      return;
    }
    apagarAntigo();
  }

  async definir(valor: boolean): Promise<boolean> {
    const anterior = this.ligado;
    this.ligado = valor;
    this.erro = false;
    try {
      const { oculta } = await janelaFecharOcultaSet(valor);
      this.ligado = oculta;
      return true;
    } catch {
      this.ligado = anterior;
      this.erro = true;
      return false;
    }
  }

  sincronizar(): Promise<void> {
    return this.carregar();
  }
}

export const fecharContinuaTocando = new FecharContinuaTocando();
