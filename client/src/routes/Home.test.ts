import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('../lib/tocador/Tocador.svelte', () => ({
  getTocador: () => ({
    atualizar: () => Promise.resolve(),
    faixaId: '',
    tocando: false,
  }),
  setTocador: () => {},
}));
import { sessaoAuth } from '../lib/ipc/sessaoAuth.svelte';
import { destinoFaixaNoAlbum } from '../components/comum/Trilho.svelte';

import type { CatalogHomeItem, CatalogHomePage, CatalogImageTemplate, CatalogHomeSection } from '../lib/ipc/types';
import Home, {
  ABAS_HOME,
  carregarHome,
  derivarRegiao,
  estadoHome,
  itemDoTrilho,
  trocarAba,
} from './Home.svelte';

const fonte = readFileSync(new URL('./Home.svelte', import.meta.url), 'utf8');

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
    ...extra,
  };
}

function secao(extra: Partial<CatalogHomeSection> = {}): CatalogHomeSection {
  return {
    id: 'featured_albums',
    kind: 'featured_albums',
    title: 'Álbuns em destaque',
    subtitle: null,
    layout: 'grid',
    items: [item()],
    nextCursor: null,
    requiresSession: false,
    ...extra,
  };
}

function travada(extra: Partial<CatalogHomeSection> = {}): CatalogHomeSection {
  return secao({
    id: 'made_for_you',
    kind: 'generic',
    title: 'Feito para você',
    items: [],
    requiresSession: true,
    ...extra,
  });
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
  return render(Home).body;
}

function limpar(): void {
  estadoHome.carregando = false;
  estadoHome.aba = 'for_you';
  estadoHome.pagina = null;
  estadoHome.erro = null;
  estadoHome.offline = false;
  sessaoAuth.encerrar();
}

beforeEach(limpar);
afterEach(limpar);

describe('home deslogada', () => {
  it('mostra os trilhos públicos vindos do core', () => {
    estadoHome.pagina = pagina({
      sections: [
        secao({ id: 'popular_artists', title: 'Artistas populares', items: [item({ type: 'artist', id: 'art-1', title: 'Artista Alfa', subtitle: null })] }),
        secao(),
      ],
    });

    const body = corpo();

    expect(body).toContain('Artistas populares');
    expect(body).toContain('Álbuns em destaque');
    expect(body.match(/class="trilho /g)).toHaveLength(2);
    expect(body).toContain('data-tipo="artist"');
  });

  it('transforma a seção travada em convite, nunca em conteúdo', () => {
    estadoHome.pagina = pagina({ sections: [secao(), travada()] });

    const body = corpo();

    expect(body).toContain('Feito para você');
    expect(body).toContain('Entrar com TIDAL');
    expect(body).toContain('href="#/auth"');
    expect(body.match(/class="trilho /g)).toHaveLength(1);
  });

  it('não desenha item de seção travada para quem está deslogado', () => {
    estadoHome.pagina = pagina({
      sections: [secao(), travada({ items: [item({ id: 'p-privada', title: 'Minha Playlist' })] })],
    });

    expect(corpo()).not.toContain('Minha Playlist');
  });

  it('álbum sem artista não inventa artista fake', () => {
    expect(fonte).not.toContain('fake-art-01');
    expect(itemDoTrilho(item({ artistId: null })).artistaId).toBeNull();
    expect(itemDoTrilho(item({ artistId: 'art-9' })).artistaId).toBe('art-9');
  });

  it('não oferece herói de continuar sem sessão', () => {
    estadoHome.pagina = pagina({ sections: [secao(), travada()] });

    expect(corpo()).not.toContain('Continuar ouvindo');
  });
});

describe('home logada', () => {
  beforeEach(() => sessaoAuth.aplicar({ signedIn: true, displayName: 'Ana Souza' }));

  it('abre com o herói da primeira seção, sem barra quando o core não manda tempos', () => {
    estadoHome.pagina = pagina({
      audience: 'user',
      sections: [
        travada({
          items: [item({ type: 'playlist', id: 'p-1', title: 'Minha Playlist', subtitle: 'Você', quality: null })],
        }),
        secao(),
      ],
    });

    const body = corpo();

    expect(body).toContain('Continuar ouvindo');
    expect(body).toContain('Minha Playlist');
    expect(body).not.toContain('progressbar');
  });

  it('não oferece o convite de entrada quando a página é da sessão', () => {
    estadoHome.pagina = pagina({
      audience: 'user',
      sections: [travada({ items: [item({ id: 'p-1', title: 'Minha Playlist' })] }), secao()],
    });

    expect(corpo()).not.toContain('Entrar com TIDAL');
  });

  it('usa o primeiro item do feed no herói e toca ao continuar', () => {
    estadoHome.pagina = pagina({
      audience: 'user',
      sections: [
        travada({
          items: [item({ type: 'track', id: 'trk-1', title: 'Maré de Vidro', subtitle: 'Íris Cobalto' })],
        }),
      ],
    });

    const body = corpo();

    expect(body).toContain('Continuar ouvindo');
    expect(body).toContain('Maré de Vidro');
    expect(fonte).toContain('secaoDoDestaque');
    expect(fonte).toContain('tocarCartao(itemDoTrilho(destaque), secaoDoDestaque?.title');
    expect(fonte).toContain('aoVerDetalhe={() => abrirItem(destaque.id');
  });

  it('não desenha o herói quando o feed não traz item', () => {
    estadoHome.pagina = pagina({ audience: 'user', sections: [travada()] });

    expect(corpo()).not.toContain('Continuar ouvindo');
  });

  it('descarta seção travada vazia e não inventa herói com página de visitante', () => {
    estadoHome.pagina = pagina({ audience: 'guest', sections: [secao(), travada()] });

    const body = corpo();

    expect(body).not.toContain('Feito para você');
    expect(body).not.toContain('Continuar ouvindo');
    expect(body).toContain('Álbuns em destaque');
  });
});

describe('home carregando, vazia e com falha', () => {
  it('mostra esqueleto neutro, sem dado, enquanto o core responde', () => {
    estadoHome.carregando = true;

    const body = corpo();

    expect(body).toContain('role="status"');
    expect(body).toContain('Carregando a home');
    expect(body).not.toContain('class="trilho ');
    expect(body).not.toContain('class="heroi ');
  });

  it('anuncia a falha com vazio de erro e oferece tentar de novo', () => {
    estadoHome.erro = 'engine_unavailable: taluned-win não está rodando';

    const body = corpo();

    expect(body).toContain('role="alert"');
    expect(body).toContain('data-tom="erro"');
    expect(body).toContain('taluned-win não está rodando');
    expect(body).toContain('Tentar de novo');
    expect(body).toContain('Engine indisponível');
  });

  it('não desenha seção quando a página volta vazia', () => {
    estadoHome.pagina = pagina({ sections: [] });

    const body = corpo();

    expect(body).toContain('data-tom="neutro"');
    expect(body).toContain('Nada para mostrar ainda');
    expect(body).not.toContain('class="trilho ');
  });

  it('sessão expirada derruba o estado local de login', () => {
    expect(fonte).toContain('if (estadoHome.exigeLogin) sessaoAuth.encerrar()');
  });
});

describe('grade compacta', () => {
  it('renderiza a seção contínua como grade com os itens da seção', () => {
    estadoHome.pagina = pagina({
      sections: [secao({ id: 'novidades', title: 'Novidades', nextCursor: 'cur-1' })],
    });

    const body = corpo();

    expect(body).toContain('grade-paginada');
    expect(body).toContain('Novidades');
    expect(body).toContain('Álbum Um');
    expect(body).not.toContain('class="trilho ');
  });

  it('mantém a seção sem cursor no trilho', () => {
    estadoHome.pagina = pagina({ sections: [secao()] });

    const body = corpo();

    expect(body).toContain('class="trilho ');
    expect(body).not.toContain('grade-paginada');
  });
});

describe('snapshot da home', () => {
  it('restaura o disco ao montar e salva a página ao carregar', () => {
    expect(fonte).toContain("from '../lib/homeSnapshot.svelte'");
    expect(fonte).toContain('homeSnapshot.restaurar(aba)');
    expect(fonte).toContain('homeSnapshot.salvar(feed, pagina)');
  });

  it('restaura uma vez fora do tracking para não afogar o engine em loop', () => {
    expect(fonte).toContain('snapshotRestaurado');
    expect(fonte).toContain('untrack(() => {');
  });
});

describe('trilho com paginação', () => {
  it('só oferece ver tudo quando o core manda next_cursor', () => {
    estadoHome.pagina = pagina({
      sections: [secao({ id: 'popular_artists', title: 'Artistas populares', nextCursor: 'cur-1' }), secao()],
    });

    expect(corpo().match(/>Ver todos<\/a>/g)).toHaveLength(1);
  });

  it('abre a listagem real da seção pelo cursor, nunca a busca', () => {
    estadoHome.pagina = pagina({
      sections: [secao({ id: 'popular_artists', title: 'Artistas populares', nextCursor: 'cur-1' })],
    });

    const body = corpo();


    expect(body).toContain('href="#/view-all?cursor=cur-1&amp;titulo=Artistas+populares"');
    expect(body).not.toContain('href="#/search"');
  });

  it('leva a seção de mixes direto para a página de mixes e rádios', () => {
    estadoHome.pagina = pagina({
      sections: [secao({ id: 'my_mixes', kind: 'mix_list', title: 'Seus mixes', nextCursor: 'cur-9' })],
    });

    const body = corpo();

    expect(body).toContain('href="#/library/mixes"');
    expect(body).not.toContain('view-all');
  });
});

describe('tile minhas músicas', () => {
  it('mostra atalho para as faixas da coleção quando logado', () => {
    sessaoAuth.aplicar({ signedIn: true, displayName: 'Ana Souza' });
    estadoHome.pagina = pagina({ audience: 'user', sections: [secao()] });

    const body = corpo();

    expect(body).toContain('href="#/library/faixas"');
    expect(body).toContain('Minhas músicas');
  });

  it('esconde o atalho das faixas quando deslogado', () => {
    estadoHome.pagina = pagina({ sections: [secao()] });

    expect(corpo()).not.toContain('href="#/library/faixas"');
  });

  it('tile tem capa em degradê com coração, só com tokens', () => {
    sessaoAuth.aplicar({ signedIn: true, displayName: 'Ana Souza' });
    estadoHome.pagina = pagina({ audience: 'user', sections: [secao()] });

    const body = corpo();
    const css = fonte.slice(fonte.indexOf('<style>'));

    expect(body).toContain('tile-musicas');
    expect(body).toContain('bx-heart');
    expect(body).toContain('aria-label="Abrir minhas músicas"');
    expect(css).toContain('linear-gradient');
    expect(css).toContain('var(--tl-accent-efetivo)');
  });
});

describe('item de trilho', () => {
  it('mantém o álbum da faixa para abrir a página do álbum com a faixa destacada', () => {
    const trilho = itemDoTrilho({
      type: 'track',
      id: '568804359',
      title: 'Wilderness Of Lovers',
      subtitle: 'MOKOŠ',
      imageId: '5e73bdd3/08b4/4ffe/97ca/193985106166',
      quality: 'HI_RES_LOSSLESS',
      qualityTier: 'hi_res',
      artistId: '87947295',
      albumId: '568804358',
      explicit: false,
    });

    expect(trilho.albumId).toBe('568804358');
    expect(destinoFaixaNoAlbum(trilho.albumId!, trilho.id)).toBe(
      '#/detail/568804358?tipo=album&faixa=568804359',
    );
  });
});

describe('abas da home', () => {
  it('mostra For you, Editorial e Uploads com a aba ativa marcada', () => {
    const body = corpo();

    expect(ABAS_HOME.map((aba) => aba.rotulo)).toEqual(['For you', 'Editorial', 'Uploads']);
    expect(body.match(/role="tab"/g)).toHaveLength(3);
    expect(body).toContain('>For you</button>');
    expect(body).toContain('>Editorial</button>');
    expect(body).toContain('>Uploads</button>');
    expect(body).toContain('aria-selected="true"');
  });

  it('usa tablist com um único tab no fluxo de teclado', () => {
    const body = corpo();

    expect(body).toContain('role="tablist"');
    expect(body).toContain('aria-label="Feeds da home"');
    expect(body.match(/role="tab"[^>]*tabindex="0"/g)).toHaveLength(1);
    expect(body.match(/role="tab"[^>]*tabindex="-1"/g)).toHaveLength(2);
    expect(fonte).toContain("evento.key !== 'ArrowLeft'");
    expect(fonte).toContain("evento.key !== 'ArrowRight'");
    expect(fonte).toContain("evento.key !== 'Home'");
    expect(fonte).toContain("evento.key !== 'End'");
    expect(fonte).toContain('evento.preventDefault()');
    expect(fonte).toContain('proxima.focus()');
  });

  it('não repete título e chamada no topo dos feeds', () => {
    const body = corpo();

    expect(body).toContain('data-focus-key="route-home"');
    expect(fonte).toContain('class="tl-visualmente-oculto"');
    expect(body).not.toContain('O que a sua sessão traz, feed por feed.');
    expect(body).not.toContain('Ouça em alta fidelidade.');
  });

  it('desenha o controle segmentado só com token e foco visível', () => {
    const segmentado = readFileSync(
      new URL('../components/comum/Segmentado.svelte', import.meta.url),
      'utf8',
    );
    const botao = readFileSync(
      new URL('../components/comum/BotaoSegmentado.svelte', import.meta.url),
      'utf8',
    );

    expect(segmentado).toContain('border-radius: var(--tl-radius-pill)');
    expect(segmentado).toContain('background-color: var(--tl-color-surface-raised)');
    expect(botao).toContain('min-block-size: var(--tl-size-control-height-desktop)');
    expect(botao).toContain('border-radius: var(--tl-radius-pill)');
    expect(botao).toContain('&:focus-visible');
    expect(botao).toContain('var(--tl-size-focus-ring)');
    expect(botao).toContain("&[aria-selected='true']");
    expect(botao).not.toContain('.aba.ativa');
    expect(fonte).not.toContain('.aba {');
  });

  it('pinta o feed da aba escolhida sem misturar as seções das outras', () => {
    trocarAba('editorial');
    estadoHome.pagina = pagina({
      sections: [secao({ id: 'staff_picks', title: 'Escolhas da equipe' })],
    });

    const body = corpo();

    expect(estadoHome.aba).toBe('editorial');
    expect(body).toContain('Escolhas da equipe');
    expect(body).not.toContain('Álbuns em destaque');
    expect(body).toContain('aria-controls="home-painel"');
  });

  it('cai em vazio neutro em Uploads, sem pedir o feed e sem erro', async () => {
    trocarAba('uploads');
    await carregarHome('uploads');

    const body = corpo();

    expect(body).toContain('>Uploads</button>');
    expect(estadoHome.erro).toBeNull();
    expect(estadoHome.carregando).toBe(false);
    expect(body).toContain('data-tom="neutro"');
    expect(body).toContain('Uploads chegam aqui quando o catálogo publicar a aba');
    expect(body).not.toContain('role="alert"');
    expect(body).not.toContain('data-tom="erro"');
    expect(body).not.toContain('Tentar de novo');
  });

  it('não simula conteúdo nem reaproveita o vazio genérico da home', async () => {
    trocarAba('uploads');
    await carregarHome('uploads');

    const body = corpo();

    expect(body).not.toContain('Nada para mostrar ainda');
    expect(body).not.toContain('class="trilho ');
    expect(body).not.toContain('class="heroi ');
  });

  it('limpa o erro da aba anterior ao entrar em Uploads', async () => {
    estadoHome.erro = 'feed anterior indisponível';
    trocarAba('uploads');

    await carregarHome('uploads');

    expect(estadoHome.erro).toBeNull();
    expect(corpo()).not.toContain('feed anterior indisponível');
  });
});

describe('play no hover da capa', () => {
  it('trilho e cartão chamam tocarCartao no hover', () => {
    expect(fonte).toContain('tocarCartao');
    expect(fonte).toContain('aoTocarItem={(item) => void tocarCartao(item, secao.title)}');
    expect(fonte).toContain('item.tipo === \'playlist\'');
    expect(fonte).toContain('catalogPlaylist(item.id)');
    expect(fonte).toContain('aoTocar={() => void tocarCartao(item)}');
    expect(fonte).toContain('queueTrack(item.id)');
    expect(fonte).toContain('tocador.tocarLista(ids, 0, origem)');
    expect(fonte).toContain('origemDaColecao(item.tipo, item.id, item.titulo)');
    expect(fonte).not.toContain('queuePlay(ids');
  });
});

describe('selo do cartão', () => {
  it('cartão não mostra selo de qualidade, nem para MAX', () => {
    estadoHome.pagina = pagina({
      sections: [
        secao({
          items: [
            item({ id: 'com-selo', quality: 'HIRES_LOSSLESS', qualityTier: 'hi_res' }),
            item({ id: 'sem-selo', quality: 'LOSSLESS', qualityTier: 'lossless' }),
          ],
        }),
      ],
    });

    const body = corpo();

    expect(body).not.toContain('MAX');
    expect(body).not.toContain('selo-qualidade');
  });
});

describe('região do navegador', () => {
  it('traduz o idioma do navegador em país e locale', () => {
    expect(derivarRegiao('pt-BR')).toEqual({ country: 'BR', locale: 'pt-BR' });
    expect(derivarRegiao('zh-Hant-TW')).toEqual({ country: 'TW', locale: 'zh-Hant-TW' });
  });

  it('não inventa país quando o idioma não traz região', () => {
    expect(derivarRegiao('en')).toEqual({ country: null, locale: 'en' });
    expect(derivarRegiao('   ')).toEqual({ country: null, locale: null });
  });
});

describe('largura de leitura e capas', () => {
  it('centraliza o próprio conteúdo no limite de leitura', () => {
    const css = fonte.slice(fonte.indexOf('<style>'));

    expect(css).toMatch(/\.rota \{[^}]*max-inline-size: var\(--tl-size-content-max\);/);
    expect(css).toMatch(/\.rota \{[^}]*margin-inline: auto;/);
  });

  it('passa o template de capa para o herói e para os cartões', () => {
    sessaoAuth.aplicar({ signedIn: true, displayName: 'Ana Souza' });
    estadoHome.pagina = pagina({
      audience: 'user',
      images: TEMPLATE,
      sections: [
        travada({
          items: [item({ id: 'p-1', title: 'Minha Playlist', imageId: 'pl/1' })],
        }),
        secao(),
      ],
    });

    const body = corpo();

    expect(body).toContain('src="talune-cover://localhost/image%2F640%2Fpl%2F1"');
    expect(body).toContain('src="talune-cover://localhost/image%2F320%2Falb%2F1"');
    expect(body).not.toContain('images.example');
  });
});

describe('capa do herói do último ouvido', () => {
  const heroiDoHistorico = fonte.slice(
    fonte.indexOf('{#if ultimoOuvido}'),
    fonte.indexOf('{:else if destaque}'),
  );

  it('usa o molde local, porque a capa vem da biblioteca e não da página do catálogo', () => {
    expect(heroiDoHistorico).toContain('images={imagens ?? MOLDE_DE_CAPA_LOCAL}');
    expect(fonte).toContain("import { MOLDE_DE_CAPA_LOCAL } from '../lib/ipc/capas';");
  });

  it('o herói do destaque do catálogo segue com o molde da página', () => {
    const heroiDoDestaque = fonte.slice(fonte.indexOf('{:else if destaque}'), fonte.indexOf('{#each trilhos'));

    expect(heroiDoDestaque).toContain('images={imagens}');
  });
});

describe('tripwires da tela', () => {
  it('consome o comando tipado e não monta HTML cru', () => {
    expect(fonte).toContain("from '../lib/ipc/commands'");
    expect(fonte).toContain('catalogHome');
    expect(fonte).toContain("from '../lib/ipc/regiao'");
    expect(fonte).toContain('derivarRegiao');
    expect(fonte).not.toContain('{@html}');
    expect(fonte).not.toContain('invoke(');
  });

  it('monta a tela sobre os componentes comuns de catálogo', () => {
    expect(fonte).toContain("from '../components/comum/HeroContinuar.svelte'");
    expect(fonte).toContain("from '../components/comum/Trilho.svelte'");
    expect(fonte).toContain("from '../components/comum/Vazio.svelte'");
    expect(fonte).toContain('data-focus-key="route-home"');
  });

  it('não guarda dado fictício de vitrine', () => {
    expect(fonte).not.toContain('vitrine');
    expect(fonte).not.toContain('fictíci');
  });
});
