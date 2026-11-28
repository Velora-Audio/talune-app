const CHAVE_ARMAZEM = 'talune.efeitos-transparencia';

const LIGADO = 'ligado';
const DESLIGADO = 'desligado';

function armazem(): Storage | null {
  try {
    return globalThis.localStorage ?? null;
  } catch {
    return null;
  }
}

function gravado(): boolean {
  try {
    const valor = armazem()?.getItem(CHAVE_ARMAZEM) ?? null;
    return valor === null ? true : valor === LIGADO;
  } catch {
    return true;
  }
}

export class EfeitosTransparencia {
  ligado = $state<boolean>(gravado());

  definir(valor: boolean): void {
    this.ligado = valor;
    try {
      armazem()?.setItem(CHAVE_ARMAZEM, valor ? LIGADO : DESLIGADO);
    } catch {
      return;
    }
  }
}

export const efeitos = new EfeitosTransparencia();
