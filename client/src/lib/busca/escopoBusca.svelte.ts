import type { SearchScope } from '../ipc/types';

export interface OpcaoEscopoBusca {
  id: SearchScope;
  rotulo: string;
}

export const ESCOPOS_BUSCA: readonly OpcaoEscopoBusca[] = [
  { id: 'catalog', rotulo: 'Tudo' },
  { id: 'library', rotulo: 'Minha biblioteca' },
];

export const estadoEscopoBusca = $state({ atual: 'catalog' as SearchScope });

export function escopoValido(valor: string | null): SearchScope {
  return valor === 'library' ? 'library' : 'catalog';
}

export function rotuloDoEscopo(escopo: SearchScope): string {
  return ESCOPOS_BUSCA.find((opcao) => opcao.id === escopo)?.rotulo ?? 'Tudo';
}

export function proximoEscopo(atual: SearchScope): SearchScope {
  return atual === 'library' ? 'catalog' : 'library';
}

export function alternarEscopo(): SearchScope {
  estadoEscopoBusca.atual = proximoEscopo(estadoEscopoBusca.atual);
  return estadoEscopoBusca.atual;
}
