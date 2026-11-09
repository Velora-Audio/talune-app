import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const { roteador } = vi.hoisted(() => ({ roteador: { querystring: '' } }));

vi.mock('svelte-spa-router', () => ({
  router: {
    get location() {
      return '/search';
    },
    get querystring() {
      return roteador.querystring;
    },
    get params() {
      return null;
    },
    get loc() {
      return { location: '/search', querystring: roteador.querystring };
    },
  },
  push: vi.fn(),
}));

vi.mock('../lib/tocador/Tocador.svelte', () => ({
  getTocador: () => ({
    faixaId: '',
    tocando: false,
    tocarLista: vi.fn(),
    alternarReproducao: vi.fn(),
  }),
  setTocador: () => {},
}));

vi.mock('../lib/ipc/commands', () => ({
  catalogSearch: vi.fn(),
  catalogAlbum: vi.fn(),
  catalogArtist: vi.fn(),
  catalogPlaylist: vi.fn(),
}));

import { catalogSearch } from '../lib/ipc/commands';
import Search, {
  ESCOPOS_BUSCA,
  FILTROS_BUSCA,
  buscarCatalogo,
  descreverErroBusca,
  estadoBusca,
  estadoEscopoBusca,
  estadoFiltroBusca,
  rotuloDoEscopo,
  tiposDoFiltro,
} from './Search.svelte';
import type { CatalogDetailItem, CatalogResults, TrackSummary } from '../lib/ipc/types';

const fonte = readFileSync(new URL('./Search.svelte', import.meta.url), 'utf8');

function faixa(extra: Partial<TrackSummary> = {}): TrackSummary {
  return {
    trackId: 'trk-1',
    title: 'Faixa Um',
    artistName: 'Cantora Beta',
    durationMs: 180000,
    imageId: 'img/1',
    quality: 'LOSSLESS',
    explicit: false,
    artistId: 'art-9',
    albumId: 'alb-9',
    ...extra,
  };
}

function itemDetalhe(extra: Partial<CatalogDetailItem> = {}): CatalogDetailItem {
  return {
    type: 'album',
    id: 'alb-1',
    title: 'Álbum Um',
    subtitle: 'Artista Alfa',
    imageId: 'img/a',
    quality: 'LOSSLESS',
    durationMs: null,
    trackNumber: null,
    volumeNumber: null,
    releaseDate: null,
    itemCount: null,
    explicit: false,
    available: true,
    artistId: 'art-1',
    albumId: null,
    ...extra,
  };
}

function resultados(extra: Partial<CatalogResults> = {}): CatalogResults {
  return {
    tracks: [],
    albums: [],
    artists: [],
    playlists: [],
    top: null,
    images: null,
    totalTracks: 0,
    totalAlbums: 0,
    totalArtists: 0,
    totalPlaylists: 0,
    ...extra,
  };
}

function semearCompleto(): void {
  roteador.querystring = 'q=rock';
  estadoBusca.carregando = false;
  estadoBusca.erro = null;
  estadoBusca.resultados = resultados({
    artists: [itemDetalhe({ type: 'artist', id: 'art-1', title: 'Artista Alfa', subtitle: null, artistId: null })],
    albums: [itemDetalhe({ type: 'album', id: 'alb-1', title: 'Álbum Um' })],
    playlists: [itemDetalhe({ type: 'playlist', id: 'pl-1', title: 'Playlist Pop', artistId: null })],
    tracks: [faixa({ trackId: 'trk-1', title: 'Faixa Um' })],
  });
}

function corpo(): string {
  return render(Search).body;
}

function limpar(): void {
  roteador.querystring = '';
  estadoBusca.carregando = false;
  estadoBusca.erro = null;
  estadoBusca.resultados = null;
  estadoEscopoBusca.atual = 'catalog';
  estadoFiltroBusca.atual = 'tudo';
  vi.mocked(catalogSearch).mockReset();
}

beforeEach(limpar);
afterEach(limpar);

describe('busca vazia, carregando e erro', () => {
  it('convida a buscar quando não há termo', () => {
    const body = corpo();

    expect(body).toContain('Busque no catálogo');
    expect(body).toContain('Digite o nome de um artista, álbum, playlist ou faixa no campo de busca.');
    expect(body).toContain('Filtros');
  });

  it('convida a buscar na biblioteca quando o escopo é a biblioteca', () => {
    estadoEscopoBusca.atual = 'library';

    const body = corpo();

    expect(body).toContain('Busque na sua biblioteca');
    expect(body).toContain('que esteja na sua biblioteca');
  });

  it('mostra o controle de escopo como radiogroup com a opção ativa', () => {
    const body = corpo();

    expect(ESCOPOS_BUSCA.map((opcao) => opcao.rotulo)).toEqual(['Tudo', 'Minha biblioteca']);
    expect(body).toContain('role="radiogroup"');
    expect(body).toContain('aria-label="Escopo da busca"');
    expect(body).toContain('role="radio"');
    expect(body).toContain('aria-checked="true"');
    expect(body).toContain('aria-checked="false"');
    expect(body.match(/tabindex="0"/g)?.length ?? 0).toBeGreaterThanOrEqual(1);
    expect(rotuloDoEscopo('library')).toBe('Minha biblioteca');
    expect(rotuloDoEscopo('catalog')).toBe('Tudo');
  });

  it('anuncia o carregamento em região viva', () => {
    roteador.querystring = 'q=rock';
    estadoBusca.carregando = true;

    const body = corpo();

    expect(body).toContain('role="status"');
    expect(body).toContain('Buscando por');
  });

  it('mostra erro com ação de tentar de novo', () => {
    roteador.querystring = 'q=rock';
    estadoBusca.carregando = false;
    estadoBusca.erro = 'engine indisponível';

    const body = corpo();

    expect(body).toContain('role="alert"');
    expect(body).toContain('Não foi possível buscar');
    expect(body).toContain('engine indisponível');
    expect(body).toContain('Tentar de novo');
  });

  it('mostra erro próprio quando a biblioteca não responde', () => {
    roteador.querystring = 'q=rock';
    estadoEscopoBusca.atual = 'library';
    estadoBusca.erro = 'biblioteca ausente';

    const body = corpo();

    expect(body).toContain('Não foi possível buscar na sua biblioteca');
    expect(body).toContain('biblioteca ausente');
  });

  it('mostra vazio próprio quando nada volta do catálogo', () => {
    roteador.querystring = 'q=zzz';
    estadoBusca.resultados = resultados();

    const body = corpo();

    expect(body).toContain('Nenhum resultado encontrado');
    expect(body).toContain('Nada encontrado para “zzz”.');
  });

  it('mostra vazio próprio da biblioteca', () => {
    roteador.querystring = 'q=zzz';
    estadoEscopoBusca.atual = 'library';
    estadoBusca.resultados = resultados();

    const body = corpo();

    expect(body).toContain('Nada na sua biblioteca para “zzz”.');
  });
});

describe('renderização dos resultados', () => {
  it('exibe as quatro seções com tudo ativo', () => {
    semearCompleto();

    const body = corpo();

    expect(body).toContain('aria-label="Artistas"');
    expect(body).toContain('aria-label="Álbuns"');
    expect(body).toContain('aria-label="Playlists"');
    expect(body).toContain('aria-label="Faixas"');
    expect(body).toContain('Artista Alfa');
    expect(body).toContain('Álbum Um');
    expect(body).toContain('Playlist Pop');
    expect(body).toContain('Faixa Um');
    expect(body).toContain('Cantora Beta');
  });

  it('oferece os cinco filtros com o ativo pressionado', () => {
    semearCompleto();

    const body = corpo();

    expect(FILTROS_BUSCA.map((opcao) => opcao.rotulo)).toEqual([
      'Tudo',
      'Artistas',
      'Álbuns',
      'Playlists',
      'Faixas',
    ]);
    for (const opcao of FILTROS_BUSCA) {
      expect(body).toContain(opcao.rotulo);
    }
    expect(body).toContain('role="group"');
    expect(body).toContain('aria-label="Filtros"');
    expect(body).toContain('aria-pressed="true"');
    expect(body.match(/aria-pressed="false"/g)).toHaveLength(4);
  });

  it('tripwire: os filtros usam os tipos plurais do contrato', () => {
    expect(fonte).toContain("return ['artists']");
    expect(fonte).toContain("return ['albums']");
    expect(fonte).toContain("return ['playlists']");
    expect(fonte).toContain("return ['tracks']");
  });
});

describe('filtragem por categoria', () => {
  it('mostra só artistas quando o filtro é artistas', () => {
    semearCompleto();
    estadoFiltroBusca.atual = 'artists';

    const body = corpo();

    expect(body).toContain('Artista Alfa');
    expect(body).toContain('aria-label="Artistas"');
    expect(body).not.toContain('aria-label="Álbuns"');
    expect(body).not.toContain('aria-label="Playlists"');
    expect(body).not.toContain('aria-label="Faixas"');
    expect(body).not.toContain('Faixa Um');
  });

  it('mostra só álbuns quando o filtro é álbuns', () => {
    semearCompleto();
    estadoFiltroBusca.atual = 'albums';

    const body = corpo();

    expect(body).toContain('Álbum Um');
    expect(body).toContain('aria-label="Álbuns"');
    expect(body).not.toContain('aria-label="Artistas"');
    expect(body).not.toContain('aria-label="Playlists"');
    expect(body).not.toContain('aria-label="Faixas"');
  });

  it('mostra só playlists quando o filtro é playlists', () => {
    semearCompleto();
    estadoFiltroBusca.atual = 'playlists';

    const body = corpo();

    expect(body).toContain('Playlist Pop');
    expect(body).toContain('aria-label="Playlists"');
    expect(body).not.toContain('aria-label="Artistas"');
    expect(body).not.toContain('aria-label="Álbuns"');
    expect(body).not.toContain('aria-label="Faixas"');
  });

  it('mostra só faixas quando o filtro é faixas', () => {
    semearCompleto();
    estadoFiltroBusca.atual = 'tracks';

    const body = corpo();

    expect(body).toContain('Faixa Um');
    expect(body).toContain('Cantora Beta');
    expect(body).toContain('aria-label="Faixas"');
    expect(body).not.toContain('aria-label="Artistas"');
    expect(body).not.toContain('aria-label="Álbuns"');
    expect(body).not.toContain('aria-label="Playlists"');
    expect(body).not.toContain('Artista Alfa');
  });
});

describe('abertura de detalhe', () => {
  it('navega pelo hash com tipo e abre faixa dentro do álbum', () => {
    expect(fonte).toContain('#/detail/');
    expect(fonte).toContain('encodeURIComponent(itemId)');
    expect(fonte).toContain('?tipo=${itemTipo}');
    expect(fonte).toContain('destinoFaixaNoAlbum(albumId, itemId)');
    expect(fonte).toContain('aoAbrirItem={abrirItem}');
  });

  it('toca capa e faixa pelo tocador sem sair da busca', () => {
    expect(fonte).toContain('tocarItem');
    expect(fonte).toContain('tocarFaixaBusca');
    expect(fonte).toContain('tocador.tocarLista(');
    expect(fonte).toContain('alternarReproducao');
    expect(fonte).toContain('catalogArtist');
    expect(fonte).toContain('catalogAlbum');
    expect(fonte).toContain('catalogPlaylist');
  });
});

describe('comando de busca', () => {
  it('mapeia cada filtro para os tipos plurais do contrato search_types', () => {
    expect(tiposDoFiltro('tudo')).toBeUndefined();
    expect(tiposDoFiltro('artists')).toEqual(['artists']);
    expect(tiposDoFiltro('albums')).toEqual(['albums']);
    expect(tiposDoFiltro('playlists')).toEqual(['playlists']);
    expect(tiposDoFiltro('tracks')).toEqual(['tracks']);
  });

  it('descreve a falha do endpoint com mensagem amigável', () => {
    expect(descreverErroBusca({ message: 'Falha de rede' })).toBe('Falha de rede');
    expect(descreverErroBusca(null)).toBe('O catálogo não respondeu à busca.');
  });

  it('pede só faixas ao endpoint quando o filtro é faixas', async () => {
    estadoFiltroBusca.atual = 'tracks';
    vi.mocked(catalogSearch).mockResolvedValueOnce(resultados());

    await buscarCatalogo('rock', 'catalog', 'tracks');

    expect(vi.mocked(catalogSearch)).toHaveBeenCalledWith('rock', 'catalog', ['tracks']);
    expect(estadoBusca.carregando).toBe(false);
    expect(estadoBusca.erro).toBeNull();
  });

  it('pede tudo sem tipos quando o filtro é tudo', async () => {
    vi.mocked(catalogSearch).mockResolvedValueOnce(resultados());

    await buscarCatalogo('rock', 'catalog', 'tudo');

    expect(vi.mocked(catalogSearch)).toHaveBeenCalledWith('rock', 'catalog', undefined);
  });

  it('envia o escopo da biblioteca como intenção 1:1 ao core', async () => {
    vi.mocked(catalogSearch).mockResolvedValueOnce(resultados());

    await buscarCatalogo('rock', 'library', 'tudo');

    expect(vi.mocked(catalogSearch)).toHaveBeenCalledWith('rock', 'library', undefined);
  });

  it('limpa o estado sem chamar o endpoint quando o termo esvazia', async () => {
    estadoBusca.resultados = resultados({ tracks: [faixa()] });

    await buscarCatalogo('   ', 'catalog', 'tudo');

    expect(vi.mocked(catalogSearch)).not.toHaveBeenCalled();
    expect(estadoBusca.resultados).toBeNull();
    expect(estadoBusca.erro).toBeNull();
    expect(estadoBusca.carregando).toBe(false);
  });

  it('ignora respostas atrasadas de buscas anteriores', async () => {
    let liberarPrimeira!: (valor: CatalogResults) => void;
    vi.mocked(catalogSearch).mockImplementationOnce(
      () =>
        new Promise<CatalogResults>((resolver) => {
          liberarPrimeira = resolver;
        }),
    );
    vi.mocked(catalogSearch).mockImplementationOnce(() =>
      Promise.resolve(resultados({ tracks: [faixa({ trackId: 'trk-b', title: 'Faixa B' })] })),
    );

    const primeira = buscarCatalogo('ro', 'catalog', 'tudo');
    const segunda = buscarCatalogo('rock', 'catalog', 'tudo');
    await segunda;
    liberarPrimeira(resultados({ tracks: [faixa({ trackId: 'trk-a', title: 'Faixa A' })] }));
    await primeira;

    expect(estadoBusca.resultados?.tracks[0]?.trackId).toBe('trk-b');
  });

  it('guarda o erro quando o endpoint falha', async () => {
    vi.mocked(catalogSearch).mockRejectedValueOnce(new Error('engine caiu'));

    await buscarCatalogo('rock', 'catalog', 'tudo');

    expect(estadoBusca.resultados).toBeNull();
    expect(estadoBusca.erro).toBe('engine caiu');
    expect(estadoBusca.carregando).toBe(false);
  });
});
