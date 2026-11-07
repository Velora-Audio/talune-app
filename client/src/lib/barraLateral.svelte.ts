const CHAVE_ARMAZEM = 'talune.barra-lateral-recolhida';

function armazem(): Storage | null {
  try {
    return globalThis.localStorage ?? null;
  } catch {
    return null;
  }
}

export function recolhidaGravada(): boolean {
  try {
    return armazem()?.getItem(CHAVE_ARMAZEM) === 'true';
  } catch {
    return false;
  }
}

export function gravarRecolhida(recolhida: boolean): void {
  try {
    armazem()?.setItem(CHAVE_ARMAZEM, recolhida ? 'true' : 'false');
  } catch {
    return;
  }
}

export class BarraLateral {
  recolhida = $state(recolhidaGravada());

  alternar(): void {
    this.recolhida = !this.recolhida;
    gravarRecolhida(this.recolhida);
  }
}

export const barraLateral = new BarraLateral();
