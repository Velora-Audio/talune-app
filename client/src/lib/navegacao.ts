export type NomeIcone = 'musica' | 'explorar' | 'feed' | 'biblioteca' | 'ajustes' | 'entrar';

export interface Destino {
  rota: string;
  rotulo: string;
  icone: NomeIcone;
}

export interface Secoes {
  principal: Destino[];
  colecao: Destino[];
  rodape: Destino[];
}

const PRINCIPAL: Destino[] = [
  { rota: '/', rotulo: 'Música', icone: 'musica' },
  { rota: '/search', rotulo: 'Explorar', icone: 'explorar' },
  { rota: '/feed', rotulo: 'Feed', icone: 'feed' },
];

const COLECAO: Destino[] = [{ rota: '/library', rotulo: 'Biblioteca', icone: 'biblioteca' }];

const AJUSTES: Destino = { rota: '/settings', rotulo: 'Ajustes', icone: 'ajustes' };
const ENTRAR: Destino = { rota: '/auth', rotulo: 'Entrar', icone: 'entrar' };

export function secoesVisiveis(logada: boolean): Secoes {
  return {
    principal: [...PRINCIPAL],
    colecao: logada ? [...COLECAO] : [],
    rodape: logada ? [AJUSTES] : [ENTRAR, AJUSTES],
  };
}
