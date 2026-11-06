export const VARIANTES_TOCADOR = ['completa', 'compacta', 'sobreposta'] as const;

export type VarianteTocador = (typeof VARIANTES_TOCADOR)[number];

const CHAVE_ARMAZEM = 'talune.modo-tocador';

const PADRAO: VarianteTocador = 'completa';

function ehVariante(valor: string | null): valor is VarianteTocador {
  return VARIANTES_TOCADOR.some((variante) => variante === valor);
}

function armazem(): Storage | null {
  try {
    return globalThis.localStorage ?? null;
  } catch {
    return null;
  }
}

function varianteGravada(): VarianteTocador {
  try {
    const gravada = armazem()?.getItem(CHAVE_ARMAZEM) ?? null;
    return ehVariante(gravada) ? gravada : PADRAO;
  } catch {
    return PADRAO;
  }
}

export function ehFlutuante(variante: VarianteTocador): boolean {
  return variante !== 'compacta';
}

export class ModoTocador {
  variante = $state<VarianteTocador>(varianteGravada());

  definir(variante: VarianteTocador): void {
    this.variante = variante;
    try {
      armazem()?.setItem(CHAVE_ARMAZEM, variante);
    } catch {
      return;
    }
  }
}

export const modoTocador = new ModoTocador();
