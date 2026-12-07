import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { BarraLateral, barraLateral } from '../lib/barraLateral.svelte';
import Sidebar, {
  acaoOrdem,
  contagemVisivel,
  entradasMenuOrdem,
  entradasMenuPastas,
  faixaParaAdicionar,
  itemVisivel,
  pastaDoMenu,
  precisaEntrar,
  renomearPasta,
  type ItemPlaylist,
} from './Sidebar.svelte';
import type { ItemRecente } from '../lib/ipc/recentes';

const { roteador } = vi.hoisted(() => ({ roteador: { location: '/' } }));

vi.mock('svelte-spa-router', () => ({
  router: {
    get location() {
      return roteador.location;
    },
    get querystring() {
      return '';
    },
    get params() {
      return null;
    },
  },
}));
vi.mock('../lib/tocador/Tocador.svelte', () => ({
  getTocador: () => ({
    atualizar: () => Promise.resolve(),
    tocarLista: () => Promise.resolve(true),
    faixaId: '',
    tocando: false,
  }),
  setTocador: () => {},
}));

const fonte = readFileSync(new URL('./Sidebar.svelte', import.meta.url), 'utf8');
const css = fonte.slice(fonte.indexOf('<style>'));

function regra(seletor: string): string {
  const inicio = css.indexOf(`\n  ${seletor} {`);
  const fim = css.indexOf('\n  }', inicio);
  return inicio === -1 || fim === -1 ? '' : css.slice(inicio, fim + 3);
}

function classe(body: string, nome: string): number {
  return [...body.matchAll(/class="([^"]*)"/g)].filter((achado) =>
    (achado[1] ?? '').split(' ').includes(nome),
  ).length;
}

beforeEach(() => {
  roteador.location = '/';
  barraLateral.recolhida = false;
});

const playlists: ItemPlaylist[] = [
  {
    id: 'madrugada',
    rotulo: 'Sessão da madrugada',
    rota: '/detail/madrugada?tipo=playlist',
    imageId: 'pl/madrugada',
  },
  {
    id: 'trem',
    rotulo: 'Para ler no trem',
    rota: '/detail/trem?tipo=playlist',
  },
];

describe('Sidebar', () => {
  it('ocupa só a célula do trilho, sem altura própria de viewport', () => {
    const trilho = regra('.trilho');

    expect(trilho).toContain('block-size: 100%');
    expect(trilho).not.toContain('100dvb');
    expect(trilho).not.toContain('position: sticky');
    expect(trilho).not.toContain('overflow');
  });

  it('só a navegação do meio rola; cabeçalho e ajustes ficam fixos', () => {
    const navegacao = regra('.navegacao');

    expect(navegacao).toContain('flex: 1 1 auto');
    expect(navegacao).toContain('min-block-size: 0');
    expect(navegacao).toContain('overflow-block: auto');
  });

  it('prende os ajustes no fim sem depender de rolagem', () => {
    expect(regra('.rodape')).toContain('margin-block-start: auto');
  });

  it('lista a coleção direto, sem accordion nem botão de mais opções', () => {
    expect(fonte).not.toContain('<details');
    expect(fonte).not.toContain('<summary');
    expect(fonte).not.toContain('mais-opcoes');
    expect(fonte).not.toContain('Ver mais opções');
    expect(fonte).not.toContain('colecaoExpandida');
    expect(fonte).toContain('class="titulo-grupo"');
  });

  it('o título do grupo some na rail recolhida', () => {
    const recolhida = fonte.slice(fonte.indexOf("[data-recolhida='true']"));

    expect(recolhida).toContain('.titulo-grupo');
  });

  it('título do grupo em 10px fixos, uppercase, tracking', () => {
    const titulo = regra('.titulo-grupo');

    expect(titulo).toContain('font-size: var(--tl-type-size-micro)');
    expect(titulo).toContain('letter-spacing: var(--tl-type-label-tracking)');
    expect(titulo).toContain('text-transform: var(--tl-type-label-transform)');
    expect(titulo).toContain('color: var(--tl-color-text-muted)');
  });

  it('cabeçalho base não ancora em ponta nenhuma', () => {
    const base = regra('.cabecalho');

    expect(base).not.toContain('justify-content');
    expect(base).not.toContain('place-items');
    expect(base).not.toContain('opacity');
  });

  it('fora do macOS o cabeçalho leva a marca e o toggle', () => {
    expect(fonte).toContain("plataforma.sistema !== 'macos'");
    expect(fonte).not.toContain("plataforma.sistema !== 'macos' || barraLateral.recolhida");
    expect(fonte).toContain('class="marca"');
    expect(fonte).toContain('<Simbolo />');
  });

  it('fora do macOS recolhido a marca usa o mesmo padding dos itens', () => {
    const inicio = css.indexOf(".trilho:not([data-so='macos'])[data-recolhida='true'] {");
    const fim = css.indexOf(".trilho[data-so='macos'][data-recolhida='true'] {", inicio);
    const recolhido = css.slice(inicio, fim);

    expect(recolhido).toContain('padding-inline: var(--tl-space-sm)');
    expect(recolhido).not.toContain('padding-inline: 0');
    expect(recolhido).toContain('align-self: center');
    expect(regra('.cabecalho')).not.toContain('align-self');
  });

  it('a marca leva para a sessão Música e marca que está lá quando é a rota atual', () => {
    const inicio = fonte.indexOf('class="marca"');
    const bloco = fonte.slice(inicio, fonte.indexOf('</a>', inicio));

    expect(bloco).toContain('href="#/"');
    expect(bloco).toContain("aria-current={rotaAtual('/')}");
    expect(bloco).toContain('janela.musica');
  });

  it('o toggle troca de glifo: seta para cada lado, sem giro', () => {
    const inicio = fonte.indexOf('class="recolher"');
    const botao = fonte.slice(inicio, fonte.indexOf('</button>', inicio));

    expect(botao).toContain("nome={barraLateral.recolhida ? 'expandir' : 'recolher'}");
    expect(fonte).not.toContain('rotate');
  });

  it('o rótulo acessível acompanha o estado', () => {
    const inicio = fonte.indexOf('class="recolher"');
    const botao = fonte.slice(inicio, fonte.indexOf('</button>', inicio));

    expect(botao).toContain('aria-label={alternarRotulo}');
    expect(botao).toContain('title={alternarRotulo}');
    expect(fonte).toContain('rail.expandir');
    expect(fonte).toContain('rail.recolher');
    expect(botao).toContain('aria-expanded={!barraLateral.recolhida}');
  });

  it('fora do macOS o toggle fica na direita; recolhido, a marca ocupa o lugar dele', () => {
    expect(regra(".trilho:not([data-so='macos']) .cabecalho")).toContain(
      'justify-content: space-between',
    );
    const recolhido = css.slice(css.indexOf(".trilho:not([data-so='macos'])[data-recolhida='true'] {"));

    expect(recolhido).toContain('grid-area: 1 / 1');
    expect(recolhido).toContain('opacity: 0');
    expect(recolhido).toContain('.cabecalho:is(:hover, :focus-within)');
  });

  it('no macOS o toggle sai do fluxo do trilho e fica fixo ao lado dos semáforos', () => {
    const toggle = regra(".trilho[data-so='macos'] .recolher");

    expect(toggle).toContain('position: fixed');
    expect(toggle).toContain('z-index: var(--tl-z-overlay)');
    expect(toggle).toContain('inset-inline-start: var(--toggle-esquerda)');
    expect(toggle).toMatch(/inline-size: var\(--toggle-mac\);\s*block-size: var\(--toggle-mac\)/);
    expect(regra(".trilho[data-so='macos'] .cabecalho")).not.toContain('padding-inline-start');
    expect(fonte).not.toMatch(/\[data-so='macos'\]\[data-recolhida[^\]]*\]\.cabecalho/);
  });

  it('no macOS recolhido o trilho não herda a largura do toggle e o item mantém a altura', () => {
    const mac = css.slice(css.indexOf(".trilho[data-so='macos'][data-recolhida='true'] {"));

    expect(mac).not.toContain('--rail-recolhida-mac');
    expect(mac).toContain('inline-size: var(--tl-size-sidebar-row)');
    expect(mac).not.toContain('min-block-size');
    expect(css).not.toContain('alvo-recolhido');
  });

  it('no macOS o glifo do item não muda de lugar ao recolher', () => {
    const item = regra(".trilho[data-so='macos'] .item");

    expect(item).toContain(
      '(var(--tl-size-sidebar-row) - var(--tl-space-lg) - var(--tl-space-xs)) / 2',
    );
    expect(css.slice(css.indexOf(".trilho[data-so='macos'][data-recolhida='true'] {"))).not.toContain(
      'padding-inline',
    );
  });

  it('no macOS o trilho usa o padding do Tidal: 16 nas laterais, semáforos a 22', () => {
    expect(regra(".trilho[data-so='macos']")).toContain('padding-inline: var(--tl-space-lg)');
    expect(regra(".trilho[data-so='macos'] .cabecalho")).toContain(
      'padding-block-end: var(--tl-space-sm)',
    );
  });

  it('recolhido não tem borda e o padding é igual dos dois lados (16 + 40 + 16)', () => {
    const recolhida = regra(".trilho[data-recolhida='true']");

    expect(recolhida).toContain('inline-size: var(--tl-size-rail-collapsed)');
    expect(recolhida).toContain('border-inline-end: none');
    expect(regra(".trilho[data-so='macos']")).toContain('padding-inline: var(--tl-space-lg)');
  });

  it('o glifo do toggle é o pequeno, sem mexer na caixa de clique', () => {
    const inicio = fonte.indexOf('class="recolher"');
    const botao = fonte.slice(inicio, fonte.indexOf('</button>', inicio));

    expect(botao).toContain('tamanho="pequeno"');
  });

  it('nenhuma regra solta esconde o rótulo fora do estado recolhido', () => {
    expect(css).not.toMatch(/\n {2}\.rotulo,/);
    expect(regra('.rotulo')).not.toContain('display: none');
    expect(regra('.titulo-grupo')).not.toContain('display: none');
    expect(regra('.contagem')).not.toContain('display: none');
    expect(regra('.playlist-texto')).not.toContain('display: none');
  });

  it('só o estado recolhido esconde rótulo, contagem e título de grupo', () => {
    const recolhida = css.slice(css.indexOf(".trilho[data-recolhida='true'] {"));

    expect(recolhida).toContain('.rotulo');
    expect(recolhida).toContain('.titulo-grupo');
    expect(recolhida).toContain('.contagem');
    expect(recolhida).toContain('.playlist-texto');
  });

  it('o trilho não pinta fundo próprio: funde com a página', () => {
    expect(regra('.trilho')).not.toContain('background');
    expect(regra('.trilho')).toContain('border-inline-end');
  });

  it('a capa da playlist é quadrada, recortada e cai no placeholder sem imagem', () => {
    expect(regra('.playlist-arte')).toContain('inline-size: var(--tl-size-cover-row)');
    expect(regra('.playlist-arte')).toContain('block-size: var(--tl-size-cover-row)');
    expect(regra('.playlist-capa')).toContain('object-fit: cover');
  });

  it('recolhida, a playlist fica só com a capa centralizada', () => {
    const recolhida = css.slice(css.indexOf(".trilho[data-recolhida='true'] {"));

    expect(recolhida).toContain('.playlist');
    expect(recolhida).toContain('grid-template-columns: minmax(0, 1fr)');
    expect(recolhida).toContain('justify-items: center');
  });
});

describe('rail aberto por padrão', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
    barraLateral.recolhida = false;
  });

  it('renderiza o rail aberto com os rótulos visíveis, sem preferência gravada', () => {
    barraLateral.recolhida = false;

    const { body } = render(Sidebar, { props: { logada: false } });

    expect(body).toContain('data-recolhida="false"');
    expect(classe(body, 'rotulo')).toBeGreaterThan(0);
    expect(body).toContain('>Música<');
    expect(body).toContain('>Explorar<');
  });

  it('Explorar leva à rota própria e mantém o item igual aos outros, sem contagem', () => {
    barraLateral.recolhida = false;

    const { body } = render(Sidebar, {
      props: {
        logada: true,
        contagens: { tracks: 10, albums: 4, artists: 3, playlists: 2, downloads: 1 },
      },
    });
    const inicio = body.indexOf('href="#/explore"');
    const item = body.slice(inicio, body.indexOf('</a>', inicio));

    expect(inicio).toBeGreaterThan(-1);
    expect(item).toContain('aria-label="Explorar"');
    expect(item).toContain('class="rotulo');
    expect(item).not.toContain('class="contagem"');
  });

  it('só o gesto no toggle recolhe o rail', () => {
    barraLateral.recolhida = false;

    const { body } = render(Sidebar, { props: { logada: false } });

    expect(body).toContain('aria-expanded="true"');
    expect(body).not.toContain('data-recolhida="true"');
  });
});

describe('estado do rail', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('abre por padrão quando não há preferência gravada', () => {
    expect(new BarraLateral().recolhida).toBe(false);
  });

  it('alterna e grava a escolha no armazenamento', () => {
    const dados = new Map<string, string>();
    vi.stubGlobal('localStorage', {
      getItem: (chave: string) => dados.get(chave) ?? null,
      setItem: (chave: string, valor: string) => {
        dados.set(chave, valor);
      },
    });
    const barra = new BarraLateral();

    barra.alternar();

    expect(barra.recolhida).toBe(true);
    expect(dados.get('talune.barra-lateral-recolhida')).toBe('true');

    barra.alternar();

    expect(barra.recolhida).toBe(false);
    expect(dados.get('talune.barra-lateral-recolhida')).toBe('false');
  });

  it('restaura a preferência recolhida gravada', () => {
    vi.stubGlobal('localStorage', { getItem: () => 'true', setItem: () => {} });

    expect(new BarraLateral().recolhida).toBe(true);
  });

  it('descarta valor gravado desconhecido e abre o rail', () => {
    vi.stubGlobal('localStorage', { getItem: () => 'talvez', setItem: () => {} });

    expect(new BarraLateral().recolhida).toBe(false);
  });

  it('sem armazenamento, alterna em memória', () => {
    vi.stubGlobal('localStorage', undefined);
    const barra = new BarraLateral();

    barra.alternar();

    expect(barra.recolhida).toBe(true);
  });

  it('armazenamento que recusa a escrita não trava o gesto', () => {
    vi.stubGlobal('localStorage', {
      getItem: () => null,
      setItem: () => {
        throw new Error('quota');
      },
    });
    const barra = new BarraLateral();

    barra.alternar();

    expect(barra.recolhida).toBe(true);
  });
});

describe('Sidebar sem as props novas', () => {
  it('deslogada, continua o rail de sempre', () => {
    const { body } = render(Sidebar, { props: { logada: false } });

    expect(body).toContain('Música');
    expect(body).toContain('Explorar');
    expect(body).toContain('aria-label="Principal"');
    expect(body).not.toContain('aria-label="Playlists"');
    expect(body).not.toContain('class="contagem');
  });

  it('logada, a coleção lista só as sete areas da barra, na ordem do dono', () => {
    const { body } = render(Sidebar, { props: { logada: true } });

    expect(body).toContain('Coleção');
    expect(body).toContain('>Adições recentes<');
    expect(body).toContain('>Artistas<');
    expect(body).toContain('>Álbuns<');
    expect(body).toContain('>Músicas<');
    expect(body).toContain('>Mixes<');
    expect(body).toContain('>Playlists</span>');
    expect(body).toContain('>Baixados<');
    expect(body).not.toContain('>Mixes e rádios<');
    expect(body).not.toContain('>Vídeos<');
    expect(body).not.toContain('>Compras<');
    expect(body).not.toContain('>Salvar para depois<');
    expect(body).not.toContain('>Biblioteca<');
    expect(body).not.toContain('class="contagem');

    const ordem = ['Adições recentes', 'Artistas', 'Álbuns', 'Músicas', 'Mixes', 'Playlists</span', 'Baixados'];
    const posicoes = ordem.map((rotulo) => body.indexOf(`>${rotulo}`));
    expect(posicoes.every((posicao) => posicao > -1)).toBe(true);
    expect(posicoes).toEqual([...posicoes].sort((a, b) => a - b));
  });

  it('o título Coleção leva para a hub', () => {
    const { body } = render(Sidebar, { props: { logada: true } });
    const href = body.indexOf('href="#/library"');
    const inicio = body.lastIndexOf('<a', href);
    const titulo = body.slice(inicio, body.indexOf('</a>', inicio));

    expect(inicio).toBeGreaterThan(-1);
    expect(titulo).toContain('aria-label="Ver todas as coleções"');
    expect(titulo).toMatch(/class="titulo-grupo/);
    expect(titulo).toContain('>Coleção');
  });
});

describe('Sidebar com contagens', () => {
  it('baixados mostra o selo offline com a contagem do contrato', () => {
    const { body } = render(Sidebar, {
      props: {
        logada: true,
        contagens: { tracks: 10, albums: 4, artists: 3, playlists: 2, downloads: 4 },
      },
    });
    const inicio = body.indexOf('href="#/library/baixados"');
    const item = body.slice(inicio, body.indexOf('</a>', inicio));

    expect(inicio).toBeGreaterThan(-1);
    expect(item).toContain('aria-label="Baixados"');
    expect(item).toContain('class="contagem');
    expect(item).toContain('>4<');
  });

  it('contagem do contrato aparece nos itens da coleção', () => {
    const { body } = render(Sidebar, {
      props: {
        logada: true,
        contagens: { tracks: 213, albums: 224, artists: 261, playlists: 11, downloads: 4 },
      },
    });

    expect(classe(body, 'contagem')).toBe(5);
    expect(body).toContain('224');
    expect(body).toContain('261');
    expect(body).toContain('213');
    expect(body).toContain('>11<');
    expect(body).toContain('>4<');
  });

  it('contagem só nasce com número, inclusive zero', () => {
    const { body } = render(Sidebar, {
      props: {
        logada: true,
        contagens: { tracks: 0, albums: 0, artists: 0, playlists: 0, downloads: 0 },
      },
    });

    expect(classe(body, 'contagem')).toBe(5);
    expect(body).toContain('>0<');
  });
});

describe('Sidebar com playlists', () => {
  it('só desenha playlists quando recebe as linhas', () => {
    const semPlaylists = render(Sidebar, { props: { logada: true } });
    expect(semPlaylists.body).not.toContain('>Playlists</p>');

    const { body } = render(Sidebar, { props: { logada: true, playlists } });

    expect(body).toContain('>Playlists</p>');
    expect(body).toContain('Sessão da madrugada');
    expect(body).toContain('Para ler no trem');
  });

  it('cada playlist mostra a capa quadrada e o nome, sem metadado', () => {
    const { body } = render(Sidebar, { props: { logada: true, playlists } });

    expect(classe(body, 'playlist-capa')).toBe(1);
    expect(body).toContain('image%2F160%2Fpl%2Fmadrugada');
    expect(body).toContain('Sessão da madrugada');
    expect(classe(body, 'playlist-meta')).toBe(0);
  });

  it('playlist sem imagem cai no placeholder, sem inventar URL', () => {
    const { body } = render(Sidebar, {
      props: { logada: true, playlists: [playlists[1]!] },
    });

    expect(classe(body, 'playlist-capa')).toBe(0);
    expect(body).toContain('bx-list-music');
    expect(body).toContain('Para ler no trem');
  });

  it('com imagem, o glifo fica sob a capa para a falha', () => {
    const { body } = render(Sidebar, { props: { logada: true, playlists } });
    const inicio = body.indexOf('href="#/detail/madrugada?tipo=playlist"');
    const linha = body.slice(inicio, body.indexOf('</a>', inicio));

    expect(linha).toContain('playlist-capa');
    expect(linha).toContain('bx-list-music');
    expect(linha.indexOf('bx-list-music')).toBeLessThan(linha.indexOf('playlist-capa'));
  });

  it('colapsada, a playlist mantém só a capa com nome acessível', () => {
    barraLateral.recolhida = true;

    const { body } = render(Sidebar, { props: { logada: true, playlists } });
    const inicio = body.indexOf('href="#/detail/madrugada?tipo=playlist"');
    const linha = body.slice(inicio, body.indexOf('</a>', inicio));

    expect(linha).toContain('aria-label="Sessão da madrugada"');
    expect(linha).toContain('title="Sessão da madrugada"');
    expect(linha).toMatch(/class="playlist-arte/);
  });

  it('playlist com requires_session vira convite Entrar', () => {
    const { body } = render(Sidebar, {
      props: {
        logada: false,
        playlists: [{ ...playlists[0]!, id: 'trem', requiresSession: true }],
      },
    });

    expect(body).not.toContain('Sessão da madrugada');
    expect(body).toContain('aria-label="Entrar para ver suas playlists"');
  });
});

const recentes: ItemRecente[] = [
  {
    id: 'album:10',
    itemId: '10',
    tipo: 'album',
    rotulo: 'Maré de Vidro',
    subtipo: 'Álbum',
    rota: '/detail/10?tipo=album',
    imageId: 'alb/10',
  },
  {
    id: 'playlist:p1',
    itemId: 'p1',
    tipo: 'playlist',
    rotulo: 'Sessão da noite',
    subtipo: null,
    rota: '/detail/p1?tipo=playlist',
    imageId: null,
  },
];

describe('Sidebar com tocados recentemente', () => {
  it('fica abaixo da Coleção e acima das Playlists, com título de grupo', () => {
    const { body } = render(Sidebar, {
      props: { logada: true, contagens: null, playlists, recentes },
    });

    expect(body).toContain('>Tocados recentemente<');
    expect(body.indexOf('>Coleção<')).toBeLessThan(body.indexOf('>Tocados recentemente<'));
    expect(body.indexOf('>Tocados recentemente<')).toBeLessThan(body.indexOf('>Playlists</p>'));
  });

  it('com imagem, o glifo fica sob a capa para a falha', () => {
    const { body } = render(Sidebar, { props: { logada: true, recentes } });
    const inicio = body.indexOf('href="#/detail/10?tipo=album"');
    const linha = body.slice(inicio, body.indexOf('</a>', inicio));

    expect(linha).toContain('playlist-capa');
    expect(linha).toContain('bx-album-covers');
    expect(linha.indexOf('bx-album-covers')).toBeLessThan(linha.indexOf('playlist-capa'));
  });

  it('cada linha mostra capa, título e subtipo do core', () => {
    const { body } = render(Sidebar, { props: { logada: true, recentes } });

    expect(body).toContain('image%2F160%2Falb%2F10');
    expect(body).toContain('Maré de Vidro');
    expect(body).toContain('class="playlist-subtipo');
    expect(body).toContain('>Álbum<');
    expect(body).toContain('href="#/detail/10?tipo=album"');
  });

  it('sem imagem cai no glifo do tipo e sem subtipo não desenha a linha', () => {
    const { body } = render(Sidebar, { props: { logada: true, recentes: [recentes[1]!] } });

    expect(classe(body, 'playlist-capa')).toBe(0);
    expect(classe(body, 'playlist-subtipo')).toBe(0);
    expect(body).toContain('bx-list-music');
  });

  it('sem imagem, artista cai nas iniciais e o glifo do tipo não aparece', () => {
    const artista: ItemRecente = {
      id: 'artist:7',
      itemId: '7',
      tipo: 'artist',
      rotulo: 'Íris Cobalto',
      subtipo: null,
      rota: '/detail/7?tipo=artist',
      imageId: null,
    };
    const { body } = render(Sidebar, { props: { logada: true, recentes: [artista] } });
    const inicio = body.indexOf('href="#/detail/7?tipo=artist"');
    const linha = body.slice(inicio, body.indexOf('</a>', inicio));

    expect(linha).toContain('class="playlist-iniciais');
    expect(linha).toContain('>ÍC<');
    expect(linha).not.toContain('bx-microphone-alt-2');
    expect(linha).not.toContain('playlist-capa');
  });

  it('o sexto item é o link Ver histórico completo, depois das linhas', () => {
    const { body } = render(Sidebar, { props: { logada: true, recentes } });
    const inicio = body.indexOf('href="#/library/historico"');
    const link = body.slice(inicio, body.indexOf('</a>', inicio));

    expect(inicio).toBeGreaterThan(body.indexOf('href="#/detail/p1?tipo=playlist"'));
    expect(link).toContain('Ver histórico completo');
    expect(link).toContain('bx-history');
    expect(link).toContain('aria-label="Ver histórico completo"');
  });

  it('o link do histórico marca a rota atual com aria-current', () => {
    expect(fonte).toContain('rotaAtual(ROTA_HISTORICO_COMPLETO)');
  });

  it('colapsado, o link do histórico mantém nome acessível e title', () => {
    barraLateral.recolhida = true;

    const { body } = render(Sidebar, { props: { logada: true, recentes } });
    const inicio = body.indexOf('href="#/library/historico"');
    const link = body.slice(inicio, body.indexOf('</a>', inicio));

    expect(link).toContain('title="Ver histórico completo"');
    expect(link).toContain('aria-label="Ver histórico completo"');
  });

  it('sem sessão ou sem itens, o link do histórico não aparece', () => {
    const deslogada = render(Sidebar, { props: { logada: false, recentes } });
    const vazia = render(Sidebar, { props: { logada: true } });

    expect(deslogada.body).not.toContain('/library/historico');
    expect(vazia.body).not.toContain('/library/historico');
  });

  it('sem sessão a seção some, mesmo com dados', () => {
    const { body } = render(Sidebar, { props: { logada: false, recentes } });

    expect(body).not.toContain('Tocados recentemente');
  });

  it('sem itens a seção some e a barra não quebra', () => {
    const { body } = render(Sidebar, { props: { logada: true } });

    expect(body).not.toContain('Tocados recentemente');
    expect(body).toContain('>Coleção<');
  });

  it('cada recente tem botão de play com nome acessível, sem quebrar o link', () => {
    const { body } = render(Sidebar, { props: { logada: true, recentes } });

    expect(body).toContain('aria-label="Reproduzir Maré de Vidro"');
    expect(body).toContain('aria-label="Reproduzir Sessão da noite"');
    expect(body).toContain('href="#/detail/10?tipo=album"');
  });

  it('o play passa pelo detalhe e pela fila existentes', () => {
    expect(fonte).toContain('tocarRecente');
    expect(fonte).toContain('catalogAlbum');
    expect(fonte).toContain('catalogArtist');
    expect(fonte).toContain('catalogPlaylist');
    expect(fonte).toContain('tocarLista');
  });

  it('falha ou fila vazia vira alerta inline, sem navegar em silêncio', () => {
    expect(fonte).toContain('faixasDoDetalhe');
    expect(fonte).toContain('mensagemFilaVazia');
    expect(fonte).toContain('mensagemDeFila');
    expect(fonte).toContain('role="alert"');
    expect(fonte).not.toContain('location.hash');
  });

  it('navegação por setas alcança links e botões visíveis', () => {
    expect(fonte).toContain("querySelectorAll('a[href], button')");
  });

  it('o play não tem tooltip próprio', () => {
    const inicio = fonte.indexOf('class="tocar"');
    const botao = fonte.slice(inicio, fonte.indexOf('</button>', inicio));

    expect(botao).toContain('aria-label');
    expect(botao).not.toContain('title=');
  });

  it('no toque o alvo do play cresce sem mudar a fileira', () => {
    const grosseiro = css.slice(css.indexOf('@media (pointer: coarse)'));

    expect(grosseiro).toContain('.tocar::before');
    expect(grosseiro).toContain('inset: calc(var(--tl-space-sm) * -1)');
    expect(grosseiro).toContain('.recente-linha');
    expect(grosseiro).toContain('column-gap: var(--tl-space-md)');
    expect(regra('.tocar')).toContain('position: relative');
  });

  it('colapsada, mantém só a capa com nome acessível', () => {
    barraLateral.recolhida = true;

    const { body } = render(Sidebar, { props: { logada: true, recentes } });
    const inicio = body.indexOf('href="#/detail/10?tipo=album"');
    const linha = body.slice(inicio, body.indexOf('</a>', inicio));

    expect(linha).toContain('aria-label="Maré de Vidro, Álbum"');
    expect(linha).toContain('title="Maré de Vidro"');
  });
});

describe('contagemVisivel', () => {
  it('aceita número, inclusive zero', () => {
    expect(contagemVisivel(0)).toBe(true);
    expect(contagemVisivel(612)).toBe(true);
  });

  it('recusa ausência e número inválido', () => {
    expect(contagemVisivel(null)).toBe(false);
    expect(contagemVisivel(undefined)).toBe(false);
    expect(contagemVisivel(Number.NaN)).toBe(false);
  });
});

describe('itemVisivel', () => {
  it('esconde o que exige sessão quando deslogada', () => {
    expect(itemVisivel({ requiresSession: true }, false)).toBe(false);
    expect(itemVisivel({ requiresSession: true }, true)).toBe(true);
  });

  it('item público aparece nos dois estados', () => {
    expect(itemVisivel({}, false)).toBe(true);
    expect(itemVisivel({ requiresSession: false }, false)).toBe(true);
  });
});

describe('precisaEntrar', () => {
  it('só pede Entrar deslogada com item de sessão', () => {
    expect(precisaEntrar([{ requiresSession: true }], false)).toBe(true);
    expect(precisaEntrar([{}], false)).toBe(false);
    expect(precisaEntrar([], false)).toBe(false);
  });
});

describe('reserva da barra de rolagem', () => {
  it('a regra base rola sem reservar gutter nem padding', () => {
    const navegacao = regra('.navegacao');

    expect(navegacao).toContain('overflow-block: auto');
    expect(navegacao).not.toContain('scrollbar-gutter');
    expect(navegacao).not.toContain('padding-inline-end');
  });

  it('com overflow, reserva o gutter moderno sem mexer na fila', () => {
    expect(css).toContain('.navegacao[data-rolagem=\'true\']');
    expect(css).toContain('scrollbar-gutter: stable');
    expect(fonte).not.toContain('FilaPainel');
  });

  it('sem scrollbar-gutter no WebKit, compensa com padding interno só com overflow', () => {
    const semGutter = css.slice(css.indexOf('@supports not (scrollbar-gutter: stable)'));

    expect(semGutter).toContain('.navegacao[data-rolagem=\'true\']');
    expect(semGutter).toContain('padding-inline-end: var(--tl-space-sm)');
  });

  it('o padding de reserva tem a largura da barra WebKit global', () => {
    const base = readFileSync(new URL('../styles/base.css', import.meta.url), 'utf8');
    const barra = base.slice(base.indexOf('::-webkit-scrollbar {'));

    expect(barra).toContain('inline-size: var(--tl-space-sm)');
    expect(css).toContain('padding-inline-end: var(--tl-space-sm)');
  });

  it('não desenha barra WebKit própria no componente', () => {
    expect(css).not.toContain('::-webkit-scrollbar');
  });

  it('mede o overflow no elemento e reage ao conteúdo e ao tamanho', () => {
    expect(fonte).toContain('scrollHeight > alvo.clientHeight');
    expect(fonte).toContain('new ResizeObserver(medirRolagem)');
    expect(fonte).toContain('void playlists.length');
    expect(fonte).toContain('void recentes.length');
    expect(fonte).toContain('void barraLateral.recolhida');
  });

  it('publica data-rolagem e começa sem reserva', () => {
    const { body } = render(Sidebar, { props: { logada: false } });

    expect(body).toContain('data-rolagem="false"');
  });
});

describe('pins e ordem da coleção (lote B)', () => {
  beforeEach(() => {
    vi.unstubAllGlobals();
    barraLateral.definirConta('lote-b');
  });

  afterEach(() => {
    vi.unstubAllGlobals();
    barraLateral.definirConta('lote-b');
  });

  it('fixada sobe para o topo com o estado pressionado', () => {
    barraLateral.alternarPin('faixas');

    const { body } = render(Sidebar, { props: { logada: true } });

    expect(body.indexOf('>Músicas<')).toBeLessThan(body.indexOf('>Adições recentes<'));
    expect(body).toContain('aria-pressed="true"');
    expect(body).toContain('Desafixar Músicas');
    expect(body).toContain('Fixar Artistas');
  });

  it('ordem manual reordena os não fixados', () => {
    barraLateral.moverSecao('baixados', -1);
    barraLateral.moverSecao('baixados', -1);

    const { body } = render(Sidebar, { props: { logada: true } });

    expect(body.indexOf('>Baixados<')).toBeLessThan(body.indexOf('>Mixes<'));
  });

  it('menu de ordem lista subir e descer por seção', () => {
    expect(fonte).toContain('sidebar.pins.ordem');
    expect(fonte).toContain('MenuContexto');

    const entradas = entradasMenuOrdem(
      [
        { id: 'a', rotulo: 'A' },
        { id: 'b', rotulo: 'B' },
      ],
      { 'sidebar.pins.subir': 'Subir {secao}', 'sidebar.pins.descer': 'Descer {secao}' },
    );

    expect(entradas).toHaveLength(4);
    expect(acaoOrdem('subir:a')).toEqual({ id: 'a', delta: -1 });
    expect(acaoOrdem('descer:b')).toEqual({ id: 'b', delta: 1 });
    expect(acaoOrdem('nada')).toBeNull();
  });
});

describe('pastas na sidebar (lote B)', () => {
  it('logada mostra a seção de pastas vazia sem dado simulado', () => {
    const { body } = render(Sidebar, { props: { logada: true } });

    expect(body).toContain('Pastas');
    expect(body).toContain('Nenhuma pasta ainda. Crie uma para organizar as playlists.');
  });

  it('deslogada esconde as pastas', () => {
    const { body } = render(Sidebar, { props: { logada: false } });

    expect(body).not.toContain('Pastas');
  });

  it('renomear cria, move as playlists e apaga a antiga', async () => {
    const chamadas: string[] = [];
    await renomearPasta(
      {
        criar: async (nome: string) => {
          chamadas.push(`criar:${nome}`);
          return { folder: { id: 'nova', name: nome, playlistIds: [] } };
        },
        mover: async (playlistId: string, folderId: string | null) => {
          chamadas.push(`mover:${playlistId}:${folderId}`);
        },
        apagar: async (id: string) => {
          chamadas.push(`apagar:${id}`);
        },
      },
      { id: 'antiga', name: 'Antiga', playlistIds: ['pl1', 'pl2'] },
      'Nova',
    );

    expect(chamadas).toEqual([
      'criar:Nova',
      'mover:pl1:nova',
      'mover:pl2:nova',
      'apagar:antiga',
    ]);
  });

  it('renomear ignora nome vazio ou igual', async () => {
    const criar = vi.fn();
    await renomearPasta(
      { criar, mover: vi.fn(), apagar: vi.fn() },
      { id: 'a', name: 'A', playlistIds: [] },
      '  ',
    );
    await renomearPasta(
      { criar, mover: vi.fn(), apagar: vi.fn() },
      { id: 'a', name: 'A', playlistIds: [] },
      'A',
    );

    expect(criar).not.toHaveBeenCalled();
  });

  it('menu mover-para-pasta lista sem pasta e as pastas', () => {
    const entradas = entradasMenuPastas(
      [{ id: 'p1', name: 'Treino', playlistIds: [] }],
      { 'pastas.sem-pasta': 'Sem pasta' },
    );

    expect(entradas.map((entrada) => entrada.id)).toEqual(['pasta:', 'sep-pastas', 'pasta:p1']);
    expect(pastaDoMenu('pasta:')).toBeNull();
    expect(pastaDoMenu('pasta:p1')).toBe('p1');
    expect(pastaDoMenu('outra')).toBeUndefined();
  });
});

describe('arraste para playlist (lote B)', () => {
  it('linha da playlist é arrastável e alvo de faixa', () => {
    const { body } = render(Sidebar, { props: { logada: true, playlists } });

    expect(body).toContain('draggable="true"');
    expect(fonte).toContain('playlistAdd');
    expect(fonte).toContain('dnd.soltar-playlist');
    expect(fonte).toContain('pastas.mover-para');
  });

  it('só faixa numérica do core entra na playlist', () => {
    expect(faixaParaAdicionar({ tipo: 'faixa', id: '568804359' })).toBe(568804359);
    expect(faixaParaAdicionar({ tipo: 'faixa', id: 'abc' })).toBeNull();
    expect(faixaParaAdicionar({ tipo: 'playlist', id: 'pl1' })).toBeNull();
    expect(faixaParaAdicionar(null)).toBeNull();
  });
});
