import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it, vi } from 'vitest';

vi.mock('../lib/tocador/Tocador.svelte', () => ({
  getTocador: () => ({
    atualizar: () => Promise.resolve(),
    tocarLista: () => Promise.resolve(true),
    faixaId: '',
    tocando: false,
  }),
  setTocador: () => {},
}));
import type { CatalogDetailItem, CollectionFeedEntry } from '../lib/ipc/types';
import Feed, {
  grupoDoFeed,
  mesDe,
  precisaDeLogin,
  rotaDaEntrada,
  secoesDoFeed,
  totalNaoVisto,
} from './Feed.svelte';

const fonte = readFileSync(new URL('./Feed.svelte', import.meta.url), 'utf8');

function item(extra: Partial<CatalogDetailItem> = {}): CatalogDetailItem {
  return {
    type: 'album',
    id: 'alb-1',
    title: 'Álbum Novo',
    subtitle: 'Artista Alfa',
    imageId: 'alb/1',
    quality: null,
    qualityTier: null,
    durationMs: null,
    trackNumber: null,
    volumeNumber: null,
    releaseDate: '2026-11-01',
    itemCount: 1,
    explicit: false,
    available: true,
    artistId: 'art-1',
    albumId: null,
    description: null,
    ...extra,
  };
}

function entrada(occurredAt: string, extra: Partial<CollectionFeedEntry> = {}): CollectionFeedEntry {
  return { occurredAt, seen: false, item: item(), ...extra };
}

const HOJE = new Date(2026, 10, 10);

describe('helpers do feed', () => {
  it('lê o mês de uma data ISO cortada e recusa data inválida', () => {
    expect(mesDe('2026-11-01')).toBe(2026 * 12 + 10);
    expect(mesDe('2026-11-01T00:00:00.000Z')).toBe(2026 * 12 + 10);
    expect(mesDe('ontem')).toBeNull();
    expect(mesDe('2026-13-01')).toBeNull();
    expect(mesDe('')).toBeNull();
  });

  it('agrupa este mês, mês passado e anteriores de forma tolerante', () => {
    expect(grupoDoFeed('2026-11-01', HOJE)).toBe('este_mes');
    expect(grupoDoFeed('2026-11-30', HOJE)).toBe('este_mes');
    expect(grupoDoFeed('2026-10-31', HOJE)).toBe('mes_passado');
    expect(grupoDoFeed('2026-08-28', HOJE)).toBe('anteriores');
    expect(grupoDoFeed('2025-12-31', new Date(2026, 0, 2))).toBe('mes_passado');
    expect(grupoDoFeed('', HOJE)).toBe('anteriores');
  });

  it('mantém a ordem do core e omite grupo vazio', () => {
    const secoes = secoesDoFeed(
      [
        entrada('2026-11-02'),
        entrada('2026-09-10', { seen: true }),
        entrada('2026-10-05'),
        entrada('2026-11-01'),
      ],
      HOJE,
    );

    expect(secoes.map((secao) => secao.id)).toEqual(['este_mes', 'mes_passado', 'anteriores']);
    expect(secoes[0]?.entradas.map((e) => e.occurredAt)).toEqual(['2026-11-02', '2026-11-01']);
    expect(secoes[1]?.entradas.map((e) => e.occurredAt)).toEqual(['2026-10-05']);
    expect(secoes[2]?.entradas.map((e) => e.occurredAt)).toEqual(['2026-09-10']);
  });

  it('omite grupos sem entrada', () => {
    const secoes = secoesDoFeed([entrada('2026-11-02')], HOJE);

    expect(secoes).toHaveLength(1);
    expect(secoes[0]?.id).toBe('este_mes');
  });

  it('abre álbum, mix e faixa nos destinos existentes', () => {
    expect(rotaDaEntrada(item())).toBe('#/detail/alb-1?tipo=album');
    expect(rotaDaEntrada(item({ type: 'playlist', id: 'mix-1' }))).toBe(
      '#/detail/mix-1?tipo=playlist',
    );
    expect(rotaDaEntrada(item({ type: 'track', id: 'trk-1', albumId: 'alb-9' }))).toBe(
      '#/detail/alb-9?tipo=album&faixa=trk-1',
    );
  });

  it('trata unauthorized como convite de login, não como erro', () => {
    expect(precisaDeLogin({ code: 'unauthorized', message: 'sessão necessária' })).toBe(true);
    expect(precisaDeLogin({ code: 'internal', message: 'falhou' })).toBe(false);
    expect(precisaDeLogin(null)).toBe(false);
  });

  it('usa o total de não vistos do contrato', () => {
    expect(totalNaoVisto(null)).toBe(0);
    expect(totalNaoVisto({ entries: [], unseenTotal: 3, images: null })).toBe(3);
  });
});

describe('fonte do feed', () => {
  it('pede collection.feed e desenha os estados comuns', () => {
    expect(fonte).toContain('collectionFeed');
    expect(fonte).toContain('Cartao');
    expect(fonte).toContain('Trilho');
    expect(fonte).toContain('Esqueleto');
    expect(fonte).toContain('Falha');
    expect(fonte).toContain('Vazio');
    expect(fonte).toContain('data-novo');
    expect(fonte).toContain('#/auth');
    expect(fonte).toContain('#/explore');
  });

  it('sessão expirada derruba o estado local de login', () => {
    expect(fonte).toContain('if (exigeLogin) sessaoAuth.encerrar()');
  });

  it('não usa HTML cru nem simula dado além do mock do navegador', () => {
    expect(fonte).not.toContain('{@html}');
  });
});

describe('título da página', () => {
  it('vai direto ao conteúdo, com h1 só para leitor de tela e foco da rota', () => {
    const { body } = render(Feed);

    expect(body).toContain(
      '<h1 id="feed-title" class="tl-visualmente-oculto" data-focus-key="route-feed" tabindex="-1">Feed</h1>',
    );
    expect(body.match(/<h1/g)).toHaveLength(1);
    expect(body).not.toContain('Seguindo');
    expect(body).not.toContain('Novidades de artistas');
    expect(body).not.toContain('class="abertura');
    expect(body).not.toContain('class="sobretitulo');
    expect(body).not.toContain('class="chamada');
  });

  it('mantém o convite de login sem sessão', () => {
    const { body } = render(Feed);

    expect(body).toContain('Entre para ver as novidades');
    expect(body).toContain('href="#/auth"');
  });

  it('anuncia a contagem de não vistos só para leitor de tela', () => {
    expect(fonte).toMatch(/<p class="tl-visualmente-oculto" aria-live="polite">/);
    expect(fonte).not.toContain('class="contagem"');
  });
});
