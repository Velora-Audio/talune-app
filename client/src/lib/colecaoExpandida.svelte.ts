const CHAVE_ARMAZEM = 'talune.colecao-expandida';

function armazem(): Storage | null {
  try {
    return globalThis.localStorage ?? null;
  } catch {
    return null;
  }
}

export function expandidaGravada(): boolean {
  try {
    return armazem()?.getItem(CHAVE_ARMAZEM) === 'true';
  } catch {
    return false;
  }
}

export function gravarExpandida(expandida: boolean): void {
  try {
    armazem()?.setItem(CHAVE_ARMAZEM, expandida ? 'true' : 'false');
  } catch {
    return;
  }
}

export class ColecaoExpandida {
  expandida = $state(expandidaGravada());

  definir(expandida: boolean): void {
    this.expandida = expandida;
    gravarExpandida(expandida);
  }

  alternar(): void {
    this.definir(!this.expandida);
  }
}

export const colecaoExpandida = new ColecaoExpandida();
