export type NomeIcone = 'musica' | 'explorar' | 'feed' | 'biblioteca' | 'ajustes' | 'entrar';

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
  | 'mixes'
  | 'playlists'
  | 'faixas'
  | 'videos'
  | 'artistas'
  | 'albuns'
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
  colecao: Destino[];
  rodape: Destino[];
}

const PRINCIPAL: Destino[] = [
  { rota: '/', rotulo: 'Música', icone: 'musica' },
  { rota: '/explore', rotulo: 'Explorar', icone: 'explorar' },
  { rota: '/feed', rotulo: 'Feed', icone: 'feed' },
];

export const COLECAO: readonly ItemColecao[] = [
  { id: 'mixes', rota: '/library/mixes', rotulo: 'Mixes e rádios', icone: 'biblioteca' },
  { id: 'playlists', rota: '/library/playlists', rotulo: 'Playlists', icone: 'biblioteca' },
  { id: 'faixas', rota: '/library/faixas', rotulo: 'Faixas', icone: 'biblioteca' },
  { id: 'videos', rota: '/library/videos', rotulo: 'Vídeos', icone: 'biblioteca' },
  { id: 'artistas', rota: '/library/artistas', rotulo: 'Artistas', icone: 'biblioteca' },
  { id: 'albuns', rota: '/library/albuns', rotulo: 'Álbuns', icone: 'biblioteca' },
  { id: 'compras', rota: '/library/compras', rotulo: 'Compras', icone: 'biblioteca' },
  { id: 'salvar', rota: '/library/salvar', rotulo: 'Salvar para depois', icone: 'biblioteca' },
  { id: 'baixados', rota: '/library/baixados', rotulo: 'Baixados', icone: 'biblioteca' },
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
