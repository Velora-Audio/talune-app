export const IDIOMAS = ['pt-BR', 'en', 'es'] as const;

export type Idioma = (typeof IDIOMAS)[number];

const CHAVE_IDIOMA = 'talune.idioma';

export function ehIdioma(valor: string | null | undefined): valor is Idioma {
  return IDIOMAS.some((idioma) => idioma === valor);
}

function lerGravado(): string | null {
  try {
    return globalThis.localStorage?.getItem(CHAVE_IDIOMA) ?? null;
  } catch {
    return null;
  }
}

function lerNavegador(): string {
  try {
    return globalThis.navigator?.language ?? '';
  } catch {
    return '';
  }
}

function resolverEtiqueta(): Idioma {
  const etiqueta = lerNavegador().trim().toLowerCase();
  if (etiqueta.startsWith('pt')) return 'pt-BR';
  if (etiqueta.startsWith('es')) return 'es';
  if (etiqueta.length > 0) return 'en';
  return 'pt-BR';
}

export function resolverIdiomaInicial(): Idioma {
  const gravado = lerGravado();
  if (ehIdioma(gravado)) return gravado;
  return resolverEtiqueta();
}

export function resolverIdiomaSistema(): Idioma {
  return resolverEtiqueta();
}

function aplicarAoDocumento(idioma: Idioma): void {
  if (typeof document === 'undefined') return;
  document.documentElement.lang = idioma;
}

export class EstadoIdioma {
  atual = $state<Idioma>(resolverIdiomaInicial());

  constructor() {
    aplicarAoDocumento(this.atual);
  }

  definir(idioma: Idioma): void {
    this.atual = idioma;
    try {
      globalThis.localStorage?.setItem(CHAVE_IDIOMA, idioma);
    } catch {
      return;
    }
    aplicarAoDocumento(idioma);
  }
}

export const idiomaAtual = new EstadoIdioma();

export function definirIdioma(idioma: Idioma): void {
  idiomaAtual.definir(idioma);
}
