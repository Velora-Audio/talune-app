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

  it('omite o subtítulo quando ausente ou em branco', () => {
    expect(corpo({ subtitulo: null })).not.toContain('Íris Cobalto');
    expect(corpo({ subtitulo: '   ' })).not.toMatch(/class="subtitulo/);
  });

  it('omite o selo de qualidade quando ausente', () => {
    expect(corpo()).not.toMatch(/class="selo/);
    expect(corpo({ qualidade: '24/96 FLAC' })).toContain('24/96 FLAC');
  });

  it('só oferece play quando existe callback de tocar', () => {
    expect(corpo()).not.toContain('Reproduzir Maré de Vidro');
    expect(corpo({ aoTocar: () => {} })).toContain('Reproduzir Maré de Vidro');
  });

  it('trata a capa ausente como moldura neutra, sem inventar id de imagem', () => {
    const body = corpo();

    expect(body).not.toContain('data-imagem-id');
    expect(corpo({ imagemId: 'capa-42' })).toContain('data-imagem-id="capa-42"');
  });

  it('desenha a capa com imagem quando o template resolve a URL', () => {
    const body = corpo({ imagemId: 'alb/1', images: TEMPLATE });

    expect(body).toContain('<img');
    expect(body).toContain('src="https://images.example/alb/1/320x320.jpg"');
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

  it('mantém o ícone quando o template não tem o marcador de id', () => {
    const body = corpo({
      imagemId: 'alb/1',
      images: { url: 'https://images.example/{size}.jpg', sizes: [320] },
    });

    expect(body).not.toContain('<img');
    expect(body).toContain('class="icone');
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
    expect(css).toMatch(/\.cartao:(hover|focus-within) \.tocar \{[^}]*pointer-events: auto;/);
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
