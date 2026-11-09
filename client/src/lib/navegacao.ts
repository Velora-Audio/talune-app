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
  | 'baixados';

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
  | 'albuns'
  | 'faixas'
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
  { id: 'mixes', rota: '/library/mixes', rotulo: 'Mixes e rádios', icone: 'radio' },
  { id: 'playlists', rota: '/library/playlists', rotulo: 'Playlists', icone: 'lista-musica' },
  { id: 'albuns', rota: '/library/albuns', rotulo: 'Álbuns', icone: 'album' },
  { id: 'faixas', rota: '/library/faixas', rotulo: 'Faixas', icone: 'musica' },
  { id: 'videos', rota: '/library/videos', rotulo: 'Vídeos', icone: 'video' },
  { id: 'artistas', rota: '/library/artistas', rotulo: 'Artistas', icone: 'artista' },
  { id: 'compras', rota: '/library/compras', rotulo: 'Compras', icone: 'compras' },
  { id: 'salvar', rota: '/library/salvar', rotulo: 'Salvar para depois', icone: 'salvar' },
  { id: 'baixados', rota: '/library/baixados', rotulo: 'Baixados', icone: 'baixados' },
];

export const COLECAO_PADRAO: readonly IdColecao[] = ['mixes', 'playlists', 'albuns', 'faixas'];

export function dividirColecao(itens: readonly ItemColecao[]): {
  visiveis: ItemColecao[];
  ocultos: ItemColecao[];
} {
  return {
    visiveis: itens.filter((item) => COLECAO_PADRAO.includes(item.id)),
    ocultos: itens.filter((item) => !COLECAO_PADRAO.includes(item.id)),
  };
}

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
