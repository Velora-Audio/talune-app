import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { CatalogHomePage, CatalogHomeSection } from '../lib/ipc/types';

vi.mock('../lib/tocador/Tocador.svelte', () => ({
  getTocador: () => ({
    atualizar: () => Promise.resolve(),
    faixaId: '',
    tocando: false,
  }),
  setTocador: () => {},
}));

vi.mock('../lib/ipc/commands', async (importOriginal) => {
  const real = await importOriginal<typeof import('../lib/ipc/commands')>();
  return { ...real, catalogHome: vi.fn() };
});

type ModuloHome = typeof import('./Home.svelte');

let render: typeof import('svelte/server').render;
let Home: ModuloHome['default'];
let carregarHome: ModuloHome['carregarHome'];
let estadoHome: ModuloHome['estadoHome'];
let catalogHome: typeof import('../lib/ipc/commands').catalogHome;
let sessaoAuth: typeof import('../lib/ipc/sessaoAuth.svelte').sessaoAuth;

beforeEach(async () => {
  vi.resetModules();
  render = (await import('svelte/server')).render;
  const modulo = await import('./Home.svelte');
  Home = modulo.default;
  carregarHome = modulo.carregarHome;
  estadoHome = modulo.estadoHome;
  catalogHome = (await import('../lib/ipc/commands')).catalogHome;
  sessaoAuth = (await import('../lib/ipc/sessaoAuth.svelte')).sessaoAuth;
});

function secao(extra: Partial<CatalogHomeSection> = {}): CatalogHomeSection {
  return {
    id: 'featured_albums',
    kind: 'featured_albums',
    title: 'Álbuns em destaque',
    subtitle: null,
    layout: 'grid',
    items: [
      {
        type: 'album',
        id: 'album-1',
        title: 'Álbum Um',
        subtitle: 'Artista Alfa',
        imageId: 'alb/1',
        quality: 'LOSSLESS',
      },
    ],
    nextCursor: null,
    requiresSession: false,
    ...extra,
  };
}

function pagina(extra: Partial<CatalogHomePage> = {}): CatalogHomePage {
  return {
    sections: [secao()],
    audience: 'guest',
    country: 'BR',
    locale: 'pt-BR',
    images: null,
    ...extra,
  };
}

const SEM_SESSAO = { code: 'unauthorized', message: 'sessão necessária', retryable: false };
const SEM_ENGINE = {
  code: 'engine_unavailable',
  message: 'engine_unavailable: taluned-win não está rodando',
  retryable: true,
};

function corpo(): string {
  return render(Home).body;
}

describe('home sem sessão e sem credencial de visitante', () => {
  it('unauthorized vira convite de login, nunca erro', async () => {
    vi.mocked(catalogHome).mockRejectedValueOnce(SEM_SESSAO);

    await carregarHome('for_you');

    expect(estadoHome.exigeLogin).toBe(true);
    expect(estadoHome.erro).toBeNull();
    expect(estadoHome.offline).toBe(false);
    expect(estadoHome.carregando).toBe(false);
  });

  it('desenha o convite com o caminho para a tela de auth', async () => {
    vi.mocked(catalogHome).mockRejectedValueOnce(SEM_SESSAO);
    await carregarHome('for_you');

    const body = corpo();

    expect(body).toContain('Entrar com TIDAL');
    expect(body).toContain('href="#/auth"');
    expect(body).not.toContain('role="alert"');
    expect(body).not.toContain('data-tom="erro"');
    expect(body).not.toContain('sessão necessária');
    expect(body).not.toContain('Tentar de novo');
    expect(body).not.toContain('role="status"');
  });

  it('mantém as três abas visíveis junto com o convite', async () => {
    vi.mocked(catalogHome).mockRejectedValueOnce(SEM_SESSAO);
    await carregarHome('for_you');

    const body = corpo();

    expect(body.match(/role="tab"/g)).toHaveLength(3);
    expect(body).toContain('>For you</button>');
    expect(body).toContain('>Editorial</button>');
  });

  it('engine indisponível continua sendo erro com tentar de novo, não convite', async () => {
    vi.mocked(catalogHome).mockRejectedValueOnce(SEM_ENGINE);

    await carregarHome('for_you');

    expect(estadoHome.exigeLogin).toBe(false);
    expect(estadoHome.offline).toBe(true);
    expect(estadoHome.erro).toContain('taluned-win');
    const body = corpo();
    expect(body).toContain('role="alert"');
    expect(body).not.toContain('Entrar com TIDAL');
  });

  it('outro erro do core continua sendo erro, não convite', async () => {
    vi.mocked(catalogHome).mockRejectedValueOnce({
      code: 'internal',
      message: 'credencial de serviço indisponível',
      retryable: true,
    });

    await carregarHome('for_you');

    expect(estadoHome.exigeLogin).toBe(false);
    expect(estadoHome.erro).toBe('credencial de serviço indisponível');
  });
});

describe('home de visitante com credencial de serviço', () => {
  it('mostra os trilhos públicos, sem convite e sem erro', async () => {
    vi.mocked(catalogHome).mockResolvedValueOnce(pagina());

    await carregarHome('for_you');

    const body = corpo();
    expect(estadoHome.exigeLogin).toBe(false);
    expect(estadoHome.carregando).toBe(false);
    expect(body).toContain('Álbuns em destaque');
    expect(body).not.toContain('Entrar com TIDAL');
    expect(body).not.toContain('role="alert"');
  });

  it('a aba Editorial também carrega para visitante', async () => {
    vi.mocked(catalogHome).mockResolvedValueOnce(
      pagina({ sections: [secao({ id: 'staff_picks', title: 'Escolhas da equipe' })] }),
    );
    estadoHome.aba = 'editorial';

    await carregarHome('editorial');

    expect(vi.mocked(catalogHome).mock.calls[0]?.[0]).toMatchObject({ feed: 'editorial' });
    expect(corpo()).toContain('Escolhas da equipe');
  });
});

describe('da home sem sessão para a home logada', () => {
  it('um novo carregamento limpa o convite', async () => {
    vi.mocked(catalogHome).mockRejectedValueOnce(SEM_SESSAO);
    await carregarHome('for_you');
    expect(estadoHome.exigeLogin).toBe(true);

    sessaoAuth.concluirLogin({ signedIn: true, displayName: null });
    vi.mocked(catalogHome).mockResolvedValueOnce(pagina({ audience: 'user' }));
    await carregarHome('for_you');

    expect(estadoHome.exigeLogin).toBe(false);
    expect(estadoHome.pagina?.audience).toBe('user');
    expect(corpo()).not.toContain('Sua conta abre');
  });

  it('sessão que expira no meio do uso também vira convite', async () => {
    sessaoAuth.aplicar({ signedIn: true, displayName: 'Ana Souza' });
    vi.mocked(catalogHome).mockRejectedValueOnce(SEM_SESSAO);

    await carregarHome('for_you');

    expect(estadoHome.exigeLogin).toBe(true);
    expect(estadoHome.erro).toBeNull();
  });
});
