export type NomeIcone =
  | 'musica'
  | 'explorar'
  | 'feed'
  | 'biblioteca'
  | 'ajustes'
  | 'entrar'
  | 'radio'
  | 'lista-musica'
  | 'album'
  | 'video'
  | 'artista'
  | 'compras'
  | 'salvar'
  | 'baixados'
  | 'recentes';

export interface Destino {
  rota: string;
  rotulo: string;
  icone: NomeIcone;
  contagem?: number | null;
}

export interface ItemColecao extends Destino {
  id: IdColecao;
}

export type IdColecao =
  | 'recentes'
  | 'playlists'
  | 'albuns'
  | 'faixas'
  | 'mixes'
  | 'videos'
  | 'artistas'
  | 'compras'
  | 'salvar'
  | 'baixados';

export interface ContagensColecao {
  tracks: number;
  albums: number;
  artists: number;
  playlists: number;
  downloads: number;
}

export interface Secoes {
  principal: Destino[];
  colecao: ItemColecao[];
  rodape: Destino[];
}

const PRINCIPAL: Destino[] = [
  { rota: '/', rotulo: 'Música', icone: 'musica' },
  { rota: '/explore', rotulo: 'Explorar', icone: 'explorar' },
  { rota: '/feed', rotulo: 'Feed', icone: 'feed' },
];

export const COLECAO: readonly ItemColecao[] = [
  { id: 'recentes', rota: '/library/recentes', rotulo: 'Adições recentes', icone: 'recentes' },
  { id: 'artistas', rota: '/library/artistas', rotulo: 'Artistas', icone: 'artista' },
  { id: 'albuns', rota: '/library/albuns', rotulo: 'Álbuns', icone: 'album' },
  { id: 'faixas', rota: '/library/faixas', rotulo: 'Músicas', icone: 'musica' },
];


const AJUSTES: Destino = { rota: '/settings', rotulo: 'Ajustes', icone: 'ajustes' };
const ENTRAR: Destino = { rota: '/auth', rotulo: 'Entrar', icone: 'entrar' };

function contagemDe(id: IdColecao, contagens: ContagensColecao | null | undefined): number | null {
  if (!contagens) return null;
  if (id === 'albuns') return contagens.albums;
  if (id === 'artistas') return contagens.artists;
  if (id === 'faixas') return contagens.tracks;
  if (id === 'playlists') return contagens.playlists;
  if (id === 'baixados') return contagens.downloads;
  return null;
}

export function secoesVisiveis(
  logada: boolean,
  contagens: ContagensColecao | null = null,
): Secoes {
  return {
    principal: [...PRINCIPAL],
    colecao: logada
      ? COLECAO.map((item) => ({ ...item, contagem: contagemDe(item.id, contagens) }))
      : [],
    rodape: logada ? [AJUSTES] : [ENTRAR, AJUSTES],
  };
}


