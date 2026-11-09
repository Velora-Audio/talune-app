import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { beforeEach, afterEach, describe, expect, it, vi } from 'vitest';
import { BarraLateral, barraLateral } from '../lib/barraLateral.svelte';
import { ColecaoExpandida, colecaoExpandida } from '../lib/colecaoExpandida.svelte';
import Sidebar, {
  contagemVisivel,
  grupoDeExtrasAberto,
  itemVisivel,
  precisaEntrar,
  type ItemColecao,
  type ItemPlaylist,
} from './Sidebar.svelte';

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

function grupoOculto(body: string): string {
  const marcador = body.indexOf('grupo grupo-extra');
  if (marcador === -1) return '';
  const inicio = body.lastIndexOf('<ul', marcador);
  return body.slice(inicio, body.indexOf('</ul>', marcador));
}

function idDoGrupo(body: string): string {
  return /<ul id="([^"]+)"/.exec(grupoOculto(body))?.[1] ?? '';
}

function grupoOcultoEstaFechado(body: string): boolean {
  const grupo = grupoOculto(body);
  const abertura = grupo.slice(0, grupo.indexOf('>') + 1);
  return /\shidden(?=[\s=>])/.test(abertura);
}

function etiquetasDoGrupo(body: string): string[] {
  return [...grupoOculto(body).matchAll(/<a[^>]*aria-label="([^"]+)"/g)].map(
    (achado) => achado[1] ?? '',
  );
}

beforeEach(() => {
  roteador.location = '/';
  colecaoExpandida.expandida = false;
  barraLateral.recolhida = false;
});


const colecao: ItemColecao[] = [
  { id: 'albuns', rotulo: 'Álbuns', rota: '/library/albuns', contagem: 612 },
  { id: 'artistas', rotulo: 'Artistas', rota: '/library/artistas' },
];

const playlists: ItemPlaylist[] = [
  {
    id: 'madrugada',
    rotulo: 'Sessão da madrugada',
    rota: '/playlists/madrugada',
    meta: '48 faixas',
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

  it('lista a coleção direto, sem accordion', () => {
    expect(fonte).not.toContain('<details');
    expect(fonte).not.toContain('<summary');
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
    expect(bloco).toContain('title={barraLateral.recolhida ? \'Música\'');
  });

  it('o toggle troca de glifo: seta para cada lado, sem giro', () => {
    const botao = fonte.slice(fonte.indexOf('class="recolher"'), fonte.indexOf('</button>'));

    expect(botao).toContain("nome={barraLateral.recolhida ? 'expandir' : 'recolher'}");
    expect(fonte).not.toContain('rotate');
  });

  it('o rótulo acessível acompanha o estado', () => {
    const botao = fonte.slice(fonte.indexOf('class="recolher"'), fonte.indexOf('</button>'));
    const alterna = "barraLateral.recolhida ? 'Expandir barra lateral' : 'Recolher barra lateral'";

    expect(botao).toContain(`aria-label={${alterna}}`);
    expect(botao).toContain(`title={${alterna}}`);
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
    const botao = fonte.slice(fonte.indexOf('class="recolher"'), fonte.indexOf('</button>'));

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
    expect(body).not.toContain('Suas playlists');
    expect(body).not.toContain('class="contagem');
  });

  it('logada, a coleção lista as nove areas na ordem do dono', () => {
    const { body } = render(Sidebar, { props: { logada: true } });

    expect(body).toContain('Coleção');
    expect(body).toContain('>Álbuns<');
    expect(body).toContain('aria-label="Álbuns"');
    expect(body).toContain('>Mixes e rádios<');
    expect(body).toContain('>Salvar para depois<');
    expect(body).toContain('>Baixados<');
    expect(body).not.toContain('>Biblioteca<');
    expect(body).not.toContain('class="contagem');

    const ordem = [
      'Mixes e rádios',
      'Playlists',
      'Álbuns',
      'Faixas',
      'Vídeos',
      'Artistas',
      'Compras',
      'Salvar para depois',
      'Baixados',
    ];
    const posicoes = ordem.map((rotulo) => body.indexOf(`>${rotulo}<`));
    expect(posicoes).toEqual([...posicoes].sort((a, b) => a - b));
  });
});

describe('Sidebar com coleção e contagens', () => {
  it('desenha a coleção fixa e ainda aceita itens extras', () => {
    const semItens = render(Sidebar, { props: { logada: true } });
    expect(semItens.body).toContain('>Álbuns<');
    expect(semItens.body).toContain('Artistas');

    const { body } = render(Sidebar, { props: { logada: true, itensColecao: colecao } });

    expect(body).toContain('aria-label="Coleção"');
    expect(classe(body, 'item')).toBeGreaterThan(classe(semItens.body, 'item'));
  });

  it('contagem do contrato aparece no item da coleção', () => {
    const { body } = render(Sidebar, {
      props: {
        logada: true,
        contagens: { tracks: 213, albums: 224, artists: 261, playlists: 11, downloads: 4 },
      },
    });

    expect(body).toContain('224');
    expect(body).toContain('261');
    expect(body).toContain('213');
    expect(body).toContain('11');
    expect(body).toContain('4');
  });

  it('contagem só nasce com número, inclusive zero', () => {
    const { body } = render(Sidebar, {
      props: {
        logada: true,
        itensColecao: [
          { id: 'albuns', rotulo: 'Álbuns', rota: '/library/albuns', contagem: 612 },
          { id: 'artistas', rotulo: 'Artistas', rota: '/library/artistas' },
          { id: 'faixas', rotulo: 'Faixas', rota: '/library/faixas', contagem: 0 },
        ],
      },
    });

    expect(classe(body, 'contagem')).toBe(2);
    expect(body).toContain('612');
    expect(body).toContain('>0<');
  });

  it('item com requires_session não vira lista simulada', () => {
    const itens: ItemColecao[] = [
      { id: 'albuns', rotulo: 'Álbuns', rota: '/library/albuns', contagem: 612 },
      { id: 'baixados', rotulo: 'Baixados', rota: '/library/baixados', requiresSession: true },
    ];

    const deslogada = render(Sidebar, { props: { logada: false, itensColecao: itens } });
    expect(deslogada.body).not.toContain('Baixados');
    expect(deslogada.body).toContain('aria-label="Entrar para ver a coleção"');

    const logada = render(Sidebar, { props: { logada: true, itensColecao: itens } });
    expect(logada.body).toContain('Baixados');
    expect(logada.body).not.toContain('Entrar para ver a coleção');
  });
});

describe('Coleção compacta', () => {
  it('mostra por padrão as quatro áreas principais, na ordem do dono', () => {
    const { body } = render(Sidebar, { props: { logada: true } });
    const botao = body.indexOf('mais-opcoes');
    const visiveis = ['Mixes e rádios', 'Playlists', 'Álbuns', 'Faixas'];

    expect(botao).toBeGreaterThan(-1);
    for (const rotulo of visiveis) {
      const posicao = body.indexOf(`>${rotulo}<`);
      expect(posicao).toBeGreaterThan(-1);
      expect(posicao).toBeLessThan(botao);
    }
  });

  it('deixa as cinco áreas restantes no grupo recolhido', () => {
    const { body } = render(Sidebar, { props: { logada: true } });

    expect(grupoOcultoEstaFechado(body)).toBe(true);
    expect(etiquetasDoGrupo(body)).toEqual([
      'Vídeos',
      'Artistas',
      'Compras',
      'Salvar para depois',
      'Baixados',
    ]);
    expect(body.indexOf('href="#/library/videos"')).toBeGreaterThan(body.indexOf('mais-opcoes'));
  });

  it('o botão anuncia o estado e aponta para o grupo que controla', () => {
    const { body } = render(Sidebar, { props: { logada: true } });
    const inicio = body.indexOf('mais-opcoes');
    const botao = body.slice(inicio, body.indexOf('</button>', inicio));

    expect(botao).toContain('aria-expanded="false"');
    expect(botao).toContain(`aria-controls="${idDoGrupo(body)}"`);
    expect(botao).toContain('aria-label="Ver mais opções"');
    expect(botao).toContain('>Ver mais opções<');
  });

  it('o grupo usa id único e o botão aponta para ele', () => {
    const body = render(Sidebar, { props: { logada: true } }).body;

    expect(idDoGrupo(body)).not.toBe('');
    expect(idDoGrupo(body)).not.toBe('colecao-mais');
    expect(fonte).toContain('const idExtras = $props.id()');
  });

  it('"Ver menos" recolhe mesmo com uma rota oculta ativa', () => {
    expect(grupoDeExtrasAberto(false, true, true)).toBe(false);
    expect(fonte).toContain('recolhidaAuto = !abrir');
  });

  it('navegar para outra rota oculta reabre o grupo', () => {
    expect(grupoDeExtrasAberto(false, true, false)).toBe(true);
    expect(fonte).toContain('if (router.location) recolhidaAuto = false');
  });

  it('expandida, mostra as nove áreas e troca o rótulo para Ver menos', () => {
    colecaoExpandida.expandida = true;

    const { body } = render(Sidebar, { props: { logada: true } });
    const inicio = body.indexOf('mais-opcoes');
    const botao = body.slice(inicio, body.indexOf('</button>', inicio));

    expect(grupoOcultoEstaFechado(body)).toBe(false);
    expect(etiquetasDoGrupo(body)).toHaveLength(5);
    expect(botao).toContain('aria-expanded="true"');
    expect(botao).toContain('aria-label="Ver menos"');
    expect(botao).toContain('>Ver menos<');
  });

  it('a rota oculta ativa abre o grupo sem gravar a preferência', () => {
    roteador.location = '/library/baixados';

    const { body } = render(Sidebar, { props: { logada: true } });
    const inicio = body.indexOf('href="#/library/baixados"');
    const item = body.slice(inicio, body.indexOf('</a>', inicio));

    expect(grupoOcultoEstaFechado(body)).toBe(false);
    expect(item).toContain('aria-current="page"');
    expect(colecaoExpandida.expandida).toBe(false);
  });

  it('não abre o grupo quando a rota ativa é uma das visíveis', () => {
    roteador.location = '/library/faixas';

    const { body } = render(Sidebar, { props: { logada: true } });

    expect(grupoOcultoEstaFechado(body)).toBe(true);
  });

  it('recolhida, o botão continua com rótulo acessível e só o ícone visível', () => {
    barraLateral.recolhida = true;

    const { body } = render(Sidebar, { props: { logada: true } });
    const inicio = body.indexOf('mais-opcoes');
    const botao = body.slice(inicio, body.indexOf('</button>', inicio));

    expect(botao).toContain('aria-label="Ver mais opções"');
    expect(botao).toContain('title="Ver mais opções"');
    expect(botao).toMatch(/class="rotulo\b/);
    expect(regra('.mais-opcoes')).toContain('inline-size: 100%');
  });

  it('o grupo extra some com display none quando escondido', () => {
    expect(regra('.grupo-extra')).toContain('margin-block-start');
    expect(css).toMatch(/\.grupo-extra\s*\{[^}]*&\[hidden\]\s*\{\s*display: none;/);
  });
});

describe('estado da coleção expandida', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('recolhe por padrão quando não há preferência gravada', () => {
    expect(new ColecaoExpandida().expandida).toBe(false);
  });

  it('grava a escolha em talune.colecao-expandida', () => {
    const dados = new Map<string, string>();
    vi.stubGlobal('localStorage', {
      getItem: (chave: string) => dados.get(chave) ?? null,
      setItem: (chave: string, valor: string) => {
        dados.set(chave, valor);
      },
    });
    const colecao = new ColecaoExpandida();

    colecao.alternar();

    expect(colecao.expandida).toBe(true);
    expect(dados.get('talune.colecao-expandida')).toBe('true');

    colecao.alternar();

    expect(colecao.expandida).toBe(false);
    expect(dados.get('talune.colecao-expandida')).toBe('false');
  });

  it('restaura a preferência gravada', () => {
    vi.stubGlobal('localStorage', { getItem: () => 'true', setItem: () => {} });

    expect(new ColecaoExpandida().expandida).toBe(true);
  });

  it('descarta valor desconhecido e recolhe', () => {
    vi.stubGlobal('localStorage', { getItem: () => 'talvez', setItem: () => {} });

    expect(new ColecaoExpandida().expandida).toBe(false);
  });

  it('sem armazenamento, expande em memória', () => {
    vi.stubGlobal('localStorage', undefined);
    const colecao = new ColecaoExpandida();

    colecao.alternar();

    expect(colecao.expandida).toBe(true);
  });
});

describe('Sidebar com playlists', () => {
  it('só desenha playlists quando recebe as linhas', () => {
    const semPlaylists = render(Sidebar, { props: { logada: true } });
    expect(semPlaylists.body).not.toContain('Suas playlists');

    const { body } = render(Sidebar, { props: { logada: true, playlists } });

    expect(body).toContain('Suas playlists');
    expect(body).toContain('Sessão da madrugada');
    expect(body).toContain('48 faixas');
  });

  it('metadado ausente não deixa linha órfã', () => {
    const { body } = render(Sidebar, {
      props: {
        logada: true,
        playlists: [{ id: 'trem', rotulo: 'Para ler no trem', rota: '/playlists/trem' }],
      },
    });

    expect(body).toContain('Para ler no trem');
    expect(classe(body, 'playlist-meta')).toBe(0);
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
    expect(precisaEntrar([{ requiresSession: true }], true)).toBe(false);
    expect(precisaEntrar([{}], false)).toBe(false);
    expect(precisaEntrar([], false)).toBe(false);
  });
});
