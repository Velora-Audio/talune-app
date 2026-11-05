export interface Destino {
  rota: string;
  rotulo: string;
}

export interface Secoes {
  principal: Destino[];
  colecao: Destino[];
}

const PRINCIPAL: Destino[] = [
  { rota: '/', rotulo: 'Início' },
  { rota: '/search', rotulo: 'Buscar' },
  { rota: '/queue', rotulo: 'Fila' },
  { rota: '/settings', rotulo: 'Ajustes' },
];

const COLECAO: Destino[] = [{ rota: '/library', rotulo: 'Biblioteca' }];

export function secoesVisiveis(logada: boolean): Secoes {
  return {
    principal: [...PRINCIPAL],
    colecao: logada ? [...COLECAO] : [],
  };
}
