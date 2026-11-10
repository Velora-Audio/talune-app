import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { LibraryItem, LibraryRecentAlbumEntry } from '../lib/ipc/types';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ emit: vi.fn(), listen: vi.fn() }));
vi.mock('../lib/tocador/Tocador.svelte', () => ({
  getTocador: () => ({ faixaId: '', tocando: false, alternarReproducao: async () => undefined, tocarLista: async () => true }),
  setTocador: () => undefined,
}));

import { recentesAlbum } from '../lib/recentesAlbum.svelte';
import type { ItemTrilho } from '../components/comum/Trilho.svelte';
import Library, {
  carregarGrupoHub,
  carregarHub,
  definirColecao,
  descreverErroBiblioteca,
  descreverEstatisticas,
  estadoHub,
  GRUPOS_HUB,
  itemDaBiblioteca,
  LIMITE_CARROSSEL,
  ORDENACOES,
  rotuloTotal,
} from './Library.svelte';

const fonte = readFileSync(new URL('./Library.svelte', import.meta.url), 'utf8');

function item(extra: Partial<LibraryItem> = {}): LibraryItem {
  return {
    type: 'album',
    id: 'album-1',
    title: 'Álbum Um',
    subtitle: 'Artista Alfa',
    imageId: 'alb/1',
    durationMs: null,
    explicit: false,
    quality: 'LOSSLESS',
    qualityTier: 'lossless',
    releaseDate: null,
    itemCount: 10,
    trackNumber: null,
    volumeNumber: null,
    artistId: 'artista-1',
    albumId: null,
    ...extra,
  };
}

function trilho(extra: Partial<ItemTrilho> = {}): ItemTrilho {
  return {
    id: 'album-1',
    titulo: 'Álbum Um',
    subtitulo: 'Artista Alfa',
    imagemId: 'alb/1',
    tipo: 'album',
    tier: 'lossless',
    artistaId: 'artista-1',
    albumId: null,
    explicito: false,
    ...extra,
  };
}

function entrada(extra: Partial<LibraryRecentAlbumEntry> = {}): LibraryRecentAlbumEntry {
  return {
    album: item(),
    albumSaved: true,
    addedAt: 1_760_000_000_000,
    ...extra,
  };
}

function repousarHub(): void {
  for (const grupo of GRUPOS_HUB) {
    if (grupo.kind === null) continue;
    estadoHub[grupo.kind] = { itens: [], carregando: false, erro: null, offline: false };
  }
  recentesAlbum.entradas = [];
  recentesAlbum.total = 0;
  recentesAlbum.carregando = false;
  recentesAlbum.carregandoMais = false;
  recentesAlbum.erro = null;
  recentesAlbum.offline = false;
}

beforeEach(() => {
  invoke.mockReset();
  repousarHub();
});

describe('definição da coleção', () => {
  it('mapeia as quatro areas reais para o kind do contrato', () => {
    expect(definirColecao('albuns')).toMatchObject({ kind: 'albums', rotulo: 'Álbuns' });
    expect(definirColecao('artistas')).toMatchObject({ kind: 'artists', rotulo: 'Artistas' });
    expect(definirColecao('faixas')).toMatchObject({ kind: 'tracks', rotulo: 'Faixas' });
    expect(definirColecao('playlists')).toMatchObject({ kind: 'playlists', rotulo: 'Playlists' });
  });

  it('slug desconhecido cai em Álbuns, sem inventar uma coleção', () => {
    expect(definirColecao('desconhecida').kind).toBe('albums');
  });

  it('as areas sem contrato ficam em construção, sem dado simulado', () => {
    for (const slug of ['videos', 'compras', 'salvar', 'baixados']) {
      const definicao = definirColecao(slug);
      expect(definicao.kind).toBeNull();
      expect(definicao.modo).toBe('wip');
    }
  });
});

describe('ordenação da coleção', () => {
  it('usa exatamente os sorts do contrato', () => {
    expect(ORDENACOES.map((opcao) => opcao.id)).toEqual([
      'added',
      'alphabetical',
      'release',
      'artist',
    ]);
  });
});

describe('texto da coleção', () => {
  it('conta o total devolvido pelo contrato', () => {
    expect(rotuloTotal(0)).toBe('0 itens');
    expect(rotuloTotal(1)).toBe('1 item');
    expect(rotuloTotal(224)).toBe('224 itens');
  });

  it('mostra as estatísticas devolvidas pelo sync', () => {
    expect(
      descreverEstatisticas({ tracks: 213, albums: 224, artists: 261, playlists: 11 }),
    ).toContain('213 faixas');
    expect(
      descreverEstatisticas({ tracks: 213, albums: 224, artists: 261, playlists: 11 }),
    ).toContain('261 artistas');
  });

  it('usa a mensagem do erro do shell quando existe', () => {
    expect(descreverErroBiblioteca({ message: 'engine fora do ar' })).toBe('engine fora do ar');
    expect(descreverErroBiblioteca(null)).toContain('biblioteca');
  });
});

describe('grupos da hub', () => {
  it('lista cinco carrosséis na ordem do dono, cada um com o ver-mais da listagem', () => {
    expect(GRUPOS_HUB.map((grupo) => grupo.id)).toEqual([
      'recentes',
      'artistas',
      'albuns',
      'faixas',
      'playlists',
    ]);
    expect(GRUPOS_HUB.map((grupo) => grupo.rotaTudo)).toEqual([
      '#/library/recentes',
      '#/library/artistas/tudo',
      '#/library/albuns/tudo',
      '#/library/faixas/tudo',
      '#/library/playlists/tudo',
    ]);
  });

  it('o ver-mais de cada grupo aponta para coleção, nunca para /TUDO', () => {
    for (const grupo of GRUPOS_HUB) {
      expect(grupo.rotaTudo).toMatch(/^#\/library\//);
      expect(grupo.rotaTudo).not.toContain('TUDO');
    }
  });

  it('o carrossel usa limite pequeno, com o recente vindo do método próprio', () => {
    expect(LIMITE_CARROSSEL).toBe(10);
    expect(GRUPOS_HUB.find((grupo) => grupo.id === 'recentes')?.kind).toBeNull();
  });

  it('mapeia o item do contrato para o trilho sem inventar campo', () => {
    expect(itemDaBiblioteca(item())).toEqual(trilho());
  });
});

describe('hub da coleção em carrosséis', () => {
  it('sem slug, a página é a hub e não a coleção de Álbuns', () => {
    expect(fonte).toContain("const definicao = $derived(slug === '' ? null : definirColecao(slug))");
    expect(fonte).toContain('tl-visualmente-oculto');
    expect(fonte).toContain('data-focus-key="route-library"');
  });

  it('cada grupo vira um trilho com setas e ver-mais, sem título nem subtítulo visíveis', () => {
    expect(fonte).toContain('Trilho');
    expect(fonte).toContain('tituloVisivel={false}');
    expect(fonte).toContain('verTudo');
    expect(fonte).not.toContain('grade-atalhos');
  });

  it('o recente usa o estado compartilhado de adições e os demais usam library_query com sort added', () => {
    expect(fonte).toContain('recentesAlbum.carregarPrimeira()');
    expect(fonte).toContain('itemDoRecente');
    expect(fonte).toContain('rotaDoAlbumRecente');
    expect(fonte).toContain('libraryQuery');
    expect(fonte).toContain("sort: 'added'");
    expect(fonte).toContain('LIMITE_CARROSSEL');
    expect(fonte).not.toContain('colecoesDaHub');
    expect(fonte).not.toContain('libraryStats');
  });

  it('reaproveita estados honestos e o ver-mais do componente VerTudo', () => {
    expect(fonte).toContain('Esqueleto');
    expect(fonte).toContain('Falha');
    expect(fonte).toContain('Vazio');
    expect(fonte).toContain('/library/artistas/tudo');
    expect(fonte).toContain("href=\"#/library/mixes\"");
  });

  it('a hub não simula item nem usa HTML cru', () => {
    expect(fonte).not.toContain('{@html}');
    expect(fonte).not.toContain('dados falsos');
  });

  it('renderiza os cinco carrosséis com ver-mais e mixes, sem grade de atalhos', () => {
    estadoHub.artists.itens = [trilho({ id: 'art-1', titulo: 'Artista Um', tipo: 'artist' })];
    estadoHub.albums.itens = [trilho()];
    estadoHub.tracks.itens = [trilho({ id: 'faixa-1', titulo: 'Faixa Um', tipo: 'track' })];
    estadoHub.playlists.itens = [trilho({ id: 'pl-1', titulo: 'Playlist Um', tipo: 'playlist' })];
    recentesAlbum.entradas = [entrada()];
    recentesAlbum.total = 1;

    const { body } = render(Library, { props: { params: {} } });

    expect(body).toContain('data-focus-key="route-library"');
    expect(body).toContain('class="tl-visualmente-oculto"');
    expect(body).toContain('Adições recentes');
    expect(body).toContain('href="#/library/artistas/tudo"');
    expect(body).toContain('href="#/library/mixes"');
    expect(body).toContain('>Ver tudo<');
    expect(body).not.toContain('grade-atalhos');
    expect(body).not.toContain('class="descricao"');
  });
});

describe('carga dos carrosséis', () => {
  it('consulta os quatro kinds em paralelo, com limite do carrossel e sort added', async () => {
    invoke.mockImplementation(async (_comando: unknown, params: Record<string, unknown>) =>
      Promise.resolve({ items: [item({ id: `${params['kind']}-1` })], total: 1 }),
    );

    await carregarHub();

    for (const kind of ['artists', 'albums', 'tracks', 'playlists']) {
      expect(invoke).toHaveBeenCalledWith('library_query', {
        kind,
        limit: LIMITE_CARROSSEL,
        offset: 0,
        sort: 'added',
      });
      expect(estadoHub[kind as keyof typeof estadoHub].itens).toHaveLength(1);
    }
  });

  it('a falha de um grupo não derruba os outros carrosséis', async () => {
    invoke.mockImplementation(async (_comando: unknown, params: Record<string, unknown>) => {
      if (params['kind'] === 'artists') throw new Error('engine fora do ar');
      return Promise.resolve({ items: [item({ id: `${params['kind']}-1` })], total: 1 });
    });

    await carregarHub();

    expect(estadoHub.artists.erro).toBe('engine fora do ar');
    expect(estadoHub.artists.itens).toHaveLength(0);
    expect(estadoHub.albums.itens).toHaveLength(1);
    expect(estadoHub.albums.erro).toBeNull();
  });

  it('recarrega um grupo sozinho para o tentar de novo', async () => {
    invoke.mockResolvedValue({ items: [item()], total: 1 });

    await carregarGrupoHub('albums');

    expect(invoke).toHaveBeenCalledTimes(1);
    expect(invoke).toHaveBeenCalledWith('library_query', {
      kind: 'albums',
      limit: LIMITE_CARROSSEL,
      offset: 0,
      sort: 'added',
    });
  });
});

describe('tela da coleção', () => {
  it('consulta por kind, sort e offset e carrega a próxima página', () => {
    expect(fonte).toContain('libraryQuery({ kind, limit: LIMITE, offset: 0, sort })');
    expect(fonte).toContain('offset: itens.length');
    expect(fonte).toContain('pagina.total');
    expect(fonte).toContain('Carregar mais');
  });

  it('sincroniza e mostra as estatísticas devolvidas', () => {
    expect(fonte).toContain("librarySync('full')");
    expect(fonte).toContain('descreverEstatisticas');
    expect(fonte).toContain('role="status"');
  });

  it('tocar faixa da coleção envia a origem da biblioteca', () => {
    expect(fonte).toContain("kind: 'library'");
    expect(fonte).toContain("title: 'Músicas'");
  });

  it('trata carregando, erro e vazio sem simular item', () => {
    expect(fonte).toContain('Carregando…');
    expect(fonte).toContain('Esqueleto');
    expect(fonte).toContain('Falha');
    expect(fonte).toContain('Nada por aqui');
    expect(fonte).toContain('Em construção');
  });

  it('não usa HTML cru nem comentário novo', () => {
    expect(fonte).not.toContain('{@html}');
  });
});
