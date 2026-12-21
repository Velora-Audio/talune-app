export interface Regiao {
  country: string | null;
  locale: string | null;
}

export function derivarRegiao(idioma: string): Regiao {
  const locale = idioma.trim();
  if (locale.length === 0) {
    return { country: null, locale: null };
  }
  const partes = locale.split('-');
  const regiao = partes.slice(1).find((parte) => /^([A-Za-z]{2}|\d{3})$/.test(parte));
  return { country: regiao ? regiao.toUpperCase() : null, locale };
}

export function idiomaDoNavegador(): string {
  return typeof navigator === 'undefined' ? '' : navigator.language;
}
