export type Dicionario = Record<string, string>;

export type ParametrosTexto = Record<string, string | number>;

export function t(dicio: Dicionario, chave: string, params?: ParametrosTexto): string {
  const modelo = dicio[chave] ?? chave;
  if (!params) return modelo;
  return modelo.replace(/\{(\w+)\}/g, (achado: string, nome: string): string => {
    const valor = params[nome];
    return valor === undefined ? achado : String(valor);
  });
}

export function plural(quantidade: number, um: string, outros: string, locale = 'pt-BR'): string {
  return new Intl.PluralRules(locale).select(quantidade) === 'one' ? um : outros;
}

export function formatarNumero(valor: number, locale: string): string {
  return new Intl.NumberFormat(locale).format(valor);
}

export function formatarData(data: Date, locale: string): string {
  return new Intl.DateTimeFormat(locale).format(data);
}
