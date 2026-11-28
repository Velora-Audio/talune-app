import { limitarVolume01 } from './maquinaVolume';

const CHAVE_ARMAZEM = 'talune.volume';

interface VolumeGravado {
  nivel: number;
  mudo: boolean;
}

function armazemPadrao(): Storage | null {
  try {
    return globalThis.localStorage ?? null;
  } catch {
    return null;
  }
}

function lerGravado(armazem: Storage | null): VolumeGravado | null {
  if (armazem === null) return null;
  try {
    const bruto = armazem.getItem(CHAVE_ARMAZEM);
    if (bruto === null) return null;
    const valor: unknown = JSON.parse(bruto);
    if (valor === null || typeof valor !== 'object') return null;
    const { nivel, mudo } = valor as Record<string, unknown>;
    if (typeof nivel !== 'number' || !Number.isFinite(nivel)) return null;
    if (nivel < 0 || nivel > 1 || typeof mudo !== 'boolean') return null;
    return { nivel, mudo };
  } catch {
    return null;
  }
}

export class PreferenciaVolume {
  nivel = $state<number | null>(null);
  mudo = $state<boolean | null>(null);

  constructor(private readonly obterArmazem: () => Storage | null = armazemPadrao) {
    const gravado = lerGravado(this.obterArmazem());
    this.nivel = gravado?.nivel ?? null;
    this.mudo = gravado?.mudo ?? null;
  }

  definir(nivel: number, mudo: boolean): void {
    const limitado = limitarVolume01(nivel);
    this.nivel = limitado;
    this.mudo = mudo;
    try {
      this.obterArmazem()?.setItem(
        CHAVE_ARMAZEM,
        JSON.stringify({ nivel: limitado, mudo }),
      );
    } catch {
      return;
    }
  }
}

export const preferenciaVolume = new PreferenciaVolume();
