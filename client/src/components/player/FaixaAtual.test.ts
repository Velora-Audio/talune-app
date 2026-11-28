import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import type { FotoFaixa } from '../../lib/tocador/Tocador.svelte';
import FaixaAtual from './FaixaAtual.svelte';

const fonte = readFileSync(new URL('./FaixaAtual.svelte', import.meta.url), 'utf8');

function foto(parcial: Partial<FotoFaixa> = {}): FotoFaixa {
  return {
    idFaixa: '14234195',
    titulo: 'Maré Alta',
    artista: 'Vidro',
    album: 'Maré de Vidro',
    capa: 'https://images.example/ab/160x160.jpg',
    ...parcial,
  };
}

describe('FaixaAtual', () => {
  it('mostra título, artista e capa que o core entregou', () => {
    const { body } = render(FaixaAtual, {
      props: { trackId: '14234195', foto: foto(), origem: null },
    });

    expect(body).toContain('Maré Alta');
    expect(body).toContain('Vidro');
    expect(body).toContain('src="https://images.example/ab/160x160.jpg"');
    expect(body).not.toContain('>14234195<');
  });

  it('remonta a capa quando a url muda para não herdar a imagem anterior', () => {
    expect(fonte).toContain('{#key atual.capa}');
  });

  it('revela o texto truncado no title', () => {
    const { body } = render(FaixaAtual, {
      props: { trackId: '14234195', foto: foto(), origem: null },
    });

    expect(body).toContain('title="Maré Alta"');
    expect(body).toContain('title="Vidro"');
  });

  it('sem artista, mostra a origem da fila em linha própria', () => {
    const { body } = render(FaixaAtual, {
      props: {
        trackId: '14234195',
        foto: foto({ artista: null }),
        origem: { kind: 'album', title: 'Maré de Vidro' },
      },
    });

    expect(body).toContain('class="fila-origem ');
    expect(body).toContain('title="Maré de Vidro"');
  });

  it('enquanto o metadado não chega, mostra carregando e nunca o id', () => {
    const { body } = render(FaixaAtual, {
      props: { trackId: '14234195', foto: null, origem: null },
    });

    expect(body).toContain('Carregando…');
    expect(body).not.toContain('14234195');
    expect(body).not.toContain('<img');
  });

  it('metadado pendente desenha o placeholder do artista, nunca uma linha vazia que encolhe', () => {
    for (const lcd of [false, true]) {
      const { body } = render(FaixaAtual, {
        props: { trackId: '14234195', foto: null, origem: null, lcd },
      });

      expect(body).toContain('data-placeholder');
      expect(body).toContain('origem-placeholder');
      expect(body).toContain('titulo carregando');
      expect(body).not.toContain('14234195');
    }
  });

  it('o placeholder não é anunciado nem vira texto falso', () => {
    const { body } = render(FaixaAtual, {
      props: { trackId: '14234195', foto: null, origem: null },
    });

    expect(body).toMatch(/<p class="origem origem-placeholder[^"]*"[^>]*aria-hidden="true"/);
    expect(body).not.toContain('title=""');
  });

  it('foto da faixa anterior conta como pendente e não mostra o artista antigo', () => {
    const { body } = render(FaixaAtual, {
      props: {
        trackId: '14234195',
        foto: foto({ idFaixa: '99', titulo: 'Faixa Velha', artista: 'Artista Velho' }),
        origem: null,
      },
    });

    expect(body).toContain('data-placeholder');
    expect(body).not.toContain('Artista Velho');
    expect(body).not.toContain('Faixa Velha');
  });

  it('com metadado entregue, o placeholder some e o artista aparece', () => {
    const { body } = render(FaixaAtual, {
      props: { trackId: '14234195', foto: foto(), origem: null },
    });

    expect(body).not.toContain('data-placeholder');
    expect(body).not.toContain('origem-placeholder');
    expect(body).toContain('Vidro');
  });

  it('sem faixa não há placeholder, só o vazio neutro', () => {
    const { body } = render(FaixaAtual, { props: { trackId: '', foto: null, origem: null } });

    expect(body).not.toContain('data-placeholder');
    expect(body).not.toContain('origem-placeholder');
  });

  it('o placeholder usa token, cor apagada e só pulsa sem preferência por menos movimento', () => {
    const estilo = fonte.slice(fonte.indexOf('<style>'));
    const base = estilo.slice(0, estilo.indexOf('@media (prefers-reduced-motion: no-preference)'));
    const movimento = estilo.slice(estilo.indexOf('@media (prefers-reduced-motion: no-preference)'));

    expect(base).not.toContain('animation');
    expect(base).toContain('.origem-placeholder');
    expect(base).toContain('min-block-size: 1lh');
    expect(movimento).toContain('animation:');
    expect(movimento).toContain('@keyframes');
    expect(estilo).not.toMatch(/#[0-9a-f]{3,8}\b|\d+px/i);
  });

  it('metadado sem título também não mostra o id', () => {
    const { body } = render(FaixaAtual, {
      props: { trackId: '14234195', foto: foto({ titulo: null, capa: null }), origem: null },
    });

    expect(body).toContain('Título indisponível');
    expect(body).not.toContain('14234195');
  });

  it('anuncia a troca de faixa sem mover o foco', () => {
    const { body } = render(FaixaAtual, {
      props: { trackId: '14234195', foto: foto(), origem: null },
    });

    expect(body).toContain('aria-live="polite"');
    expect(body).toContain('aria-atomic="true"');
  });

  it('sem faixa, mostra o vazio neutro e não inventa title', () => {
    const { body } = render(FaixaAtual, { props: { trackId: '', foto: null, origem: null } });

    expect(body).toContain('Nada tocando');
    expect(body).not.toContain('title=""');
    expect(body).not.toContain('class="origem"');
  });

  it('com álbum, o título leva para a faixa dentro do álbum', () => {
    const { body } = render(FaixaAtual, {
      props: { trackId: '14234195', foto: foto({ albumId: 'alb-7' }), origem: null },
    });

    expect(body).toContain('titulo titulo-link');
    expect(body).toContain('href="#/detail/alb-7?tipo=album&amp;faixa=14234195"');
    expect(body).toContain('title="Maré Alta"');
  });

  it('sem álbum, o título segue parágrafo sem link', () => {
    const { body } = render(FaixaAtual, {
      props: { trackId: '14234195', foto: foto({ albumId: null }), origem: null },
    });

    expect(body).toContain('<p');
    expect(body).not.toContain('titulo-link');
    expect(body).not.toContain('tipo=album');
  });

  it('com artistas, cada um vira um link separado por vírgula', () => {
    const { body } = render(FaixaAtual, {
      props: {
        trackId: '14234195',
        foto: foto({
          artista: 'Vidro, Maré',
          artistas: [
            { id: 'art-3', name: 'Vidro' },
            { id: 'art-4', name: 'Maré' },
          ],
        }),
        origem: null,
      },
    });

    expect(body).toContain('href="#/detail/art-3?tipo=artist"');
    expect(body).toContain('href="#/detail/art-4?tipo=artist"');
    expect(body.match(/origem-link/g)).toHaveLength(2);
    expect(body).toContain('title="Vidro, Maré"');
  });

  it('sem lista de artistas usa o artist_id tipado da faixa, e sem ele fica texto', () => {
    const comId = render(FaixaAtual, {
      props: {
        trackId: '14234195',
        foto: foto({ artista: 'Vidro', artistaId: 'art-3', artistas: [] }),
        origem: null,
      },
    }).body;
    const semId = render(FaixaAtual, {
      props: {
        trackId: '14234195',
        foto: foto({ artista: 'Vidro', artistaId: null, artistas: [] }),
        origem: null,
      },
    }).body;

    expect(comId).toContain('href="#/detail/art-3?tipo=artist"');
    expect(semId).not.toContain('origem-link');
    expect(semId).toContain('title="Vidro"');
  });

  it('sem artista, a linha secundária segue texto sem link', () => {
    const { body } = render(FaixaAtual, {
      props: {
        trackId: '14234195',
        foto: foto({ artista: null }),
        origem: { kind: 'section', title: 'Feito para você' },
      },
    });

    expect(body).not.toContain('origem-link');
    expect(body).toContain('title="Feito para você"');
  });

  it('sem source no estado não mostra linha de origem', () => {
    const { body } = render(FaixaAtual, {
      props: { trackId: '14234195', foto: foto(), origem: null },
    });

    expect(body).not.toContain('fila-origem');
    expect(body).not.toContain('Tocando de');
  });

  it('álbum usa o disco e o título, com texto acessível', () => {
    const { body } = render(FaixaAtual, {
      props: {
        trackId: '14234195',
        foto: foto(),
        origem: { kind: 'album', title: 'Maré de Vidro' },
      },
    });

    expect(body).toContain('aria-hidden="true">◉<');
    expect(body).toContain('Tocando de:</span> Maré de Vidro');
    expect(body).not.toContain('href="#/detail');
  });

  it('álbum tipado vira link para a página do item', () => {
    const { body } = render(FaixaAtual, {
      props: {
        trackId: '14234195',
        foto: foto(),
        origem: { kind: 'album', title: 'Maré de Vidro', itemType: 'album', itemId: 'alb-7' },
      },
    });

    expect(body).toContain('href="#/detail/alb-7?tipo=album"');
  });

  it('biblioteca mostra Músicas e leva para a rota da coleção', () => {
    const { body } = render(FaixaAtual, {
      props: {
        trackId: '14234195',
        foto: foto(),
        origem: { kind: 'library', title: 'Qualquer coisa' },
      },
    });

    expect(body).toContain('aria-hidden="true">♪<');
    expect(body).toContain('Tocando de:</span> Músicas');
    expect(body).toContain('href="#/library"');
  });

  it('busca mostra Busca e leva para a rota de busca', () => {
    const { body } = render(FaixaAtual, {
      props: {
        trackId: '14234195',
        foto: foto(),
        origem: { kind: 'search', title: 'Busca' },
      },
    });

    expect(body).toContain('Tocando de:</span> Busca');
    expect(body).toContain('href="#/search"');
  });

  it('no LCD mostra só o artista, sem repetir o álbum da origem', () => {
    const { body } = render(FaixaAtual, {
      props: { trackId: '14234195', foto: foto(), origem: null, lcd: true },
    });

    expect(body).toContain('data-lcd');
    expect(body).toContain('Vidro');
    expect(body).not.toContain('Maré de Vidro');
  });

  it('no LCD mostra a mesma linha de origem da barra, com ícone e texto acessível', () => {
    const { body } = render(FaixaAtual, {
      props: {
        trackId: '14234195',
        foto: foto(),
        origem: { kind: 'library', title: 'Qualquer coisa' },
        lcd: true,
      },
    });

    expect(body).toContain('class="fila-origem ');
    expect(body).toContain('aria-hidden="true">♪<');
    expect(body).toContain('Tocando de:</span> Músicas');
    expect(body).toContain('href="#/library"');
  });

  it('no LCD o álbum tocado vira link com disco, como na barra', () => {
    const { body } = render(FaixaAtual, {
      props: {
        trackId: '14234195',
        foto: foto(),
        origem: { kind: 'album', title: 'Maré de Vidro', itemType: 'album', itemId: 'alb-7' },
        lcd: true,
      },
    });

    expect(body).toContain('aria-hidden="true">◉<');
    expect(body).toContain('href="#/detail/alb-7?tipo=album"');
  });

  it('no LCD, busca mostra Busca e sem source não desenha a linha', () => {
    const busca = render(FaixaAtual, {
      props: { trackId: '14234195', foto: foto(), origem: { kind: 'search', title: 'Busca' }, lcd: true },
    });
    const semOrigem = render(FaixaAtual, {
      props: { trackId: '14234195', foto: foto(), origem: null, lcd: true },
    });

    expect(busca.body).toContain('Tocando de:</span> Busca');
    expect(semOrigem.body).not.toContain('fila-origem');
  });

  it('no LCD sem faixa tocando não desenha a origem', () => {
    const { body } = render(FaixaAtual, {
      props: { trackId: '', foto: null, origem: { kind: 'library', title: 'Músicas' }, lcd: true },
    });

    expect(body).not.toContain('fila-origem');
  });

  it('no LCD esconde o álbum quando o core não entregou', () => {
    const { body } = render(FaixaAtual, {
      props: { trackId: '14234195', foto: foto({ album: null }), origem: null, lcd: true },
    });

    expect(body).not.toContain(' — ');
  });

  it('a capa é botão com nome acessível que abre Tocando agora', () => {
    const { body } = render(FaixaAtual, {
      props: { trackId: '14234195', foto: foto(), origem: null },
    });
    const capa = body.match(/<button[^>]*class="capa[^"]*"[^>]*>/)?.[0] ?? '';

    expect(capa).toContain('type="button"');
    expect(capa).toContain('aria-label="Abrir Tocando agora"');
    expect(capa).not.toContain('disabled');
    expect(body).not.toMatch(/class="capa[^"]*"[^>]*aria-hidden/);
    expect(fonte).toContain("import { tocandoAgora } from '../../lib/tocador/tocandoAgora.svelte'");
    expect(fonte).toContain('tocandoAgora.abrir()');
  });

  it('sem faixa o botão da capa fica desabilitado, com motivo', () => {
    const { body } = render(FaixaAtual, { props: { trackId: '', foto: null, origem: null } });
    const capa = body.match(/<button[^>]*class="capa[^"]*"[^>]*>/)?.[0] ?? '';

    expect(capa).toContain('disabled');
    expect(capa).toContain('title="Nada tocando"');
  });

  it('fora do LCD não repete o álbum na linha do artista', () => {
    const { body } = render(FaixaAtual, {
      props: { trackId: '14234195', foto: foto(), origem: null },
    });

    expect(body).not.toContain('Maré de Vidro');
    expect(body).not.toContain('data-lcd');
  });
});
