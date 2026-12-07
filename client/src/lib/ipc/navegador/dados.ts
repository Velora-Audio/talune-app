import type {
  CatalogDetailItem,
  CatalogHomeItem,
  CatalogHomeSection,
  CatalogImageTemplate,
  CollectionFeedEntry,
  LibraryHistoryEntry,
  LibraryItem,
  LibraryRecentAlbumEntry,
  LibraryRecentDay,
  LibraryStats,
  LibrarySync,
  TrackSummary,
} from '../types';

export const IMAGENS: CatalogImageTemplate = {
  url: 'https://images.example/images/{id}/{size}x{size}.jpg',
  sizes: [80, 160, 320, 640, 1280],
};

export const FAIXAS: TrackSummary[] = [
  {
    trackId: 'fake-trk-01',
    title: 'Fio de Luz',
    artistName: 'Íris Cobalto',
    durationMs: 252_000,
    imageId: 'alb/fake-01',
    quality: 'LOSSLESS',
    qualityTier: null,
    explicit: false,
    artistId: 'fake-art-01',
    albumId: 'fake-alb-01',
  },
  {
    trackId: 'fake-trk-02',
    title: 'Maré de Vidro',
    artistName: 'Íris Cobalto',
    durationMs: 303_000,
    imageId: 'alb/fake-01',
    quality: 'LOSSLESS',
    qualityTier: null,
    explicit: false,
    artistId: 'fake-art-01',
    albumId: 'fake-alb-01',
  },
  {
    trackId: 'fake-trk-03',
    title: 'Cobalto',
    artistName: 'Íris Cobalto',
    durationMs: 228_000,
    imageId: 'alb/fake-01',
    quality: 'LOSSLESS',
    qualityTier: null,
    explicit: false,
    artistId: 'fake-art-01',
    albumId: 'fake-alb-01',
  },
  {
    trackId: 'fake-trk-04',
    title: 'Neblina',
    artistName: 'Íris Cobalto',
    durationMs: 266_000,
    imageId: 'alb/fake-02',
    quality: 'HI_RES_LOSSLESS',
    qualityTier: null,
    explicit: false,
    artistId: 'fake-art-01',
    albumId: 'fake-alb-02',
  },
  {
    trackId: 'fake-trk-05',
    title: 'Horizonte',
    artistName: 'Íris Cobalto',
    durationMs: 194_000,
    imageId: 'alb/fake-03',
    quality: 'HI_RES_LOSSLESS',
    qualityTier: null,
    explicit: false,
    artistId: 'fake-art-01',
    albumId: 'fake-alb-03',
  },
];

export const FAIXAS_POR_ID = new Map(FAIXAS.map((faixa) => [faixa.trackId, faixa]));

export const ALBUNS: CatalogDetailItem[] = [
  {
    type: 'album',
    id: 'fake-alb-01',
    title: 'Maré de Vidro',
    subtitle: 'Íris Cobalto',
    imageId: 'alb/fake-01',
    quality: 'HI_RES_LOSSLESS',
    qualityTier: null,
    durationMs: 783_000,
    trackNumber: null,
    volumeNumber: null,
    releaseDate: '2026-03-15',
    itemCount: 3,
    explicit: false,
    available: true,
    artistId: 'fake-art-01',
    albumId: null,
    description: null,
  },
  {
    type: 'album',
    id: 'fake-alb-02',
    title: 'Cidade Submersa',
    subtitle: 'Íris Cobalto',
    imageId: 'alb/fake-02',
    quality: 'LOSSLESS',
    qualityTier: null,
    durationMs: 266_000,
    trackNumber: null,
    volumeNumber: null,
    releaseDate: '2025-06-20',
    itemCount: 1,
    explicit: false,
    available: true,
    artistId: 'fake-art-01',
    albumId: null,
    description: null,
  },
  {
    type: 'album',
    id: 'fake-alb-03',
    title: 'Poeira Fina',
    subtitle: 'Nuvem Baixa',
    imageId: 'alb/fake-03',
    quality: 'LOSSLESS',
    qualityTier: null,
    durationMs: 194_000,
    trackNumber: null,
    volumeNumber: null,
    releaseDate: '2024-11-08',
    itemCount: 1,
    explicit: false,
    available: true,
    artistId: 'fake-art-02',
    albumId: null,
    description: null,
  },
];

export const ALBUNS_POR_ID = new Map(ALBUNS.map((album) => [album.id, album]));

export const ARTISTAS: CatalogDetailItem[] = [
  {
    type: 'artist',
    id: 'fake-art-01',
    title: 'Íris Cobalto',
    subtitle: null,
    imageId: 'art/fake-01',
    quality: null,
    qualityTier: null,
    durationMs: null,
    trackNumber: null,
    volumeNumber: null,
    releaseDate: null,
    itemCount: null,
    explicit: null,
    available: true,
    artistId: null,
    albumId: null,
    description:
      'Íris Cobalto é um projeto fictício de dream pop costeiro, feito para exercitar a bio do artista sem rede.',
  },
  {
    type: 'artist',
    id: 'fake-art-02',
    title: 'Nuvem Baixa',
    subtitle: null,
    imageId: 'art/fake-02',
    quality: null,
    qualityTier: null,
    durationMs: null,
    trackNumber: null,
    volumeNumber: null,
    releaseDate: null,
    itemCount: null,
    explicit: null,
    available: true,
    artistId: null,
    albumId: null,
    description: null,
  },
  {
    type: 'artist',
    id: 'fake-art-03',
    title: 'Rádio Marfim',
    subtitle: null,
    imageId: 'art/fake-03',
    quality: null,
    qualityTier: null,
    durationMs: null,
    trackNumber: null,
    volumeNumber: null,
    releaseDate: null,
    itemCount: null,
    explicit: null,
    available: true,
    artistId: null,
    albumId: null,
    description: null,
  },
];

export const ARTISTAS_POR_ID = new Map(ARTISTAS.map((artista) => [artista.id, artista]));

export const ITEM_PLAYLIST: CatalogDetailItem = {
  type: 'playlist',
  id: 'fake-pl-01',
  title: 'Playlist Pública',
  subtitle: 'Editorial',
  imageId: 'pl/fake-01',
  quality: 'LOSSLESS',
  qualityTier: null,
  durationMs: null,
  trackNumber: null,
  volumeNumber: null,
  releaseDate: null,
  itemCount: 5,
  explicit: false,
  available: true,
  artistId: null,
  albumId: null,
  description: null,
};

export const MIXES: CatalogDetailItem[] = [
  {
    type: 'playlist',
    id: 'mix-0001',
    title: 'Meu Mix 1',
    subtitle: 'Artista Alfa, Artista Beta',
    imageId: 't:00112233445566778899aabbccddeeff',
    quality: null,
    qualityTier: null,
    durationMs: null,
    trackNumber: null,
    volumeNumber: null,
    releaseDate: null,
    itemCount: null,
    explicit: false,
    available: true,
    artistId: null,
    albumId: null,
    description: null,
  },
  {
    type: 'playlist',
    id: 'mix-0002',
    title: 'Meu Mix 2',
    subtitle: 'Artista Alfa, Artista Beta',
    imageId: 't:00112233445566778899aabbccddeeff',
    quality: null,
    qualityTier: null,
    durationMs: null,
    trackNumber: null,
    volumeNumber: null,
    releaseDate: null,
    itemCount: null,
    explicit: false,
    available: true,
    artistId: null,
    albumId: null,
    description: null,
  },
];

function diaDoMes(mesesAtras: number, dia: number): string {
  const data = new Date();
  data.setDate(1);
  data.setMonth(data.getMonth() - mesesAtras);
  const ultimoDia = new Date(data.getFullYear(), data.getMonth() + 1, 0).getDate();
  data.setDate(Math.min(dia, ultimoDia));
  const mes = String(data.getMonth() + 1).padStart(2, '0');
  const diaFinal = String(data.getDate()).padStart(2, '0');
  return `${data.getFullYear()}-${mes}-${diaFinal}`;
}

export const ENTRADAS_FEED: CollectionFeedEntry[] = [
  {
    occurredAt: diaDoMes(0, 2),
    seen: false,
    item: ALBUNS[1]!,
  },
  {
    occurredAt: diaDoMes(1, 10),
    seen: true,
    item: MIXES[0]!,
  },
  {
    occurredAt: diaDoMes(3, 10),
    seen: false,
    item: ALBUNS[0]!,
  },
];

export const DETALHES_DAS_FAIXAS: CatalogDetailItem[] = FAIXAS.map((faixa, indice) => ({
  type: 'track',
  id: faixa.trackId,
  title: faixa.title,
  subtitle: faixa.artistName,
  imageId: faixa.imageId ?? null,
  quality: faixa.quality ?? null,
  qualityTier: faixa.qualityTier ?? null,
  durationMs: faixa.durationMs,
  trackNumber: indice + 1,
  volumeNumber: 1,
  releaseDate: null,
  itemCount: null,
  explicit: faixa.explicit ?? null,
  available: true,
  artistId: faixa.artistId ?? null,
  albumId: faixa.albumId ?? null,
  description: null,
}));

export function itemDaHome(item: CatalogDetailItem): CatalogHomeItem {
  return {
    type: item.type,
    id: item.id,
    title: item.title,
    subtitle: item.subtitle,
    imageId: item.imageId,
    quality: item.quality,
    qualityTier: item.qualityTier ?? null,
    artistId: item.artistId,
    albumId: item.albumId,
    explicit: item.explicit,
  };
}

export function itemDaBiblioteca(item: CatalogDetailItem): LibraryItem {
  return {
    type: item.type,
    id: item.id,
    title: item.title,
    subtitle: item.subtitle,
    imageId: item.imageId,
    durationMs: item.durationMs,
    explicit: item.explicit,
    quality: item.quality,
    qualityTier: item.qualityTier ?? null,
    releaseDate: item.releaseDate,
    itemCount: item.itemCount,
    trackNumber: item.trackNumber,
    volumeNumber: item.volumeNumber,
    artistId: item.artistId,
    albumId: item.albumId,
  };
}

export const SECOES_HOME: CatalogHomeSection[] = [
  {
    id: 'popular_artists',
    kind: 'popular_artists',
    title: 'Artistas populares',
    subtitle: null,
    layout: 'grid',
    items: ARTISTAS.map(itemDaHome),
    nextCursor: null,
    requiresSession: false,
  },
  {
    id: 'featured_albums',
    kind: 'featured_albums',
    title: 'Álbuns em destaque',
    subtitle: null,
    layout: 'grid',
    items: ALBUNS.map(itemDaHome),
    nextCursor: null,
    requiresSession: false,
  },
  {
    id: 'featured_playlists',
    kind: 'featured_playlists',
    title: 'Playlists em destaque',
    subtitle: null,
    layout: 'grid',
    items: [itemDaHome(ITEM_PLAYLIST)],
    nextCursor: null,
    requiresSession: false,
  },
];

export const VIDEOS: CatalogDetailItem[] = [
  {
    type: 'video',
    id: 'fake-vid-01',
    title: 'Ao Vivo no Farol',
    subtitle: 'Íris Cobalto',
    imageId: null,
    quality: null,
    qualityTier: null,
    durationMs: 245_000,
    trackNumber: null,
    volumeNumber: null,
    releaseDate: '2026-10-02',
    itemCount: null,
    explicit: false,
    available: true,
    artistId: 'fake-art-01',
    albumId: null,
    description: null,
  },
  {
    type: 'video',
    id: 'fake-vid-02',
    title: 'Cidade Submersa (Clipe)',
    subtitle: 'Nuvem Baixa',
    imageId: null,
    quality: null,
    qualityTier: null,
    durationMs: 198_000,
    trackNumber: null,
    volumeNumber: null,
    releaseDate: '2026-08-21',
    itemCount: null,
    explicit: false,
    available: true,
    artistId: 'fake-art-02',
    albumId: null,
    description: null,
  },
];

export const SECOES_EXPLORAR: CatalogHomeSection[] = [
  {
    id: 'explore.new',
    kind: 'new_releases',
    title: 'Novidades',
    subtitle: null,
    layout: 'grid',
    items: ALBUNS.map(itemDaHome),
    nextCursor: null,
    requiresSession: false,
  },
  {
    id: 'explore.top',
    kind: 'top_hits',
    title: 'Principais',
    subtitle: null,
    layout: 'list',
    items: DETALHES_DAS_FAIXAS.slice(0, 3).map(itemDaHome),
    nextCursor: null,
    requiresSession: false,
  },
  {
    id: 'explore.videos',
    kind: 'videos',
    title: 'Vídeos',
    subtitle: null,
    layout: 'grid',
    items: VIDEOS.map(itemDaHome),
    nextCursor: null,
    requiresSession: false,
  },
];

export const DIAS_RECENTES: LibraryRecentDay[] = [
  {
    date: '2026-11-09',
    entries: [
      {
        kind: 'album',
        title: 'Maré de Vidro',
        subtitle: 'Álbum • Íris Cobalto',
        itemType: 'album',
        itemId: 'fake-alb-01',
        imageId: 'alb/fake-01',
        playCount: 8,
        lastPlayedAt: Date.UTC(2026, 10, 9, 18, 30),
      },
      {
        kind: 'track',
        title: 'Fio de Luz',
        subtitle: 'Faixa • Íris Cobalto',
        itemType: 'track',
        itemId: 'fake-trk-01',
        imageId: 'alb/fake-01',
        playCount: 5,
        lastPlayedAt: Date.UTC(2026, 10, 9, 18, 10),
      },
    ],
  },
  {
    date: '2026-11-08',
    entries: [
      {
        kind: 'playlist',
        title: 'Playlist Pública',
        subtitle: 'Playlist • Editorial',
        itemType: 'playlist',
        itemId: 'fake-pl-01',
        imageId: 'pl/fake-01',
        playCount: 3,
        lastPlayedAt: Date.UTC(2026, 10, 8, 21, 5),
      },
    ],
  },
];

function execucaoDoHistorico(
  faixa: TrackSummary,
  playId: number,
  playedAt: number,
  comAlbum = true,
): LibraryHistoryEntry {
  return {
    playId,
    trackId: faixa.trackId,
    title: faixa.title,
    artist: faixa.artistName,
    album: comAlbum ? (ALBUNS_POR_ID.get(faixa.albumId ?? '')?.title ?? null) : null,
    albumId: comAlbum ? (faixa.albumId ?? null) : null,
    imageId: faixa.imageId ?? null,
    durationMs: faixa.durationMs,
    playedAt,
  };
}

export const HISTORICO: LibraryHistoryEntry[] = [
  ...FAIXAS.slice(0, 3).map((faixa, indice) =>
    execucaoDoHistorico(faixa, 103 - indice, Date.UTC(2026, 10, 9, 18, 30 - indice * 5)),
  ),
  execucaoDoHistorico(FAIXAS[3]!, 100, Date.UTC(2026, 10, 9, 12, 10), false),
  execucaoDoHistorico(FAIXAS[4]!, 99, Date.UTC(2026, 10, 8, 21, 40)),
];

export const ALBUNS_RECENTES: LibraryRecentAlbumEntry[] = [
  {
    album: itemDaBiblioteca(ALBUNS[0]!),
    albumSaved: false,
    addedAt: Date.UTC(2026, 10, 9, 17),
    tracks: DETALHES_DAS_FAIXAS.filter((faixa) => faixa.albumId === 'fake-alb-01')
      .slice(0, 2)
      .map(itemDaBiblioteca),
  },
  {
    album: itemDaBiblioteca(ALBUNS[2]!),
    albumSaved: true,
    addedAt: Date.UTC(2026, 10, 8, 20),
  },
];

export const ESTATISTICAS: LibraryStats = {
  tracks: FAIXAS.length,
  albums: ALBUNS.length,
  artists: ARTISTAS.length,
  playlists: 1,
  downloads: 0,
  history: DIAS_RECENTES.reduce((total, dia) => total + dia.entries.length, 0),
};

export const SINCRONIZACAO: LibrarySync = {
  tracks: ESTATISTICAS.tracks,
  albums: ESTATISTICAS.albums,
  artists: ESTATISTICAS.artists,
  playlists: ESTATISTICAS.playlists,
};
