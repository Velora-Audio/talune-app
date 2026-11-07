import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import Sidebar, {
  contagemVisivel,
  itemVisivel,
  precisaEntrar,
  type ItemColecao,
  type ItemPlaylist,
} from './Sidebar.svelte';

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

  it('logada, a coleção segue só com a Biblioteca', () => {
    const { body } = render(Sidebar, { props: { logada: true } });

    expect(body).toContain('Coleção');
    expect(body).toContain('Biblioteca');
    expect(body).not.toContain('class="contagem');
  });
});

describe('Sidebar com coleção e contagens', () => {
  it('só desenha a coleção quando recebe os itens', () => {
    const semItens = render(Sidebar, { props: { logada: true } });
    expect(semItens.body).not.toContain('Álbuns');

    const { body } = render(Sidebar, { props: { logada: true, itensColecao: colecao } });

    expect(body).toContain('Álbuns');
    expect(body).toContain('Artistas');
    expect(body).toContain('aria-label="Coleção"');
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
