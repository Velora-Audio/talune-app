import { describe, expect, it } from 'vitest';
import { render } from 'svelte/server';
import type { ComponentProps } from 'svelte';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import Cartao from './Cartao.svelte';
import type { CatalogImageTemplate } from '../../lib/ipc/types';

const aqui = dirname(fileURLToPath(import.meta.url));

const TEMPLATE: CatalogImageTemplate = {
  url: 'https://images.example/{id}/{size}x{size}.jpg',
  sizes: [80, 160, 320, 640],
};

function fonte(): string {
  return readFileSync(join(aqui, 'Cartao.svelte'), 'utf8');
}

function corpo(parcial: Partial<ComponentProps<typeof Cartao>> = {}): string {
  const props = {
    titulo: 'Maré de Vidro',
    subtitulo: 'Íris Cobalto · 2026',
    tipo: 'album',
    aoAbrir: () => {},
    ...parcial,
  } as ComponentProps<typeof Cartao>;

  return render(Cartao, { props }).body;
}

describe('Cartao', () => {
  it('renderiza título, subtítulo e o alvo de abrir', () => {
    const body = corpo();

    expect(body).toContain('Maré de Vidro');
    expect(body).toContain('Íris Cobalto · 2026');
    expect(body).toContain('aria-label="Abrir Maré de Vidro"');
    expect(body).toContain('data-tipo="album"');
  });

  it('artista sem imagem mostra as iniciais e não o glifo de música', () => {
    const semFoto = corpo({ tipo: 'artist', titulo: 'Íris Cobalto', imagemId: null });

    expect(semFoto).toMatch(/class="iniciais[ "]/);
    expect(semFoto).toContain('>ÍC<');
    expect(semFoto).not.toContain('bx-music');
  });

  it('artista com imagem resolvida usa a imagem, sem iniciais', () => {
    const comFoto = corpo({
      tipo: 'artist',
      titulo: 'Íris Cobalto',
      imagemId: 'art/1',
      images: { url: '', sizes: [80, 160, 320] },
    });

    expect(comFoto).toContain('capa-imagem');
    expect(comFoto).not.toMatch(/class="iniciais[ "]/);
  });

  it('álbum sem imagem segue com o glifo, nunca com iniciais', () => {
    expect(corpo({ tipo: 'album', imagemId: null })).not.toMatch(/class="iniciais[ "]/);
  });

  it('omite o subtítulo quando ausente ou em branco', () => {
    expect(corpo({ subtitulo: null })).not.toContain('Íris Cobalto');
    expect(corpo({ subtitulo: '   ' })).not.toMatch(/class="subtitulo/);
  });

  it('oferece botão de artista quando há artistaId ou callback de artista', () => {
    const comArtista = corpo({ artistaId: 'art-1' });
    expect(comArtista).toContain('subtitulo-link');
    expect(comArtista).toContain('Íris Cobalto · 2026');
  });

  it('mostra o selo de explícito quando o item é explícito', () => {
    const comExplicito = corpo({ explicito: true });
    expect(comExplicito).toContain('selo-explicito');
    expect(comExplicito).toContain('aria-label="Conteúdo explícito"');
  });

  it('selo no extremo só no cartão do feed: linha única com reticências', () => {
    const padrao = corpo({ explicito: true });
    expect(padrao).not.toContain('data-selo-fixo');

    const feed = corpo({ explicito: true, seloExtremo: true });
    expect(feed).toContain('data-selo-fixo');

    const css = fonte().slice(fonte().indexOf('<style>'));
    expect(css).toMatch(/\.cartao\[data-selo-fixo\] \.titulo \{[^}]*white-space: nowrap;/);
    expect(css).toMatch(/\.cartao\[data-selo-fixo\] \.titulo \{[^}]*flex: 0 1 auto;/);
  });

  it('não exibe ícone Master no cartão', () => {
    expect(corpo()).not.toContain('Master');
    expect(fonte()).not.toContain('tier');
  });

  it('só oferece play quando existe callback de tocar', () => {
    expect(corpo()).not.toContain('Reproduzir Maré de Vidro');
    expect(corpo({ aoTocar: () => {} })).toContain('Reproduzir Maré de Vidro');
  });

  it('ocupado desabilita o play e anuncia espera', () => {
    expect(corpo({ aoTocar: () => {}, ocupado: true })).toContain('disabled');
    expect(corpo({ aoTocar: () => {}, ocupado: true })).toContain('aria-busy="true"');
    expect(corpo({ aoTocar: () => {} })).not.toContain('aria-busy="true"');
  });

  it('trata a capa ausente como moldura neutra, sem inventar id de imagem', () => {
    const body = corpo();

    expect(body).not.toContain('data-imagem-id');
    expect(corpo({ imagemId: 'capa-42' })).toContain('data-imagem-id="capa-42"');
  });

  it('desenha a capa com imagem quando o template resolve a URL', () => {
    const body = corpo({ imagemId: 'alb/1', images: TEMPLATE });

    expect(body).toContain('<img');
    expect(body).toContain('src="talune-cover://localhost/image%2F320%2Falb%2F1"');
    expect(body).not.toContain('images.example');
    expect(body).toContain('loading="lazy"');
    expect(body).not.toContain('class="icone');
  });

  it('mantém a capa decorativa, com texto alternativo vazio', () => {
    const body = corpo({ imagemId: 'alb/1', images: TEMPLATE });

    expect(body).toMatch(/class="capa[^"]*" aria-hidden="true"/);
    expect(body).toContain('alt=""');
  });

  it('mantém o ícone quando falta o template', () => {
    const body = corpo({ imagemId: 'alb/1' });

    expect(body).not.toContain('<img');
    expect(body).toContain('class="icone');
  });

  it('mantém o ícone quando falta o id de imagem', () => {
    const body = corpo({ images: TEMPLATE });

    expect(body).not.toContain('<img');
    expect(body).toContain('class="icone');
  });

  it('mantém o ícone quando o template não tem tamanho nenhum', () => {
    const body = corpo({
      imagemId: 'alb/1',
      images: { url: 'https://images.example/{size}.jpg', sizes: [] },
    });

    expect(body).not.toContain('<img');
    expect(body).toContain('class="icone');
  });

  it('tripwire: a capa que falha esconde a imagem e pede a recarga uma vez', () => {
    const origem = fonte();

    expect(origem).toContain("from '../../lib/ipc/capaFalha'");
    expect(origem).toContain('{@attach falhaDeCapa(capaUrl)}');
  });

  it('ajusta a imagem à moldura quadrada', () => {
    const css = fonte().slice(fonte().indexOf('<style>'));

    expect(css).toMatch(/\.capa-imagem \{[^}]*object-fit: cover;/);
  });

  it('arredonda a capa apenas no tipo artist', () => {
    const css = fonte().slice(fonte().indexOf('<style>'));

    expect(css).toContain("[data-tipo='artist']");
    expect(css).toContain('var(--tl-radius-pill)');
    expect(css).not.toMatch(/data-tipo='(album|playlist|track)'/);
  });

  it('cobre a capa com proporção quadrada', () => {
    const css = fonte().slice(fonte().indexOf('<style>'));

    expect(css).toMatch(/\.capa \{[^}]*aspect-ratio: 1;/);
  });

  it('limita o título a duas linhas de texto', () => {
    const css = fonte().slice(fonte().indexOf('<style>'));

    expect(css).toMatch(/\.titulo \{[^}]*max-block-size: 2lh;/);
  });

  it('não intercepta o clique do cartão enquanto o play está oculto', () => {
    const css = fonte().slice(fonte().indexOf('<style>'));

    expect(css).toMatch(/\.tocar \{[^}]*pointer-events: none;/);
    expect(css).toMatch(/\.arte:(hover|focus-within) \.tocar \{[^}]*pointer-events: auto;/);
    expect(fonte()).not.toContain('.cartao:hover .tocar');
  });

  it('título é botão próprio: só ele sublinha no próprio hover', () => {
    const body = corpo();
    const css = fonte().slice(fonte().indexOf('<style>'));
    const botao = css.slice(css.indexOf('.titulo-botao {'));

    expect(body).toContain('titulo-botao');
    expect(botao).toContain('&:hover .titulo');
    expect(botao).toContain('text-decoration: underline');
    expect(fonte()).not.toContain('.cartao:hover .titulo');
    expect(fonte()).not.toContain('.cartao:focus-within .titulo');
  });

  it('escapa o texto do título em vez de interpretar markup', () => {
    const body = corpo({ titulo: '<img src=x onerror=alert(1)>' });

    expect(body).not.toContain('<img src=x');
    expect(body).toContain('&lt;img src=x onerror=alert(1)>');
  });

  it('tripwire: liga abrir e tocar por atributo, sem diretiva antiga nem html cru', () => {
    const origem = fonte();

    expect(origem).toContain('onclick={aoAbrir}');
    expect(origem).toContain('aoTocar?.()');
    expect(origem).not.toContain('on:click');
    expect(origem).not.toContain('{@html}');
  });
});
