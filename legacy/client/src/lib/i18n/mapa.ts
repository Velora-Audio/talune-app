import type { Dicionario } from './dicionario';
import { idiomaAtual, type Idioma } from './idioma.svelte';
import { en } from './en';
import { es } from './es';
import { ptBR } from './pt-BR';

export const DICIONARIOS: Record<Idioma, Dicionario> = {
  'pt-BR': ptBR,
  en,
  es,
};

export function dicionarioAtivo(): Dicionario {
  return DICIONARIOS[idiomaAtual.atual] ?? ptBR;
}
