import { IDIOMAS, idiomaAtual, resolverIdiomaSistema, type Idioma } from '../i18n/idioma.svelte';

export const OPCOES_IDIOMA = ['sistema', ...IDIOMAS] as const;

export type PreferenciaIdioma = (typeof OPCOES_IDIOMA)[number];

const CHAVE_PREFERENCIA = 'talune.idioma';

const PADRAO: PreferenciaIdioma = 'sistema';

export function ehPreferenciaIdioma(valor: string | null | undefined): valor is PreferenciaIdioma {
  return OPCOES_IDIOMA.some((opcao) => opcao === valor);
}

export function lerPreferenciaIdioma(): PreferenciaIdioma {
  try {
    const gravada = globalThis.localStorage?.getItem(CHAVE_PREFERENCIA) ?? null;
    return ehPreferenciaIdioma(gravada) ? gravada : PADRAO;
  } catch {
    return PADRAO;
  }
}

export function definirPreferenciaIdioma(valor: string): void {
  if (!ehPreferenciaIdioma(valor)) return;
  idiomaAtual.definir(preferenciaEfetiva(valor));
  try {
    globalThis.localStorage?.setItem(CHAVE_PREFERENCIA, valor);
  } catch {
    return;
  }
}

export function preferenciaEfetiva(preferencia: PreferenciaIdioma): Idioma {
  if (ehPreferenciaIdioma(preferencia) && preferencia !== 'sistema') return preferencia;
  return resolverIdiomaSistema();
}
