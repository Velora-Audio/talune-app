export type { Dicionario, ParametrosTexto } from './dicionario';
export { formatarData, formatarNumero, plural, t } from './dicionario';
export type { Idioma } from './idioma.svelte';
export {
  definirIdioma,
  ehIdioma,
  EstadoIdioma,
  IDIOMAS,
  idiomaAtual,
  resolverIdiomaInicial,
} from './idioma.svelte';
export { en } from './en';
export { es } from './es';
export { ptBR } from './pt-BR';
export { DICIONARIOS, dicionarioAtivo } from './mapa';
