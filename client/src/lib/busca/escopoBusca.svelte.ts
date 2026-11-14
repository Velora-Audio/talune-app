import type { SearchScope } from '../ipc/types';
import type { Dicionario } from '../i18n/dicionario';
import { t } from '../i18n/dicionario';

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

export function opcoesDeEscopo(dicio: Dicionario): OpcaoEscopoBusca[] {
  return [
    { id: 'catalog', rotulo: t(dicio, 'nav.escopo.catalogo') },
    { id: 'library', rotulo: t(dicio, 'nav.escopo.biblioteca') },
  ];
}

export function rotuloDoEscopo(escopo: SearchScope, dicio?: Dicionario): string {
  if (dicio) return escopo === 'library' ? t(dicio, 'nav.escopo.biblioteca') : t(dicio, 'nav.escopo.catalogo');
  return ESCOPOS_BUSCA.find((opcao) => opcao.id === escopo)?.rotulo ?? 'Catálogo';
}
