import type {
  AuthChallenge,
  AuthStatus,
  CatalogAlbumCredits,
  CatalogDetailItem,
  CatalogDetailPage,
  CatalogDetailSection,
  CatalogHomePage,
  CatalogResults,
  CatalogSuggestion,
  ClientInfo,
  CollectionFeedPage,
  DeviceSummary,
  EngineError,
  LibraryHistoryPage,
  LibraryItem,
  LibraryPage,
  LibraryRecentAlbumsPage,
  QueueSource,
} from '../types';
import {
  ALBUNS,
  ALBUNS_POR_ID,
  ALBUNS_RECENTES,
  ARTISTAS,
  ARTISTAS_POR_ID,
  DETALHES_DAS_FAIXAS,
  DIAS_RECENTES,
  ENTRADAS_FEED,
  ESTATISTICAS,
  FAIXAS,
  HISTORICO,
  IMAGENS,
  ITEM_PLAYLIST,
  MIXES,
  SECOES_EXPLORAR,
  SECOES_HOME,
  SINCRONIZACAO,
  itemDaBiblioteca,
} from './dados';
import {
  ajustarVolume,
  anterior,
  buscar,
  definirExclusivo,
  definirFila,
  definirMudo,
  definirQualidade,
  definirRepeticao,
  desembaralhar,
  embaralhar,
  faixaDaFila,
  parar,
  pausar,
  proxima,
  selecionarDispositivo,
  statusDaFila,
  tocar,
  tocarEmbaralhado,
  tocarEscopo,
  tocarLista,
  vistaDaFila,
} from './fila';

export type Parametros = Record<string, unknown>;

const CLIENTE: ClientInfo = {
  version: '0.1.0',
  plataforma: 'outro',
  material: null,
  trace: false,
  qualities: [
    { id: 'LOW', tier: 'lossy' },
    { id: 'HIGH', tier: 'lossy' },
    { id: 'LOSSLESS', tier: 'lossless' },
    { id: 'HI_RES_LOSSLESS', tier: 'hi_res_192' },
  ],
  repeatModes: ['Off', 'All', 'One'],
};

const AUTENTICADO: AuthStatus = {
  signedIn: true,
  displayName: 'Ouvinte Silva',
};

const DESAFIO: AuthChallenge = {
  loginId: 'navegador-login-1',
  flow: 'external',
  userCode: 'ABCD-1234',
  verificationUri: 'https://example.invalid/entrar',
  verificationUriComplete: null,
  expiresIn: 300,
  interval: 5,
};

const DESAFIO_DEVICE: AuthChallenge = {
  loginId: 'navegador-login-device',
  flow: 'device',
  userCode: 'ABCD-EFGH',
  verificationUri: 'https://link.example/device',
  verificationUriComplete: 'https://link.example/device/ABCD-EFGH',
  expiresIn: 300,
  interval: 5,
};

const DISPOSITIVOS: DeviceSummary[] = [
  { id: 'navegador', name: 'Saída do navegador', isDefault: true },
];

const capaAnimada = { animated: false };

const crossfadeSimulado = { ms: 0 };

const explicitoPermitido = { allowed: true };

const artistasBloqueados = new Set<string>();

function parametrosDe(valor: unknown): Parametros {
  if (typeof valor !== 'object' || valor === null || Array.isArray(valor)) return {};
  return valor as Parametros;
}

function texto(valor: unknown): string | null {
  return typeof valor === 'string' && valor.trim() !== '' ? valor : null;
}

function numero(valor: unknown, padrao: number): number {
  return typeof valor === 'number' && Number.isFinite(valor) ? valor : padrao;
}

function listaDeTextos(valor: unknown): string[] {
  return Array.isArray(valor)
    ? valor.filter((item): item is string => typeof item === 'string')
    : [];
}

function escopoDe(valor: unknown): { kind?: unknown; container?: unknown } {
  if (typeof valor !== 'object' || valor === null) return {};
  return valor as { kind?: unknown; container?: unknown };
}

function origemDe(valor: unknown): QueueSource | null {
  if (typeof valor !== 'object' || valor === null) return null;
  const bruto = valor as Record<string, unknown>;
  const kind = texto(bruto.kind);
  const title = texto(bruto.title);
  if (kind === null || title === null) return null;

  return {
    kind,
    title,
    itemType: texto(bruto.itemType),
    itemId: texto(bruto.itemId),
  };
}

function secaoDeFaixas(itens: CatalogDetailItem[]): CatalogDetailSection {
  return {
    id: 'tracks',
    kind: 'tracks',
    title: 'Faixas',
    subtitle: null,
    layout: 'list',
    items: itens,
    nextCursor: null,
    total: itens.length,
    requiresSession: false,
  };
}

function secaoDeItens(
  id: string,
  kind: string,
  title: string,
  itens: CatalogDetailItem[],
): CatalogDetailSection {
  return {
    id,
    kind,
    title,
    subtitle: null,
    layout: 'grid',
    items: itens,
    nextCursor: null,
    total: itens.length,
    requiresSession: false,
  };
}

function paginaDeAlbum(id: string | null): CatalogDetailPage {
  const album = (id === null ? undefined : ALBUNS_POR_ID.get(id)) ?? ALBUNS[0]!;
  const faixas = DETALHES_DAS_FAIXAS.filter((faixa) => faixa.albumId === album.id);
  const outras = ALBUNS.filter((outro) => outro.id !== album.id);

  return {
    item: album,
    sections: [
      secaoDeFaixas(faixas),
      secaoDeItens('more_albums', 'albums', `Mais de ${album.subtitle ?? 'Íris Cobalto'}`, outras),
    ],
    audience: 'user',
    country: 'BR',
    locale: 'pt-BR',
    images: IMAGENS,
  };
}

function paginaDeArtista(id: string | null): CatalogDetailPage {
  const artista = (id === null ? undefined : ARTISTAS_POR_ID.get(id)) ?? ARTISTAS[0]!;
  const doArtista = ALBUNS.filter((album) => album.artistId === artista.id);
  const albuns = doArtista.length > 0 ? doArtista : ALBUNS;
  const relacionados = ARTISTAS.filter((outro) => outro.id !== artista.id);
  const populares = DETALHES_DAS_FAIXAS.filter((faixa) => faixa.artistId === artista.id);

  return {
    item: artista,
    sections: [
      {
        ...secaoDeFaixas(populares.length > 0 ? populares : DETALHES_DAS_FAIXAS),
        id: 'top_tracks',
        kind: 'top_tracks',
        title: 'Músicas populares',
      },
      secaoDeItens('albums', 'albums', 'Álbuns', albuns),
      secaoDeItens('latest_release', 'latest_release', 'Lançamento recente', [albuns[0]!]),
      secaoDeItens('similar_artists', 'similar_artists', 'Artistas relacionados', relacionados),
    ],
    audience: 'user',
    country: 'BR',
    locale: 'pt-BR',
    images: IMAGENS,
  };
}

function paginaDePlaylist(): CatalogDetailPage {
  return {
    item: ITEM_PLAYLIST,
    sections: [secaoDeFaixas(DETALHES_DAS_FAIXAS)],
    audience: 'user',
    country: 'BR',
    locale: 'pt-BR',
    images: IMAGENS,
  };
}

function paginaDoFeed(): CollectionFeedPage {
  return {
    entries: ENTRADAS_FEED,
    unseenTotal: ENTRADAS_FEED.filter((entrada) => !entrada.seen).length,
    images: IMAGENS,
  };
}

function paginaDeMixes(parametros: Parametros): CatalogDetailPage {
  const cursor = texto(parametros.cursor);
  const continua = cursor === 'cur-mixes-2';
  const item = continua ? (MIXES[1] ?? MIXES[0]!) : MIXES[0]!;
  return {
    item: null,
    sections: [
      {
        id: 'mod-my-mixes',
        kind: 'mix_list',
        title: 'Seus mixes',
        subtitle: null,
        layout: 'grid',
        items: [item],
        nextCursor: continua ? null : 'cur-mixes-2',
        total: MIXES.length,
        requiresSession: false,
      },
    ],
    audience: 'user',
    country: 'BR',
    locale: 'pt-BR',
    images: IMAGENS,
  };
}

function paginaDeMais(): CatalogDetailPage {
  return {
    item: null,
    sections: [
      secaoDeItens('albums', 'albums', 'Álbuns', ALBUNS),
      secaoDeItens('singles', 'singles', 'Singles e EPs', []),
      secaoDeItens('compilations', 'compilations', 'Coletâneas', []),
    ],
    audience: 'user',
    country: 'BR',
    locale: 'pt-BR',
    images: IMAGENS,
  };
}

function itensDaBiblioteca(kind: string): LibraryItem[] {
  switch (kind) {
    case 'albums':
      return ALBUNS.map(itemDaBiblioteca);
    case 'artists':
      return ARTISTAS.map(itemDaBiblioteca);
    case 'playlists':
      return [itemDaBiblioteca(ITEM_PLAYLIST)];
    case 'tracks':
    case 'favorites':
      return DETALHES_DAS_FAIXAS.map(itemDaBiblioteca);
    default:
      return [];
  }
}

function paginaDaBiblioteca(parametros: Parametros): LibraryPage {
  const kind = texto(parametros.kind) ?? 'tracks';
  const limite = Math.max(1, Math.trunc(numero(parametros.limit, 50)));
  const deslocamento = Math.max(0, Math.trunc(numero(parametros.offset, 0)));
  const todos = itensDaBiblioteca(kind);

  return {
    items: todos.slice(deslocamento, deslocamento + limite),
    total: todos.length,
  };
}

function paginaDoHistorico(parametros: Parametros): LibraryHistoryPage {
  const limite = Math.max(1, Math.trunc(numero(parametros.limit, 50)));
  const cursor = texto(parametros.cursor);
  const inicio = cursor === null ? 0 : Number.parseInt(cursor.replace('navegador:', ''), 10) || 0;
  const fim = Math.min(inicio + limite, HISTORICO.length);

  return {
    items: HISTORICO.slice(inicio, fim),
    nextCursor: fim < HISTORICO.length ? `navegador:${fim}` : null,
  };
}

function paginaDeAlbunsRecentes(parametros: Parametros): LibraryRecentAlbumsPage {
  const limite = Math.max(1, Math.trunc(numero(parametros.limit, 50)));
  const deslocamento = Math.max(0, Math.trunc(numero(parametros.offset, 0)));

  return {
    items: ALBUNS_RECENTES.slice(deslocamento, deslocamento + limite),
    total: ALBUNS_RECENTES.length,
  };
}

function sugestoesDoCatalogo(): CatalogSuggestion[] {
  return [...ARTISTAS, ...ALBUNS, ...DETALHES_DAS_FAIXAS, ITEM_PLAYLIST].map((item) => ({
    kind: item.type,
    id: item.id,
    title: item.title,
    subtitle: item.subtitle ?? '',
  }));
}

function paginaDeSugestoes(parametros: Parametros): CatalogSuggestion[] {
  const termo = (texto(parametros.query) ?? '').trim().toLowerCase();
  const limite = Math.max(1, Math.trunc(numero(parametros.limit, 5)));

  return sugestoesDoCatalogo()
    .filter(
      (item) =>
        termo === '' || `${item.title} ${item.subtitle}`.toLowerCase().includes(termo),
    )
    .slice(0, limite);
}

const BAIXADOS: LibraryItem[] = DETALHES_DAS_FAIXAS.slice(0, 2).map((faixa, indice) => ({
  ...itemDaBiblioteca(faixa),
  id: String(9001 + indice),
}));

function paginaDeBaixados(): LibraryPage {
  return { items: [...BAIXADOS], total: BAIXADOS.length };
}

function removerBaixado(parametros: Parametros): { trackId: number; removed: boolean } {
  const trackId = numero(parametros.trackId, Number.NaN);
  const indice = Number.isSafeInteger(trackId)
    ? BAIXADOS.findIndex((item) => item.id === String(trackId))
    : -1;
  if (indice < 0) return { trackId, removed: false };
  BAIXADOS.splice(indice, 1);
  return { trackId, removed: true };
}

const TAMANHO_CACHE_SIMULADO = { bytes: 12_582_912, arquivos: 128 };

function paginaDeBusca(): CatalogResults {
  return {
    tracks: FAIXAS,
    albums: ALBUNS,
    artists: ARTISTAS,
    playlists: [ITEM_PLAYLIST],
    top: ARTISTAS[0] ?? null,
    images: IMAGENS,
    totalTracks: FAIXAS.length,
    totalAlbums: ALBUNS.length,
    totalArtists: ARTISTAS.length,
    totalPlaylists: 1,
  };
}

function paginaHome(): CatalogHomePage {
  return {
    sections: SECOES_HOME,
    audience: 'user',
    country: 'BR',
    locale: 'pt-BR',
    images: IMAGENS,
  };
}

function paginaExplorar(): CatalogHomePage {
  return {
    sections: SECOES_EXPLORAR,
    audience: 'user',
    country: 'BR',
    locale: 'pt-BR',
    images: IMAGENS,
  };
}

function paginaDeCreditos(): CatalogAlbumCredits {
  return {
    review: {
      source: 'TiVo',
      text: 'Maré de Vidro é um mergulho fictício em guitarras costeiras, feito para exercitar a resenha sem rede.',
    },
    roles: [
      {
        role: 'Main Artist',
        contributors: [{ name: 'Íris Cobalto', artistId: 'fake-art-01' }],
      },
      {
        role: 'Producer',
        contributors: [
          { name: 'Téo Vento', artistId: 'fake-art-02' },
          { name: 'Marina Sala', artistId: null },
        ],
      },
    ],
  };
}

function erroDoComando(comando: string): EngineError {
  return {
    code: 'comando_desconhecido',
    message: `sem resposta simulada para ${comando} no modo navegador`,
    retryable: false,
  };
}

type Resposta = (parametros: Parametros) => unknown;

const RESPOSTAS: Record<string, Resposta> = {
  client_info: () => CLIENTE,
  trace_ui: () => undefined,
  auth_status: () => AUTENTICADO,
  auth_login: (parametros) =>
    texto(parametros.flow) === 'device' ? { ...DESAFIO_DEVICE } : { ...DESAFIO },
  auth_complete: () => AUTENTICADO,
  auth_complete_colado: () => AUTENTICADO,
  auth_autorizar_embutido: () => AUTENTICADO,
  auth_abrir_navegador: () => undefined,
  auth_cancelar_embutido: () => undefined,
  auth_logout: () => ({ signedIn: false, displayName: null }),
  catalog_search: () => paginaDeBusca(),
  catalog_suggest: (parametros) => paginaDeSugestoes(parametros),
  downloads_list: () => paginaDeBaixados(),
  downloads_remove: (parametros) => removerBaixado(parametros),
  cache_tamanho: () => ({ ...TAMANHO_CACHE_SIMULADO }),
  catalog_home: () => paginaHome(),
  catalog_explore: () => paginaExplorar(),
  catalog_album: (parametros) => paginaDeAlbum(texto(parametros.id)),
  catalog_artist: (parametros) => paginaDeArtista(texto(parametros.id)),
  catalog_playlist: () => paginaDePlaylist(),
  catalog_more: () => paginaDeMais(),
  catalog_album_credits: () => paginaDeCreditos(),
  collection_mixes: (parametros) => paginaDeMixes(parametros),
  collection_feed: () => paginaDoFeed(),
  library_query: (parametros) => paginaDaBiblioteca(parametros),
  library_history: (parametros) => paginaDoHistorico(parametros),
  library_recent_albums: (parametros) => paginaDeAlbunsRecentes(parametros),
  library_recents: () => DIAS_RECENTES,
  library_stats: () => ESTATISTICAS,
  library_sync: () => SINCRONIZACAO,
  library_save: (parametros) => ({
    kind: texto(parametros.kind),
    id: texto(parametros.id),
    saved: true,
  }),
  library_remove: (parametros) => ({
    kind: texto(parametros.kind),
    id: texto(parametros.id),
    saved: false,
  }),
  cover_animated_get: () => ({ animated: capaAnimada.animated }),
  cover_animated_set: (parametros) => {
    capaAnimada.animated = parametros.animated === true;
    return { animated: capaAnimada.animated };
  },
  explicit_allow_get: () => ({ allowed: explicitoPermitido.allowed }),
  explicit_allow_set: (parametros) => {
    explicitoPermitido.allowed = parametros.allowed !== false;
    return { allowed: explicitoPermitido.allowed };
  },
  queue_status: () => statusDaFila(),
  queue_play: (parametros) => tocar(texto(parametros.trackId)),
  queue_play_list: (parametros) =>
    tocarLista(
      listaDeTextos(parametros.trackIds),
      numero(parametros.index, 0),
      origemDe(parametros.source),
    ),
  queue_play_shuffled: (parametros) =>
    tocarEmbaralhado(listaDeTextos(parametros.trackIds), origemDe(parametros.source)),
  queue_play_scope: (parametros) => tocarEscopo(escopoDe(parametros.scope)),
  queue_pause: () => pausar(),
  queue_next: () => proxima(),
  queue_previous: () => anterior(),
  queue_stop: () => parar(),
  player_seek: (parametros) => buscar(numero(parametros.seconds, 0)),
  player_volume: (parametros) =>
    ajustarVolume(numero(parametros.volume, 1), parametros.force === true),
  player_crossfade_set: (parametros) => {
    crossfadeSimulado.ms = Math.min(12_000, Math.max(0, Math.round(numero(parametros.ms, 0))));
    return statusDaFila();
  },
  player_crossfade_get: () => ({ ms: crossfadeSimulado.ms }),
  mute_set: (parametros) => definirMudo(parametros.muted === true),
  queue_track: (parametros) => faixaDaFila(texto(parametros.trackId) ?? ''),
  queue_shuffle: () => embaralhar(),
  queue_unshuffle: () => desembaralhar(),
  queue_skip_occurrence: () => proxima(),
  queue_restore: () => statusDaFila(),
  queue_block_artist: (parametros) => {
    const id = texto(parametros.artistId);
    if (id) artistasBloqueados.add(id);
    return statusDaFila();
  },
  queue_unblock_artist: (parametros) => {
    const id = texto(parametros.artistId);
    if (id) artistasBloqueados.delete(id);
    return statusDaFila();
  },
  repeat_set: (parametros) => definirRepeticao(texto(parametros.mode) ?? ''),
  quality_set: (parametros) => definirQualidade(texto(parametros.quality) ?? ''),
  exclusive_set: (parametros) => definirExclusivo(parametros.enabled === true),
  devices_list: () => DISPOSITIVOS,
  device_select: (parametros) => selecionarDispositivo(texto(parametros.deviceId) ?? ''),
  queue_get: () => vistaDaFila(),
  queue_set: (parametros) =>
    definirFila(
      listaDeTextos(parametros.trackIds),
      numero(parametros.index, 0),
      origemDe(parametros.source),
    ),
};

export function responderComando(comando: string, parametros?: unknown): unknown {
  const resposta = RESPOSTAS[comando];
  if (!resposta) throw erroDoComando(comando);
  return resposta(parametrosDe(parametros));
}
