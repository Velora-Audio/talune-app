import type { SearchScope } from '../ipc/types';

export interface OpcaoEscopoBusca {
  id: SearchScope;
  rotulo: string;
}

export const ESCOPOS_BUSCA: readonly OpcaoEscopoBusca[] = [
  { id: 'catalog', rotulo: 'Catálogo' },
  { id: 'library', rotulo: 'Minha biblioteca' },
];

export function escopoValido(valor: string | null): SearchScope {
  return valor === 'library' ? 'library' : 'catalog';
}

export function rotuloDoEscopo(escopo: SearchScope): string {
  return ESCOPOS_BUSCA.find((opcao) => opcao.id === escopo)?.rotulo ?? 'Catálogo';
}
