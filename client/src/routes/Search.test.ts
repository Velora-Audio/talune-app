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

import { push } from 'svelte-spa-router';
import { catalogSearch } from '../lib/ipc/commands';
import { ESCOPOS_BUSCA, rotuloDoEscopo } from '../lib/busca/escopoBusca.svelte';
import Search, {
  FILTROS_BUSCA,
  buscarCatalogo,
  descreverErroBusca,
  estadoBusca,
  filtroDoTipo,
  opcaoDoFiltro,
  urlDaBusca,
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
    description: null,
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
  estadoBusca.offline = false;
  estadoBusca.exigeLogin = false;
  estadoBusca.resultados = null;
  vi.mocked(catalogSearch).mockReset();
  vi.mocked(push).mockReset();
}

beforeEach(limpar);
afterEach(limpar);

describe('título da página', () => {
  it('vai direto ao conteúdo, com h1 só para leitor de tela e foco da rota', () => {
    semearCompleto();

    const body = corpo();

    expect(body).toContain(
      '<h1 id="search-title" class="tl-visualmente-oculto" data-focus-key="route-search" tabindex="-1">Busca</h1>',
    );
    expect(body.match(/<h1/g)).toHaveLength(1);
    expect(body).not.toContain('Resultados para');
    expect(body).not.toContain('class="chamada');
  });
});

describe('busca vazia, carregando e erro', () => {
  it('convida a buscar quando não há termo', () => {
    const body = corpo();

    expect(body).toContain('Busque no catálogo');
    expect(body).toContain('Digite o nome de um artista, álbum, playlist ou faixa no campo de busca.');
    expect(body).toContain('Filtros');
  });

  it('convida a buscar na biblioteca quando a querystring traz escopo=library', () => {
    roteador.querystring = 'escopo=library';

    const body = corpo();

    expect(body).toContain('Busque na sua biblioteca');
    expect(body).toContain('que esteja na sua biblioteca');
  });

  it('mostra o controle de escopo como radiogroup "Buscar em" com a opção ativa', () => {
    const body = corpo();

    expect(ESCOPOS_BUSCA.map((opcao) => opcao.rotulo)).toEqual(['Catálogo', 'Minha biblioteca']);
    expect(body).toContain('role="radiogroup"');
    expect(body).toContain('aria-label="Buscar em"');
    expect(body).not.toContain('aria-label="Escopo da busca"');
    expect(body).toContain('role="radio"');
    expect(body).toMatch(/aria-checked="true"[^>]*>Catálogo</);
    expect(body).toMatch(/aria-checked="false"[^>]*>Minha biblioteca</);
    expect(rotuloDoEscopo('library')).toBe('Minha biblioteca');
    expect(rotuloDoEscopo('catalog')).toBe('Catálogo');
  });

  it('lê o escopo da querystring e marca a opção da biblioteca', () => {
    roteador.querystring = 'escopo=library';

    const body = corpo();

    expect(body).toMatch(/aria-checked="true"[^>]*>Minha biblioteca</);
    expect(body).toMatch(/aria-checked="false"[^>]*>Catálogo</);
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
    roteador.querystring = 'q=rock&escopo=library';
    estadoBusca.erro = 'biblioteca ausente';

    const body = corpo();

    expect(body).toContain('Não foi possível buscar na sua biblioteca');
    expect(body).toContain('biblioteca ausente');
  });

  it('sem sessão na biblioteca mostra o convite de login, sem falha técnica', () => {
    roteador.querystring = 'q=rock&escopo=library';
    estadoBusca.exigeLogin = true;

    const body = corpo();

    expect(body).toContain('Entre para sincronizar sua coleção');
    expect(body).toContain('href="#/auth"');
    expect(body).not.toContain('Tentar de novo');
  });

  it('mostra o estado offline com a mensagem real do engine', () => {
    roteador.querystring = 'q=rock';
    estadoBusca.erro = 'engine_unavailable: taluned-win não está rodando';
    estadoBusca.offline = true;

    const body = corpo();

    expect(body).toContain('role="alert"');
    expect(body).toContain('data-offline');
    expect(body).toContain('Engine indisponível');
    expect(body).toContain('taluned-win não está rodando');
    expect(body).toContain('Tentar de novo');
  });

  it('mostra vazio próprio quando nada volta do catálogo', () => {
    roteador.querystring = 'q=zzz';
    estadoBusca.resultados = resultados();

    const body = corpo();

    expect(body).toContain('Nenhum resultado encontrado');
    expect(body).toContain('Nada encontrado para “zzz”.');
  });

  it('mostra vazio próprio da biblioteca', () => {
    roteador.querystring = 'q=zzz&escopo=library';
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

  it('oferece os cinco filtros como tablist com a aba ativa selecionada', () => {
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
    expect(body).toContain('role="tablist"');
    expect(body).toContain('aria-label="Filtros"');
    expect(body).toContain('role="tab"');
    expect(body).toContain('aria-selected="true"');
    expect(body.match(/aria-selected="false"/g)).toHaveLength(4);
    expect(body).toContain('aria-controls="busca-painel"');
    expect(body).toContain('role="tabpanel"');
  });

  it('mostra a contagem de cada categoria devolvida pelo core', () => {
    semearCompleto();
    estadoBusca.resultados = resultados({
      artists: [itemDetalhe({ type: 'artist', id: 'art-1' }), itemDetalhe({ type: 'artist', id: 'art-2' })],
      albums: [itemDetalhe({ type: 'album', id: 'alb-1' })],
      tracks: [faixa()],
    });

    const body = corpo();

    expect(body).toContain('aria-label="Tudo: 4 resultados"');
    expect(body).toContain('aria-label="Artistas: 2 resultados"');
    expect(body).toContain('aria-label="Álbuns: 1 resultado"');
    expect(body).toContain('aria-label="Playlists: nenhum resultado"');
    expect(body).toContain('aria-label="Faixas: 1 resultado"');
  });

  it('tripwire: não existe filtragem por {@html} nem tipo local do protocolo', () => {
    expect(fonte).not.toContain('{@html}');
    expect(fonte).toContain("parametros.set('tipo'");
  });
});

describe('filtragem por categoria', () => {
  it('lê o filtro da querystring e valida contra o contrato', () => {
    expect(filtroDoTipo('artists')).toBe('artists');
    expect(filtroDoTipo('albums')).toBe('albums');
    expect(filtroDoTipo('playlists')).toBe('playlists');
    expect(filtroDoTipo('tracks')).toBe('tracks');
    expect(filtroDoTipo('tudo')).toBe('tudo');
    expect(filtroDoTipo(null)).toBe('tudo');
    expect(filtroDoTipo('album')).toBe('tudo');
    expect(opcaoDoFiltro('artists').rotulo).toBe('Artistas');
  });

  it('monta a querystring com q, tipo e escopo, sem repetir os padrões', () => {
    expect(urlDaBusca('rock', 'artists', 'catalog')).toBe('/search?q=rock&tipo=artists');
    expect(urlDaBusca('rock', 'tudo', 'library')).toBe('/search?q=rock&escopo=library');
    expect(urlDaBusca('rock', 'tracks', 'library')).toBe('/search?q=rock&tipo=tracks&escopo=library');
    expect(urlDaBusca('  rock  ', 'tudo', 'catalog')).toBe('/search?q=rock');
    expect(urlDaBusca('', 'albums', 'catalog')).toBe('/search?tipo=albums');
    expect(urlDaBusca('', 'tudo', 'catalog')).toBe('/search');
    expect(urlDaBusca('a b', 'tracks', 'catalog')).toBe('/search?q=a+b&tipo=tracks');
  });

  it('mostra só artistas quando o filtro é artistas', () => {
    semearCompleto();
    roteador.querystring = 'q=rock&tipo=artists';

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
    roteador.querystring = 'q=rock&tipo=albums';

    const body = corpo();

    expect(body).toContain('Álbum Um');
    expect(body).toContain('aria-label="Álbuns"');
    expect(body).not.toContain('aria-label="Artistas"');
    expect(body).not.toContain('aria-label="Playlists"');
    expect(body).not.toContain('aria-label="Faixas"');
  });

  it('mostra só playlists quando o filtro é playlists', () => {
    semearCompleto();
    roteador.querystring = 'q=rock&tipo=playlists';

    const body = corpo();

    expect(body).toContain('Playlist Pop');
    expect(body).toContain('aria-label="Playlists"');
    expect(body).not.toContain('aria-label="Artistas"');
    expect(body).not.toContain('aria-label="Álbuns"');
    expect(body).not.toContain('aria-label="Faixas"');
  });

  it('mostra só faixas quando o filtro é faixas', () => {
    semearCompleto();
    roteador.querystring = 'q=rock&tipo=tracks';

    const body = corpo();

    expect(body).toContain('Faixa Um');
    expect(body).toContain('Cantora Beta');
    expect(body).toContain('aria-label="Faixas"');
    expect(body).not.toContain('aria-label="Artistas"');
    expect(body).not.toContain('aria-label="Álbuns"');
    expect(body).not.toContain('aria-label="Playlists"');
    expect(body).not.toContain('Artista Alfa');
  });

  it('tem estado vazio próprio por categoria', () => {
    semearCompleto();
    estadoBusca.resultados = resultados({
      artists: [itemDetalhe({ type: 'artist', id: 'art-1' })],
    });
    roteador.querystring = 'q=rock&tipo=playlists';

    const body = corpo();

    expect(body).toContain('Nenhuma playlist encontrada');
    expect(body).toContain('Nada encontrado para “rock” em playlists.');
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

describe('escopo trocado na página', () => {
  it('lê o escopo da querystring, nunca de estado compartilhado', () => {
    expect(fonte).toContain("const escopo = $derived(escopoValido(new URLSearchParams(router.querystring ?? '').get('escopo')))");
    expect(fonte).not.toContain('estadoEscopoBusca');
  });

  it('trocar o escopo zera os resultados antes do push e mantém q e tipo na URL', () => {
    const inicio = fonte.indexOf('function trocarEscopo');
    const bloco = fonte.slice(inicio, fonte.indexOf('function navegarEscopos'));

    expect(inicio).toBeGreaterThan(-1);
    expect(bloco).toContain('estadoBusca.resultados = null');
    expect(bloco.indexOf('estadoBusca.resultados = null')).toBeLessThan(bloco.indexOf('push('));
    expect(bloco).toContain('urlDaBusca(termo, filtro, escolhido)');
  });

  it('a página não reexporta o estado que não existe mais', () => {
    expect(fonte).not.toContain('export { ESCOPOS_BUSCA');
    expect(fonte).not.toContain('estadoEscopoBusca');
  });
});

describe('comando de busca', () => {
  it('descreve a falha do endpoint com mensagem amigável', () => {
    expect(descreverErroBusca({ message: 'Falha de rede' })).toBe('Falha de rede');
    expect(descreverErroBusca(null)).toBe('O catálogo não respondeu à busca.');
  });

  it('pede todas as categorias numa busca só, sem types', async () => {
    vi.mocked(catalogSearch).mockResolvedValueOnce(resultados());

    await buscarCatalogo('rock', 'catalog');

    expect(vi.mocked(catalogSearch)).toHaveBeenCalledWith('rock', 'catalog');
    expect(estadoBusca.carregando).toBe(false);
    expect(estadoBusca.erro).toBeNull();
  });

  it('envia o escopo da biblioteca como intenção 1:1 ao core', async () => {
    vi.mocked(catalogSearch).mockResolvedValueOnce(resultados());

    await buscarCatalogo('rock', 'library');

    expect(vi.mocked(catalogSearch)).toHaveBeenCalledWith('rock', 'library');
  });

  it('limpa o estado sem chamar o endpoint quando o termo esvazia', async () => {
    estadoBusca.resultados = resultados({ tracks: [faixa()] });

    await buscarCatalogo('   ', 'catalog');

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

    const primeira = buscarCatalogo('ro', 'catalog');
    const segunda = buscarCatalogo('rock', 'catalog');
    await segunda;
    liberarPrimeira(resultados({ tracks: [faixa({ trackId: 'trk-a', title: 'Faixa A' })] }));
    await primeira;

    expect(estadoBusca.resultados?.tracks[0]?.trackId).toBe('trk-b');
  });

  it('guarda o erro quando o endpoint falha', async () => {
    vi.mocked(catalogSearch).mockRejectedValueOnce(new Error('engine caiu'));

    await buscarCatalogo('rock', 'catalog');

    expect(estadoBusca.resultados).toBeNull();
    expect(estadoBusca.erro).toBe('engine caiu');
    expect(estadoBusca.carregando).toBe(false);
  });
});

describe('top-hit', () => {
  it('renderiza o melhor resultado como cartão-destaque antes das listas', () => {
    semearCompleto();
    estadoBusca.resultados = resultados({
      artists: [itemDetalhe({ type: 'artist', id: 'art-1', title: 'Artista Alfa', subtitle: null, artistId: null })],
      top: itemDetalhe({ type: 'artist', id: 'art-top', title: 'Artista Top', subtitle: null, artistId: null }),
    });

    const body = corpo();

    expect(body).toContain('Melhor resultado');
    expect(body).toContain('Artista Top');
    expect(body.indexOf('Melhor resultado')).toBeLessThan(body.indexOf('aria-label="Artistas"'));
  });

  it('não renderiza destaque quando não há top', () => {
    semearCompleto();

    expect(corpo()).not.toContain('Melhor resultado');
  });
});
