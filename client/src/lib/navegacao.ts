import type { Dicionario } from './i18n/dicionario';
import { t } from './i18n/dicionario';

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

function texto(dicio: Dicionario | undefined, chave: string, padrao: string): string {
  return dicio ? t(dicio, chave) : padrao;
}

function principalLocalizado(dicio?: Dicionario): Destino[] {
  return [
    { rota: '/', rotulo: texto(dicio, 'rail.musica', 'Música'), icone: 'musica' },
    { rota: '/explore', rotulo: texto(dicio, 'rail.explorar', 'Explorar'), icone: 'explorar' },
    { rota: '/feed', rotulo: texto(dicio, 'rail.feed', 'Feed'), icone: 'feed' },
  ];
}

function colecaoLocalizada(dicio?: Dicionario): ItemColecao[] {
  return [
    {
      id: 'recentes',
      rota: '/library/recentes',
      rotulo: texto(dicio, 'rail.adicoes-recentes', 'Adições recentes'),
      icone: 'recentes',
    },
    {
      id: 'artistas',
      rota: '/library/artistas',
      rotulo: texto(dicio, 'rail.artistas', 'Artistas'),
      icone: 'artista',
    },
    {
      id: 'albuns',
      rota: '/library/albuns',
      rotulo: texto(dicio, 'rail.albuns', 'Álbuns'),
      icone: 'album',
    },
    {
      id: 'faixas',
      rota: '/library/faixas',
      rotulo: texto(dicio, 'rail.faixas', 'Músicas'),
      icone: 'musica',
    },
    {
      id: 'mixes',
      rota: '/library/mixes',
      rotulo: texto(dicio, 'rail.mixes', 'Mixes'),
      icone: 'radio',
    },
    {
      id: 'playlists',
      rota: '/library/playlists',
      rotulo: texto(dicio, 'rail.playlists', 'Playlists'),
      icone: 'lista-musica',
    },
    {
      id: 'baixados',
      rota: '/library/baixados',
      rotulo: texto(dicio, 'rail.baixados', 'Baixados'),
      icone: 'baixados',
    },
  ];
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
  { id: 'mixes', rota: '/library/mixes', rotulo: 'Mixes', icone: 'radio' },
  { id: 'playlists', rota: '/library/playlists', rotulo: 'Playlists', icone: 'lista-musica' },
  { id: 'baixados', rota: '/library/baixados', rotulo: 'Baixados', icone: 'baixados' },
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
  dicio?: Dicionario,
): Secoes {
  const principal = dicio ? principalLocalizado(dicio) : [...PRINCIPAL];
  const base = dicio ? colecaoLocalizada(dicio) : [...COLECAO];
  const ajustes = dicio
    ? { rota: '/settings', rotulo: t(dicio, 'rail.ajustes'), icone: 'ajustes' as const }
    : { ...AJUSTES };
  const entrar = dicio
    ? { rota: '/auth', rotulo: t(dicio, 'rail.entrar'), icone: 'entrar' as const }
    : { ...ENTRAR };
  return {
    principal,
    colecao: logada
      ? base.map((item) => ({ ...item, contagem: contagemDe(item.id, contagens) }))
      : [],
    rodape: logada ? [ajustes] : [entrar, ajustes],
  };
}
