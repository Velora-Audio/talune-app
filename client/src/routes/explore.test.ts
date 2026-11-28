import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('../lib/tocador/Tocador.svelte', () => ({
  getTocador: () => ({
    atualizar: () => Promise.resolve(),
    tocarLista: () => Promise.resolve(true),
    faixaId: '',
    tocando: false,
  }),
  setTocador: () => {},
}));
import { sessaoAuth } from '../lib/ipc/sessaoAuth.svelte';
import type {
  CatalogHomeItem,
  CatalogHomePage,
  CatalogHomeSection,
  CatalogImageTemplate,
} from '../lib/ipc/types';
import { routes } from '../lib/router/routes';
import Explore, {
  LIMITE_EXPLORAR,
  estadoExplorar,
  itemDoTrilho,
  secoesDeDescoberta,
  temVideo,
} from './Explore.svelte';

const fonte = readFileSync(new URL('./Explore.svelte', import.meta.url), 'utf8');

const TEMPLATE: CatalogImageTemplate = {
  url: 'https://images.example/{id}/{size}x{size}.jpg',
  sizes: [80, 160, 320, 640],
};

function item(extra: Partial<CatalogHomeItem> = {}): CatalogHomeItem {
  return {
    type: 'album',
    id: 'album-1',
    title: 'Álbum Um',
    subtitle: 'Artista Alfa',
    imageId: 'alb/1',
    quality: 'LOSSLESS',
    qualityTier: null,
    artistId: 'art-1',
    albumId: null,
    explicit: false,
    ...extra,
  };
}

function video(extra: Partial<CatalogHomeItem> = {}): CatalogHomeItem {
  return item({
    type: 'video',
    id: 'video-1',
    title: 'Clipe Um',
    subtitle: 'Artista Alfa',
    imageId: null,
    quality: null,
    ...extra,
  });
}

function secao(extra: Partial<CatalogHomeSection> = {}): CatalogHomeSection {
  return {
    id: 'explore.new',
    kind: 'new_releases',
    title: 'Novidades',
    subtitle: null,
    layout: 'grid',
    items: [item()],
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

function corpo(): string {
  return render(Explore).body;
}

function limpar(): void {
  estadoExplorar.carregando = false;
  estadoExplorar.pagina = null;
  estadoExplorar.erro = null;
  estadoExplorar.offline = false;
  estadoExplorar.exigeLogin = false;
  sessaoAuth.encerrar();
}

beforeEach(limpar);
afterEach(limpar);

describe('tela de explorar', () => {
  it('registra a rota própria na tabela do roteador', () => {
    expect(routes['/explore']).toBe(Explore);
  });

  it('vai direto ao conteúdo, com título só para leitor de tela', () => {
    const body = corpo();

    expect(body).toContain('data-focus-key="route-explore"');
    expect(body).toContain('class="tl-visualmente-oculto"');
    expect(body).toContain('>Explorar</h1>');
    expect(body).not.toContain('Descobrir');
    expect(body).not.toContain('O Feed é');
    expect(body).not.toContain('catálogo inteiro');
    expect(body).not.toContain('class="abertura"');
    expect(body).not.toContain('class="sobretitulo"');
    expect(body).not.toContain('class="chamada"');
  });
});

describe('seções do core', () => {
  it('desenha Novidades, Principais e Vídeos na ordem do core', () => {
    estadoExplorar.pagina = pagina({
      sections: [
        secao(),
        secao({
          id: 'explore.top',
          kind: 'top_hits',
          title: 'Principais',
          layout: 'list',
          items: [item({ type: 'track', id: 'trk-1', title: 'Faixa Um' })],
        }),
        secao({
          id: 'explore.videos',
          kind: 'videos',
          title: 'Vídeos',
          items: [video()],
        }),
      ],
    });

    const body = corpo();

    expect(body.match(/class="trilho /g)).toHaveLength(3);
    expect(body).toContain('Novidades');
    expect(body).toContain('Principais');
    expect(body).toContain('Vídeos');
    expect(body.indexOf('Novidades')).toBeLessThan(body.indexOf('Principais'));
    expect(body.indexOf('Principais')).toBeLessThan(body.indexOf('Vídeos'));
  });

  it('descarta seção sem item e seção travada para quem está deslogado', () => {
    estadoExplorar.pagina = pagina({
      sections: [
        secao({ id: 'vazia', title: 'Sem item', items: [] }),
        secao({ id: 'travada', title: 'Só com conta', items: [item()], requiresSession: true }),
      ],
    });

    const body = corpo();

    expect(body).not.toContain('Sem item');
    expect(body).not.toContain('Álbum Um');
    expect(body.match(/class="trilho /g)).toBeNull();
    expect(body).toContain('Sua conta abre esta descoberta');
  });

  it('mostra a seção travada para quem está logado', () => {
    sessaoAuth.aplicar({ signedIn: true, displayName: 'Ana Souza' });
    estadoExplorar.pagina = pagina({
      sections: [
        secao({ id: 'travada', title: 'Só com conta', items: [item()], requiresSession: true }),
      ],
    });

    expect(corpo()).toContain('Só com conta');
  });

  it('transforma a seção travada em convite e não em conteúdo', () => {
    estadoExplorar.pagina = pagina({
      sections: [secao({ id: 'travada', title: 'Sua seleção', items: [item()], requiresSession: true })],
    });

    const body = corpo();

    expect(body).toContain('Sua seleção');
    expect(body).toContain('Sua conta abre esta descoberta');
    expect(body).toContain('href="#/auth"');
    expect(body.match(/class="trilho /g)).toBeNull();
  });
});

describe('sem índice de pílulas', () => {
  it('não ancora seções: ficam os trilhos, sem fileira de atalhos', () => {
    estadoExplorar.pagina = pagina({
      sections: [
        secao(),
        secao({ id: 'explore.videos', kind: 'videos', title: 'Vídeos', items: [video()] }),
      ],
    });

    const body = corpo();

    expect(body).not.toContain('Nesta página');
    expect(body).not.toContain('aria-label="Seções do Explorar"');
    expect(body).not.toMatch(/class="pilula/);
    expect(body).not.toContain('<nav');
    expect(body).toContain('Novidades');
    expect(body).toContain('Vídeos');
  });

  it('mostra h2 e subtítulo de cada seção, com os textos que o core mandou', () => {
    estadoExplorar.pagina = pagina({
      sections: [
        secao({ subtitle: 'Lançamentos da semana' }),
        secao({ id: 'explore.videos', kind: 'videos', title: 'Vídeos', items: [video()] }),
      ],
    });

    const body = corpo();

    expect(body.match(/<h2 class="titulo/g)).toHaveLength(2);
    expect(body).toMatch(/<h2 class="titulo[^"]*">Novidades<\/h2>/);
    expect(body).toMatch(/<h2 class="titulo[^"]*">Vídeos<\/h2>/);
    expect(body).toMatch(/<p class="subtitulo[^"]*">Lançamentos da semana<\/p>/);
    expect(body.match(/<p class="subtitulo/g)).toHaveLength(1);
    expect(body.match(/class="trilho /g)).toHaveLength(2);
  });

  it('não usa id de âncora nas seções e mantém um único h1', () => {
    estadoExplorar.pagina = pagina({
      sections: [
        secao(),
        secao({ id: 'explore.videos', kind: 'videos', title: 'Vídeos', items: [video()] }),
      ],
    });

    const body = corpo();

    expect(body).not.toContain('id="explorar-');
    expect(body.match(/<nav/g)).toBeNull();
    expect(body.match(/<h1/g)).toHaveLength(1);
  });

  it('desenha as setas de cada trilho com o nome da seção', () => {
    estadoExplorar.pagina = pagina();

    const body = corpo();

    expect(body).toContain('Anterior: Novidades');
    expect(body).toContain('Próximo: Novidades');
  });

});

describe('vídeos', () => {
  it('mostra moldura 16:9 e selo de vídeo sem inventar capa', () => {
    estadoExplorar.pagina = pagina({
      sections: [secao({ id: 'explore.videos', kind: 'videos', title: 'Vídeos', items: [video()] })],
    });

    const body = corpo();

    expect(body).toContain('data-tipo="video"');
    expect(body).toContain('bx-movie-play');
    expect(body).toContain('>Vídeo</span>');
    expect(body).toContain('Clipe Um');
    expect(body).not.toContain('talune-cover');
    expect(fonte).toMatch(/\.video-quadro \{[^}]*aspect-ratio: 16 \/ 9;/);
  });

  it('não oferece abrir nem tocar vídeo sem método no shell', () => {
    estadoExplorar.pagina = pagina({
      sections: [secao({ id: 'explore.videos', kind: 'videos', title: 'Vídeos', items: [video()] })],
    });

    const body = corpo();

    expect(body).not.toContain('aria-label="Abrir Clipe Um"');
    expect(body).not.toContain('aria-label="Reproduzir Clipe Um"');
    expect(body).toContain('Vídeos aparecem só para descoberta');
  });

  it('não desenha a nota de vídeo em seção sem vídeo', () => {
    estadoExplorar.pagina = pagina();

    expect(corpo()).not.toContain('Vídeos aparecem só para descoberta');
  });
});

describe('carregando, erro e vazio', () => {
  it('mostra esqueleto neutro enquanto o core responde', () => {
    estadoExplorar.carregando = true;

    const body = corpo();

    expect(body).toContain('role="status"');
    expect(body).toContain('Carregando o Explorar');
    expect(body).not.toContain('class="trilho ');
  });

  it('anuncia a falha com tentar de novo', () => {
    estadoExplorar.erro = 'engine_unavailable: taluned-win não está rodando';

    const body = corpo();

    expect(body).toContain('role="alert"');
    expect(body).toContain('Engine indisponível');
    expect(body).toContain('Tentar de novo');
  });

  it('sem sessão mostra o convite de login, sem falha técnica', () => {
    estadoExplorar.exigeLogin = true;

    const body = corpo();

    expect(body).toContain('href="#/auth"');
    expect(body).not.toContain('Tentar de novo');
  });

  it('cai em vazio quando o core responde sem seção', () => {
    estadoExplorar.pagina = pagina({ sections: [] });

    const body = corpo();

    expect(body).toContain('O catálogo não trouxe nada para explorar');
    expect(body).not.toContain('class="trilho ');
  });
});

describe('sem link morto', () => {
  it('não oferece ver tudo enquanto o contrato não tem página de seção', () => {
    estadoExplorar.pagina = pagina({ sections: [secao({ nextCursor: 'cur-1' })] });

    expect(corpo()).not.toContain('Ver tudo');
  });
});

describe('helpers', () => {
  it('mantém o tipo e a imagem do item do core', () => {
    const trilho = itemDoTrilho(item({ type: 'track', id: 'trk-1', albumId: 'alb-9' }));

    expect(trilho.tipo).toBe('track');
    expect(trilho.imagemId).toBe('alb/1');
    expect(trilho.albumId).toBe('alb-9');
  });

  it('não inventa artista nem álbum ausentes no contrato', () => {
    const trilho = itemDoTrilho(item({ artistId: null, albumId: null }));

    expect(trilho.artistaId).toBeNull();
    expect(trilho.albumId).toBeNull();
  });

  it('filtra seções vazias e travadas conforme a sessão', () => {
    const lista = [
      secao(),
      secao({ id: 'vazia', items: [] }),
      secao({ id: 'travada', requiresSession: true }),
    ];

    expect(secoesDeDescoberta(pagina({ sections: lista }), false).map((s) => s.id)).toEqual([
      'explore.new',
    ]);
    expect(secoesDeDescoberta(pagina({ sections: lista }), true).map((s) => s.id)).toEqual([
      'explore.new',
      'travada',
    ]);
  });

  it('reconhece seção com vídeo pelo tipo do item', () => {
    expect(temVideo(secao({ items: [video()] }))).toBe(true);
    expect(temVideo(secao())).toBe(false);
  });

  it('pede o limite da tela ao core', () => {
    expect(LIMITE_EXPLORAR).toBe(20);
  });
});

describe('tripwires da tela', () => {
  it('consome o comando tipado e não monta HTML cru', () => {
    expect(fonte).toContain("from '../lib/ipc/commands'");
    expect(fonte).toContain('catalogExplore');
    expect(fonte).toContain('derivarRegiao');
    expect(fonte).not.toContain('{@html}');
    expect(fonte).not.toContain('invoke(');
    expect(fonte).not.toContain('fetch(');
  });

  it('não desenha gênero, humor ou década sem campo do contrato', () => {
    expect(fonte).not.toContain('gênero');
    expect(fonte).not.toContain('humor');
    expect(fonte).not.toContain('década');
  });

  it('centraliza o conteúdo e acerta o foco da rota', () => {
    const css = fonte.slice(fonte.indexOf('<style>'));

    expect(css).toMatch(/\.rota \{[^}]*max-inline-size: var\(--tl-size-content-max\);/);
    expect(css).toMatch(/\.rota \{[^}]*margin-inline: auto;/);
    expect(corpo()).toContain('data-focus-key="route-explore"');
  });

  it('desenha o heading e o subtítulo de cada seção pelo trilho', () => {
    expect(fonte).not.toContain('tituloVisivel');
    expect(fonte).toContain('titulo={secao.title}');
    expect(fonte).toContain('subtitulo={secao.subtitle}');
  });
});

describe('região do navegador', () => {
  it('envia região e limite ao core pela carga', () => {
    expect(fonte).toContain('catalogExplore({ limit: LIMITE_EXPLORAR, country, locale })');
  });
});

describe('carga da página', () => {
  it('não chama o core ao montar em teste de servidor', () => {
    expect(estadoExplorar.pagina).toBeNull();
    expect(estadoExplorar.carregando).toBe(false);
    expect(corpo()).toContain('O catálogo não trouxe nada para explorar');
  });
});

describe('intenção de tocar', () => {
  it('trata álbum, artista e playlist com o comando certo e vídeo sem ação', () => {
    expect(fonte).toContain('catalogArtist(item.id)');
    expect(fonte).toContain('catalogPlaylist(item.id)');
    expect(fonte).toContain('catalogAlbum(item.id)');
    expect(fonte).toContain("if (item.tipo === 'video') return;");
    expect(fonte).toContain("origemDaSecao('Explorar')");
  });
});

describe('imagens', () => {
  it('passa o template de capa do core para os cartões', () => {
    estadoExplorar.pagina = pagina({ images: TEMPLATE });

    expect(corpo()).toContain('src="talune-cover://localhost/image%2F320%2Falb%2F1"');
  });
});
