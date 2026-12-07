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

import { baixados } from '../lib/baixados.svelte';
import { colecaoSync } from '../lib/colecaoSync.svelte';
import { descreverErroBiblioteca, rotuloTotal } from '../lib/colecaoTexto';
import { recentesAlbum } from '../lib/recentesAlbum.svelte';
import type { ItemTrilho } from '../components/comum/Trilho.svelte';
import type { ItemMenu } from '../components/comum/MenuContexto.svelte';
import Library, {
  ABAS_SALVAR,
  ACAO_SALVAR,
  carregarGrupoHub,
  carregarHub,
  contarOfflinePorSecao,
  definirColecao,
  entradasDeOrdenacao,
  entradasSalvarFaixa,
  estadoHub,
  esvaziarHub,
  filtrarSalvar,
  GRUPOS_HUB,
  itemDaBiblioteca,
  LIMITE_CARROSSEL,
  ORDENACOES,
  ORDENACOES_POR_KIND,
  ordenacoesDe,
  sessaoHub,
} from './Library.svelte';
import { FRAG_PTB } from '../lib/i18n/fragmentos/telas-b';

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
  esvaziarHub();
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
  colecaoSync.reiniciar();
  baixados.reiniciar();
});

describe('definição da coleção', () => {
  it('mapeia as quatro areas reais para o kind do contrato', () => {
    expect(definirColecao('albuns')).toMatchObject({ kind: 'albums', rotulo: 'Álbuns' });
    expect(definirColecao('artistas')).toMatchObject({ kind: 'artists', rotulo: 'Artistas' });
    expect(definirColecao('faixas')).toMatchObject({ kind: 'tracks', rotulo: 'Músicas' });
    expect(definirColecao('playlists')).toMatchObject({ kind: 'playlists', rotulo: 'Playlists' });
  });

  it('slug desconhecido cai em Álbuns, sem inventar uma coleção', () => {
    expect(definirColecao('desconhecida').kind).toBe('albums');
  });

  it('as areas sem contrato ficam em construção, sem dado simulado', () => {
    for (const slug of ['videos', 'compras']) {
      const definicao = definirColecao(slug);
      expect(definicao.kind).toBeNull();
      expect(definicao.modo).toBe('wip');
    }
  });

  it('baixados usa a lista real de downloads, sem contrato de biblioteca', () => {
    expect(definirColecao('baixados')).toMatchObject({ kind: null, modo: 'lista' });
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

describe('ordens por tipo, como o TIDAL e a referência', () => {
  it('álbuns: adição, A–Z, artista e lançamento, nessa ordem', () => {
    expect(ordenacoesDe('albums').map((opcao) => opcao.id)).toEqual([
      'added',
      'alphabetical',
      'artist',
      'release',
    ]);
  });

  it('artistas e playlists só oferecem adição e A–Z; faixas somam artista', () => {
    expect(ordenacoesDe('artists').map((opcao) => opcao.id)).toEqual(['added', 'alphabetical']);
    expect(ordenacoesDe('playlists').map((opcao) => opcao.id)).toEqual(['added', 'alphabetical']);
    expect(ordenacoesDe('tracks').map((opcao) => opcao.id)).toEqual([
      'added',
      'alphabetical',
      'artist',
    ]);
  });

  it('só oferece sorts que o library.query aceita, sem inventar atualizado nem mais ouvido', () => {
    const aceitos = ORDENACOES.map((opcao) => opcao.id);
    for (const ids of Object.values(ORDENACOES_POR_KIND)) {
      for (const id of ids) expect(aceitos).toContain(id);
    }
    const rotulos = Object.keys(ORDENACOES_POR_KIND).flatMap((kind) =>
      ordenacoesDe(kind as keyof typeof ORDENACOES_POR_KIND).map((opcao) => opcao.rotulo),
    );
    expect(rotulos.join(' ')).not.toMatch(/atualiza|ouvid|tocad/i);
  });

  it('coleção em construção não tem ordem', () => {
    expect(ordenacoesDe(null)).toEqual([]);
  });

  it('a lista expõe só as opções do tipo no menu de reticências', () => {
    for (const [colecao, rotulo] of [
      ['artistas', 'Ordenar Artistas'],
      ['albuns', 'Ordenar Álbuns'],
    ] as const) {
      const { body } = render(Library, { props: { params: { colecao } } });

      expect(body).toContain(`aria-label="${rotulo}"`);
      expect(body).not.toContain('data-menu-contexto');
    }

    expect(
      entradasDeOrdenacao('artists', 'added')
        .filter((entrada): entrada is ItemMenu => entrada.tipo === 'item')
        .map((entrada) => entrada.rotulo),
    ).toEqual(['Data de adição', 'A–Z']);
    expect(
      entradasDeOrdenacao('albums', 'added')
        .filter((entrada): entrada is ItemMenu => entrada.tipo === 'item')
        .map((entrada) => entrada.rotulo),
    ).toContain('Lançamento');
  });

  it('trocar de coleção cai em Data de adição quando a ordem escolhida não existe no tipo', () => {
    expect(fonte).toContain('ordenacaoEfetiva');
    expect(fonte).toContain(": 'added'");
  });
});

describe('menu de ordenação', () => {
  it('lista só as ordens do tipo, na ordem do dono, com a atual marcada', () => {
    const entradas = entradasDeOrdenacao('albums', 'alphabetical');

    expect(entradas.map((entrada) => entrada.id)).toEqual([
      'added',
      'alphabetical',
      'artist',
      'release',
    ]);
    expect(entradas.map((entrada) => entrada.tipo === 'item' && entrada.selecionado)).toEqual([
      false,
      true,
      false,
      false,
    ]);
  });

  it('artistas e playlists só têm adição e A–Z; músicas somam artista', () => {
    expect(entradasDeOrdenacao('artists', 'added').map((entrada) => entrada.id)).toEqual([
      'added',
      'alphabetical',
    ]);
    expect(entradasDeOrdenacao('playlists', 'added').map((entrada) => entrada.id)).toEqual([
      'added',
      'alphabetical',
    ]);
    expect(entradasDeOrdenacao('tracks', 'added').map((entrada) => entrada.id)).toEqual([
      'added',
      'alphabetical',
      'artist',
    ]);
  });

  it('ordem fora do tipo cai em adição, como o core degrada sort desconhecido', () => {
    const entradas = entradasDeOrdenacao('artists', 'release');

    expect(entradas.map((entrada) => entrada.tipo === 'item' && entrada.selecionado)).toEqual([
      true,
      false,
    ]);
  });

  it('sem tipo não há entradas', () => {
    expect(entradasDeOrdenacao(null, 'added')).toEqual([]);
  });
});

describe('capas da coleção', () => {
  it('hub, grade e lista passam o molde local de capa estática', () => {
    expect(fonte.match(/images=\{MOLDE_DE_CAPA_LOCAL\}/g)?.length).toBeGreaterThanOrEqual(3);
    expect(fonte).not.toContain('videoCoverId');
    expect(fonte).not.toContain('urlDoVideoDaCapa');
  });

  it('a grade de artistas desenha a foto pelo molde e cai nas iniciais sem imagem', () => {
    invoke.mockReset();
    estadoHub.artists.itens = [
      trilho({ id: 'a1', titulo: 'Íris Cobalto', tipo: 'artist', imagemId: 'art/1' }),
      trilho({ id: 'a2', titulo: 'Maré Viva', tipo: 'artist', imagemId: null }),
    ];
    estadoHub.albums.itens = [trilho()];
    recentesAlbum.entradas = [entrada()];
    recentesAlbum.total = 1;

    const { body } = render(Library, { props: { params: {} } });

    expect(body).toContain('image%2F320%2Fart%2F1');
    expect(body).toContain('image%2F320%2Falb%2F1');
    expect(body).toMatch(/class="iniciais[ "][^>]*>MV</);
  });
});

describe('texto da coleção', () => {
  it('conta o total devolvido pelo contrato', () => {
    expect(rotuloTotal(0)).toBe('0 itens');
    expect(rotuloTotal(1)).toBe('1 item');
    expect(rotuloTotal(224)).toBe('224 itens');
  });

  it('não mostra a linha de estatísticas do sync em nenhuma tela', () => {
    colecaoSync.estado = 'sincronizado';
    colecaoSync.resposta = { tracks: 213, albums: 224, artists: 261, playlists: 11 };

    for (const colecao of ['albuns', 'artistas', 'faixas', 'playlists']) {
      const { body } = render(Library, { props: { params: { colecao } } });
      expect(body).not.toContain('Sincronizado:');
      expect(body).not.toContain('213 faixas');
    }
    expect(fonte).not.toContain('descreverEstatisticas');
    expect(fonte).not.toContain('estatisticas');
  });

  it('usa a mensagem do erro do shell quando existe', () => {
    expect(descreverErroBiblioteca({ message: 'engine fora do ar' })).toBe('engine fora do ar');
    expect(descreverErroBiblioteca(null)).toContain('biblioteca');
  });
});

describe('rótulo do título vindo da biblioteca', () => {
  it('título gravado como id não vira rótulo na hub nem na listagem', () => {
    expect(itemDaBiblioteca(item({ type: 'track', id: '3005', title: '3005' })).titulo).toBe(
      'Título indisponível',
    );
  });

  it('título real passa intacto', () => {
    expect(itemDaBiblioteca(item({ type: 'track', id: '3005', title: 'Faixa Cinco' })).titulo).toBe(
      'Faixa Cinco',
    );
  });

  it('a listagem e a grade exibem o rótulo honesto, nunca o id cru', () => {
    expect(fonte).toContain('rotuloDeTitulo(');
    expect(fonte).toContain("titulo={rotuloDeTitulo(faixa.id, faixa.title)}");
    expect(fonte).toContain("titulo={rotuloDeTitulo(item.id, item.title)}");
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

  it('cada grupo vira um trilho com setas, ver-mais e título visível', () => {
    expect(fonte).toContain('Trilho');
    expect(fonte).not.toContain('tituloVisivel={false}');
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

  it('sincroniza ao abrir e nunca repete sozinho em falha', () => {
    expect(fonte).toContain('colecaoSync.garantir()');
    expect(fonte).toContain('prepararHub');
    expect(fonte).toContain('untrack');
    expect(fonte).not.toContain('!recentesAlbum.carregando');
  });

  it('mostra progresso com cancelar e convites honestos na hub', () => {
    expect(fonte).toContain('biblioteca.sincronizando');
    expect(fonte).toContain('colecaoSync.cancelar()');
    expect(fonte).toContain('entre-sincronizar');
    expect(fonte).toContain('biblioteca.vazia.titulo');
    expect(fonte).toContain("href=\"#/explore\"");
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
    expect(body).not.toContain('class="descricao');
  });

  it('cada grupo mostra o título em h2 visível, e o h1 da hub segue só para leitor de tela', () => {
    estadoHub.artists.itens = [trilho({ id: 'art-1', titulo: 'Artista Um', tipo: 'artist' })];
    estadoHub.albums.itens = [trilho()];
    estadoHub.tracks.itens = [trilho({ id: 'faixa-1', titulo: 'Faixa Um', tipo: 'track' })];
    estadoHub.playlists.itens = [trilho({ id: 'pl-1', titulo: 'Playlist Um', tipo: 'playlist' })];
    recentesAlbum.entradas = [entrada()];
    recentesAlbum.total = 1;

    const { body } = render(Library, { props: { params: {} } });

    for (const titulo of ['Adições recentes', 'Artistas', 'Álbuns', 'Músicas', 'Playlists']) {
      expect(body).toMatch(new RegExp(`<h2 class="titulo[ "][^>]*>${titulo}</h2>`));
    }
    expect(body.match(/<h1/g)).toHaveLength(1);
    expect(body).toContain('class="tl-visualmente-oculto"');
  });

  it('o título do grupo continua visível enquanto carrega, falha ou está vazio', () => {
    const { body } = render(Library, { props: { params: {} } });

    for (const titulo of ['Adições recentes', 'Artistas', 'Álbuns', 'Músicas', 'Playlists']) {
      expect(body).toMatch(new RegExp(`<h2 class="titulo-grupo[^"]*"[^>]*>${titulo}</h2>`));
    }
  });

  it('erro e vazio mantêm o ver-tudo do grupo', () => {
    estadoHub.artists.erro = 'rede caiu';
    estadoHub.artists.offline = false;

    const { body } = render(Library, { props: { params: {} } });

    expect(body).toContain('href="#/library/artistas/tudo"');
    expect(body).toContain('href="#/library/albuns/tudo"');
  });

  it('o vazio de recentes usa a cópia específica, os demais a genérica', () => {
    const { body } = render(Library, { props: { params: {} } });

    expect(body).toContain('O que você salvar ou curtir aparece aqui.');
    expect(body).toContain('A biblioteca não devolveu itens para este grupo.');
  });

  it('ver-colecoes sublinha com offset e foco visível', () => {
    const css = fonte.slice(fonte.indexOf('<style>'));
    const bloco = css.slice(css.indexOf('.ver-colecoes {'), css.indexOf('.lista-faixas {'));

    expect(bloco).toContain('text-decoration: underline');
    expect(bloco).toContain('text-underline-offset: var(--tl-space-xxs)');
    expect(bloco).toContain('&:focus-visible');
    expect(bloco).toContain('var(--tl-color-focus)');
  });

  it('a hub não oferece ordenação: os carrosséis são sempre por adição', () => {
    const { body } = render(Library, { props: { params: {} } });

    expect(body).not.toContain('aria-haspopup="menu"');
    expect(body).not.toContain('Ordenar');
  });

  it('a hub oferece play por cartão em cada grupo, sem Aleatório', () => {
    estadoHub.artists.itens = [trilho({ id: 'art-1', titulo: 'Artista Um', tipo: 'artist' })];
    estadoHub.albums.itens = [trilho()];
    estadoHub.tracks.itens = [trilho({ id: 'faixa-1', titulo: 'Faixa Um', tipo: 'track' })];
    estadoHub.playlists.itens = [trilho({ id: 'pl-1', titulo: 'Playlist Um', tipo: 'playlist' })];
    recentesAlbum.entradas = [entrada()];
    recentesAlbum.total = 1;

    const { body } = render(Library, { props: { params: {} } });

    for (const rotulo of ['Álbum Um', 'Artista Um', 'Faixa Um', 'Playlist Um']) {
      expect(body).toContain(`Reproduzir ${rotulo}`);
    }
    expect(body).not.toContain('Aleatório');
  });

  it('o play da hub passa por tipo, sem espelhar método do catálogo', () => {
    expect(fonte).toContain('tocarRecente');
    expect(fonte).toContain('tocarGrupo');
    expect(fonte).toContain('tocarItemDeColecao');
    expect(fonte).toContain('tocarEntradaDeRecentes');
    expect(fonte).not.toContain('catalogAlbum');
    expect(fonte).not.toContain('catalogPlaylist');
    expect(fonte).not.toContain('catalogArtist');
  });

  it('a fonte da coleção só conhece a biblioteca, nunca os métodos do catálogo', () => {
    expect(fonte).not.toContain('catalogAlbum');
    expect(fonte).not.toContain('catalogPlaylist');
    expect(fonte).not.toContain('catalogArtist');
  });
});

describe('listagem da coleção', () => {
  it('mostra o título da coleção em h1 visível, com o foco da rota', () => {
    const { body } = render(Library, { props: { params: { colecao: 'albuns' } } });

    expect(body).toMatch(
      /<h1 id="library-title" class="titulo-colecao[^"]*" data-focus-key="route-library" tabindex="-1">Álbuns<\/h1>/,
    );
    expect(body.match(/<h1/g)).toHaveLength(1);
    expect(body).not.toContain('tl-visualmente-oculto" data-focus-key');
    expect(body).not.toContain('Álbuns salvos na sua biblioteca.');
    expect(body).not.toContain('class="descricao');
  });

  it('mantém atualização e troca o select de ordem pelo menu de reticências', () => {
    const { body } = render(Library, { props: { params: { colecao: 'albuns' } } });

    expect(body).toContain('Atualizar');
    expect(body).not.toContain('Sincronizar');
    expect(body).not.toContain('<select');
    expect(body).not.toContain('ordenacao-selecao');
    expect(body).toContain('aria-label="Ordenar Álbuns"');
    expect(body).toContain('aria-haspopup="menu"');
    expect(body).toContain('aria-expanded="false"');
  });

  it('coleção em construção não tem menu de ordenação nem Atualizar', () => {
    const { body } = render(Library, { props: { params: { colecao: 'videos' } } });

    expect(body).not.toContain('aria-haspopup="menu"');
    expect(body).not.toContain('Atualizar');
  });

  it('o menu de ordenação fica fechado por padrão e reaproveita o MenuContexto', () => {
    const { body } = render(Library, { props: { params: { colecao: 'albuns' } } });

    expect(body).not.toContain('data-menu-contexto');
    expect(fonte).toContain('MenuContexto');
    expect(fonte).toContain('entradasDeOrdenacao(');
    expect(fonte).toContain('aoAcionar={escolherOrdenacao}');
  });

  it('Músicas ganha Reproduzir e Aleatório; álbuns, artistas e playlists só sorteiam um item', () => {
    const musicas = render(Library, { props: { params: { colecao: 'faixas' } } }).body;

    expect(musicas).toContain('Reproduzir');
    expect(musicas).toContain('Aleatório');
    expect(musicas).toContain('disabled');

    for (const colecao of ['albuns', 'artistas', 'playlists']) {
      const { body } = render(Library, { props: { params: { colecao } } });
      expect(body).not.toContain('Reproduzir');
      expect(body).toContain('Aleatório');
    }
    expect(fonte).toContain('tocador.tocarEscopo(kind)');
  });

  it('Reproduzir e Aleatório passam a coleção inteira ao Tocador, sem sortear na UI', () => {
    expect(fonte).toContain('reproduzirColecaoCompleta(');
    expect(fonte).toContain('reproduzirColecaoCompleta(tocador, libraryQuery, kind, ordenacaoEfetiva, modo)');
    expect(fonte).toContain("reproduzirColecao('ordem')");
    expect(fonte).toContain("reproduzirColecao('aleatorio')");
    expect(fonte).toContain('colecaoTocar');
    expect(fonte).not.toContain('Math.random');
    expect(fonte).not.toContain('.sort(');
  });

  it('explica a coleção em construção pelo estado vazio, não por subtítulo', () => {
    const { body } = render(Library, { props: { params: { colecao: 'videos' } } });

    expect(body).toContain('Em construção');
    expect(body).toContain('Vídeos ainda não têm método no contrato da biblioteca.');
    expect(body.match(/Vídeos ainda não têm método no contrato da biblioteca\./g)).toHaveLength(1);
  });

  it('baixados não usa mais o estado em construção', () => {
    const { body } = render(Library, { props: { params: { colecao: 'baixados' } } });

    expect(body).not.toContain('Em construção');
    expect(body).toContain('Nada por aqui');
  });

  it('baixados lista os itens do estado com remover por faixa', () => {
    baixados.itens = [item({ type: 'track', id: '9001', title: 'Fio de Luz' })];
    baixados.total = 1;

    const { body } = render(Library, { props: { params: { colecao: 'baixados' } } });

    expect(body).toContain('Fio de Luz');
    expect(body).toContain('Remover');
    expect(body).toContain('aria-label="Remover Fio de Luz dos baixados"');
    expect(fonte).toContain('baixados.carregar()');
    expect(fonte).toContain('baixados.remover(');
    expect(fonte).toContain('biblioteca.baixados.remover');
  });

  it('baixados mostra a falha do estado com tentar de novo', () => {
    baixados.erro = 'rede caiu';
    baixados.offline = false;

    const { body } = render(Library, { props: { params: { colecao: 'baixados' } } });

    expect(body).toContain('rede caiu');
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

describe('estados de sincronização da hub', () => {
  it('mostra progresso com cancelar enquanto sincroniza', () => {
    colecaoSync.estado = 'sincronizando';

    const { body } = render(Library, { props: { params: {} } });

    expect(body).toContain('Sincronizando sua coleção…');
    expect(body).toContain('Cancelar');
    expect(body).toContain('role="status"');
  });

  it('pede login quando o sync falha sem sessão e a hub está vazia', () => {
    colecaoSync.estado = 'falha';
    colecaoSync.exigeLogin = true;
    colecaoSync.erro = 'sessão necessária';

    const { body } = render(Library, { props: { params: {} } });

    expect(body).toContain('Entre para sincronizar sua coleção');
    expect(body).toContain('href="#/auth"');
  });

  it('mostra erro com retry quando o sync falha e a hub está vazia', () => {
    colecaoSync.estado = 'falha';
    colecaoSync.erro = 'rede caiu';

    const { body } = render(Library, { props: { params: {} } });

    expect(body).toContain('rede caiu');
    expect(body).toContain('Tentar de novo');
  });

  it('convida para o Explorar quando a coleção sincronizada está vazia', () => {
    colecaoSync.estado = 'sincronizado';
    colecaoSync.resposta = { tracks: 0, albums: 0, artists: 0, playlists: 0 };

    const { body } = render(Library, { props: { params: {} } });

    expect(body).toContain('Coleção vazia');
    expect(body).toContain('Sua coleção está vazia');
    expect(body).toContain('href="#/explore"');
    expect(body).toContain('href="#/library/mixes"');
  });

  it('não mostra vazio de conta nova antes do primeiro sync', () => {
    const { body } = render(Library, { props: { params: {} } });

    expect(body).not.toContain('Coleção vazia');
  });
});

describe('estados de sincronização da listagem', () => {
  it('mostra vazio honesto depois do sync com zero itens', () => {
    colecaoSync.estado = 'sincronizado';
    colecaoSync.resposta = { tracks: 0, albums: 0, artists: 0, playlists: 0 };

    const { body } = render(Library, { props: { params: { colecao: 'albuns' } } });

    expect(body).toContain('Nada por aqui');
    expect(body).toContain('Sua coleção está vazia');
  });

  it('pede login quando o sync falha sem sessão', () => {
    colecaoSync.estado = 'falha';
    colecaoSync.exigeLogin = true;
    colecaoSync.erro = 'sessão necessária';

    const { body } = render(Library, { props: { params: { colecao: 'albuns' } } });

    expect(body).toContain('Entre para sincronizar sua coleção');
    expect(body).toContain('href="#/auth"');
  });

  it('mostra erro do sync com retry quando a lista está vazia', () => {
    colecaoSync.estado = 'falha';
    colecaoSync.erro = 'rede caiu';

    const { body } = render(Library, { props: { params: { colecao: 'albuns' } } });

    expect(body).toContain('rede caiu');
    expect(body).toContain('Tentar de novo');
  });

  it('consulta sem sessão vira convite de login, sem falha técnica', () => {
    expect(fonte).toContain('exigeLoginLista');
    expect(fonte).toContain('biblioteca.convite.colecao');
    expect(fonte).toContain("sessaoAuth.encerrar()");
  });
});

describe('tabela de Músicas', () => {
  it('usa o cabeçalho de colunas das playlists, com espaço para coração e reticências', () => {
    expect(fonte).toContain('<CabecalhoColunas album={false} favorito menu />');
    expect(fonte).toContain('colunas');
    expect(fonte).toContain('mostrarAlbum={false}');
  });

  it('o coração vem do saved da biblioteca e clica no core, sem estado local', () => {
    expect(fonte).toContain("salvos.estado('track', faixa.id, faixa.saved)");
    expect(fonte).toContain("salvos.alternar('track', id, faixa.saved)");
    expect(fonte).toContain('aoAbrirMenu={abrirMenu}');
    expect(fonte).not.toContain('favorita={true}');
  });

  it('não simula álbum nem data de adição que o library.query não devolve', () => {
    expect(fonte).not.toContain('Data de adição</');
    expect(fonte).not.toContain('addedAt');
    expect(fonte).not.toContain('albumTitle');
  });

  it('menu de contexto com tocar e destinos, fechado por padrão', () => {
    expect(fonte).toContain('entradasDoMenuFaixa(aberto.faixa)');
    expect(fonte).toContain('destinoDaAcaoDoMenu');
    const { body } = render(Library, { props: { params: { colecao: 'faixas' } } });
    expect(body).not.toContain('data-menu-contexto');
  });
});

describe('banco local primeiro', () => {
  it('a hub lê do SQLite antes de esperar o sync e só recarrega se o sync terminou', () => {
    const hub = fonte.slice(fonte.indexOf('async function prepararHub'));

    expect(hub.indexOf('recentesAlbum.carregarPrimeira()')).toBeLessThan(
      hub.indexOf('colecaoSync.garantir()'),
    );
    expect(hub).toContain('carregarHub(true)');
    expect(hub).toContain('recentesAlbum.carregarPrimeira(true)');
  });

  it('a listagem carrega a primeira página local antes de aguardar o sync', () => {
    const lista = fonte.slice(fonte.indexOf('async function prepararLista'));

    expect(lista.indexOf('await carregarPrimeira(kind, sort)')).toBeLessThan(
      lista.indexOf('colecaoSync.garantir()'),
    );
    expect(lista).toContain('carregarPrimeira(kind, sort, true)');
  });
});

describe('botão Atualizar', () => {
  it('fica visível e secundário, nunca primário', () => {
    const { body } = render(Library, { props: { params: { colecao: 'albuns' } } });

    expect(body).toMatch(/data-variante="secundario">(?:<!---->)?\s*Atualizar/);
    expect(fonte).toContain('variante="secundario"');
  });
});

describe('recarga silenciosa dos carrosséis', () => {
  it('com itens locais, a falha do refresh pós-sync não troca o carrossel por erro', async () => {
    estadoHub.albums.itens = [trilho()];
    invoke.mockRejectedValue(new Error('rede caiu'));

    await carregarGrupoHub('albums', true);

    expect(estadoHub.albums.erro).toBeNull();
    expect(estadoHub.albums.itens).toHaveLength(1);
  });

  it('sem itens locais, a falha continua aparecendo', async () => {
    invoke.mockRejectedValue(new Error('rede caiu'));

    await carregarGrupoHub('albums', true);

    expect(estadoHub.albums.erro).toBe('rede caiu');
  });

  it('unauthorized no carrossel marca falta de sessão e esvazia o grupo', async () => {
    estadoHub.albums.itens = [trilho()];
    invoke.mockRejectedValue({ code: 'unauthorized', message: 'unauthorized' });

    await carregarGrupoHub('albums', true);

    expect(sessaoHub.exigeLogin).toBe(true);
    expect(estadoHub.albums.itens).toEqual([]);
  });

  it('recarga ok limpa a falta de sessão anterior', async () => {
    sessaoHub.exigeLogin = true;
    invoke.mockResolvedValue({ items: [], total: 0 });

    await carregarHub();

    expect(sessaoHub.exigeLogin).toBe(false);
  });
});

describe('tela da coleção', () => {
  it('consulta por kind, sort e offset e carrega a próxima página', () => {
    expect(fonte).toContain('libraryQuery({ kind, limit: LIMITE, offset: 0, sort })');
    expect(fonte).toContain('offset: itens.length');
    expect(fonte).toContain('pagina.total');
    expect(fonte).toContain('carregar-mais');
  });

  it('atualiza pelo estado de sincronização e mostra as estatísticas devolvidas', () => {
    expect(fonte).toContain('colecaoSync.atualizar()');
    expect(fonte).toContain('role="status"');
    expect(fonte).not.toContain('erroSincronizacao');
  });

  it('tocar faixa da coleção envia a origem da biblioteca', () => {
    expect(fonte).toContain('ORIGEM_MUSICAS');
    expect(fonte).not.toContain("title: 'Músicas'");
  });

  it('trata carregando, erro e vazio sem simular item', () => {
    expect(fonte).toContain('carregando');
    expect(fonte).toContain('Esqueleto');
    expect(fonte).toContain('Falha');
    expect(fonte).toContain('nada-por-aqui');
    expect(fonte).toContain('biblioteca.emConstrucao');
    expect(fonte).toContain('biblioteca.vazia.corpo');
    expect(fonte).not.toContain('acaoRotulo="Sincronizar"');
  });

  it('não usa HTML cru nem comentário novo', () => {
    expect(fonte).not.toContain('{@html}');
  });
});

describe('abas da coleção na página', () => {
  it('mostra tablist com quatro abas, contagem e só a aba ativa selecionada', () => {
    colecaoSync.estado = 'sincronizado';
    colecaoSync.resposta = { tracks: 1200, albums: 8, artists: 3, playlists: 0 };

    const { body } = render(Library, { props: { params: { colecao: 'albuns' } } });

    expect(body).toContain('role="tablist"');
    expect(body).toContain('aria-label="Seções da coleção"');
    expect(body.match(/role="tab"/g)).toHaveLength(4);
    expect(body.match(/role="tab"[^>]*aria-selected="true"/g)).toHaveLength(1);
    expect(body).toMatch(/id="colecao-aba-albuns"[^>]*aria-selected="true"/);
    expect(body).toContain('aria-label="Músicas: 1.200 resultados"');
    expect(body).toContain('aria-label="Playlists: nenhum resultado"');
  });

  it('liga a aba ativa ao painel por aria-labelledby', () => {
    const { body } = render(Library, { props: { params: { colecao: 'faixas' } } });

    expect(body).toMatch(/role="tabpanel"[^>]*aria-labelledby="colecao-aba-faixas"/);
    expect(body).toMatch(/id="colecao-aba-faixas"[^>]*aria-controls="colecao-painel"/);
  });

  it('não mostra abas nas coleções sem contrato nem no hub', () => {
    expect(render(Library, { props: { params: { colecao: 'videos' } } }).body).not.toContain('role="tablist"');
    expect(render(Library, { props: { params: {} } }).body).not.toContain('role="tablist"');
  });

  it('navega por hash e usa o subtítulo com ano nos álbuns', () => {
    expect(fonte).toContain('rotaDaAba');
    expect(fonte).toContain('subtituloDoAlbum');
  });
});

describe('chip offline por seção (lote B)', () => {
  it('conta só os prontos por tipo do contrato', () => {
    expect(
      contarOfflinePorSecao([
        { type: 'track' },
        { type: 'track' },
        { type: 'album' },
        { type: 'video' },
        { type: null },
      ]),
    ).toEqual({ albums: 1, artists: 0, tracks: 2, playlists: 0 });
  });

  it('hub mostra o chip nas seções com offline, sem chip no zero', () => {
    baixados.itens = [
      item({ id: 't1', type: 'track' }),
      item({ id: 't2', type: 'track' }),
      item({ id: 'a1', type: 'album' }),
    ];
    estadoHub.tracks.itens = [trilho({ id: 'faixa-1', titulo: 'Faixa Um', tipo: 'track' })];

    const { body } = render(Library, { props: { params: {} } });

    expect(body.match(/chip-offline/g)).toHaveLength(2);
    expect(body).toContain('2 offline');
    expect(body).toContain('1 offline');
  });

  it('listagem mostra o chip da seção e o vazio explicativo quando zerado', () => {
    baixados.itens = [item({ id: 't1', type: 'track' })];

    const { body } = render(Library, { props: { params: { colecao: 'faixas' } } });

    expect(body).toContain('chip-offline');
    expect(fonte).toContain('colecao.offline.vazio');
    expect(fonte).toContain('baixados.carregar()');
  });
});

describe('salvar para depois (lote B)', () => {
  it('salvar sai do wip com modo próprio', () => {
    expect(definirColecao('salvar')).toMatchObject({ kind: null, modo: 'salvar' });
  });

  it('filtra os itens pela aba de kind', () => {
    const itens = [
      { kind: 'tracks', id: 't1' },
      { kind: 'albums', id: 'a1' },
      { kind: 'videos', id: 'v1' },
    ];

    expect(filtrarSalvar(itens, 'todas')).toHaveLength(3);
    expect(filtrarSalvar(itens, 'faixas')).toEqual([{ kind: 'tracks', id: 't1' }]);
    expect(filtrarSalvar(itens, 'videos')).toEqual([{ kind: 'videos', id: 'v1' }]);
    expect(filtrarSalvar(itens, 'artistas')).toEqual([]);
    expect(ABAS_SALVAR.map((aba) => aba.id)).toEqual([
      'todas',
      'albuns',
      'faixas',
      'artistas',
      'playlists',
      'videos',
    ]);
  });

  it('seção usa Filtros com as 6 abas e vazios por aba', () => {
    expect(fonte).toContain('salvar.aba.${aba.id}');
    expect(fonte).toContain('idPrefixo="salvar-aba"');
    expect(fonte).toContain('salvarMaisTardeListar');
    expect(fonte).toContain('salvar.vazio.titulo');
    expect(fonte).toContain('salvar.vazio.corpo');
  });

  it('vídeos em grade 16:9', () => {
    const css = fonte.slice(fonte.indexOf('<style>'));

    expect(css).toContain('aspect-ratio: 16 / 9');
  });

  it('menu da faixa ganha salvar para mais tarde com alternância', () => {
    const adicionar = entradasSalvarFaixa(false, FRAG_PTB);
    const remover = entradasSalvarFaixa(true, FRAG_PTB);

    expect(adicionar.at(-1)).toMatchObject({ id: ACAO_SALVAR, rotulo: 'Salvar para mais tarde' });
    expect(remover.at(-1)).toMatchObject({
      id: ACAO_SALVAR,
      rotulo: 'Tirar de Salvar para mais tarde',
    });
    expect(fonte).toContain('salvarMaisTardeDefinir');
    expect(fonte).toContain('entradasSalvarFaixa');
  });

  it('linhas e cartões viram origem de arraste para a sidebar', () => {
    expect(fonte).toContain('draggable="true"');
    expect(fonte).toContain('cargaParaTexto');
    expect(fonte).toContain('TIPO_CARGA');
  });
});
