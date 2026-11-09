import { describe, expect, it } from 'vitest';
import { render } from 'svelte/server';
import type { ComponentProps } from 'svelte';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import HeroContinuar from './HeroContinuar.svelte';
import type { CatalogImageTemplate } from '../../lib/ipc/types';

const aqui = dirname(fileURLToPath(import.meta.url));

const TEMPLATE: CatalogImageTemplate = {
  url: 'https://images.example/{id}/{size}x{size}.jpg',
  sizes: [80, 160, 320, 640],
};

function fonte(): string {
  return readFileSync(join(aqui, 'HeroContinuar.svelte'), 'utf8');
}

function corpo(parcial: Partial<ComponentProps<typeof HeroContinuar>> = {}): string {
  const props = {
    titulo: 'Maré de Vidro',
    subtitulo: 'Íris Cobalto · Maré de Vidro',
    meta: 'faixa 1 de 10',
    posicaoMs: 42_000,
    duracaoMs: 252_000,
    aoContinuar: () => {},
    ...parcial,
  } as ComponentProps<typeof HeroContinuar>;

  return render(HeroContinuar, { props }).body;
}

describe('HeroContinuar', () => {
  it('renderiza chamada, título, meta, progresso e ações', () => {
    const body = corpo();

    expect(body).toContain('Continuar ouvindo');
    expect(body).toContain('Maré de Vidro');
    expect(body).toContain('Íris Cobalto · Maré de Vidro');
    expect(body).toContain('faixa 1 de 10');
    expect(body).toContain('role="progressbar"');
    expect(body).toContain('datetime="PT42S">0:42</time>');
    expect(body).toContain('datetime="PT4M12S">4:12</time>');
    expect(body).toContain('Continuar');
  });

  it('omite subtítulo e meta quando ausentes', () => {
    const body = corpo({ subtitulo: null, meta: null });

    expect(body).not.toMatch(/class="subtitulo/);
    expect(body).not.toMatch(/class="meta/);
  });

  it('não desenha barra sem os dois tempos', () => {
    expect(corpo({ posicaoMs: null, duracaoMs: null })).not.toContain('progressbar');
    expect(corpo({ posicaoMs: null })).not.toContain('progressbar');
    expect(corpo({ duracaoMs: null })).not.toContain('progressbar');
  });

  it('não desenha barra com duração zerada, que não forma fração', () => {
    expect(corpo({ posicaoMs: 0, duracaoMs: 0 })).not.toContain('progressbar');
  });

  it('não desenha barra com tempo inválido', () => {
    expect(corpo({ posicaoMs: -1 })).not.toContain('progressbar');
    expect(corpo({ duracaoMs: Number.NaN })).not.toContain('progressbar');
  });

  it('descreve o progresso por texto para leitor de tela', () => {
    expect(corpo()).toContain('aria-valuetext="0:42 de 4:12"');
  });

  it('mostra a posição zero como início legítimo', () => {
    const body = corpo({ posicaoMs: 0 });

    expect(body).toContain('role="progressbar"');
    expect(body).toContain('aria-valuenow="0"');
  });

  it('limita o preenchimento a 100% quando a posição passa da duração', () => {
    const body = corpo({ posicaoMs: 300_000, duracaoMs: 252_000 });

    expect(body).toContain('aria-valuenow="300000"');
    expect(body).toContain('inline-size: 100%');
  });

  it('mostra a capa decorativa quando o template resolve a URL', () => {
    const body = corpo({ imagemId: 'alb/1', images: TEMPLATE });

    expect(body).toContain('src="talune-cover://localhost/image%2F640%2Falb%2F1"');
    expect(body).not.toContain('images.example');
    expect(body).toContain('aria-hidden="true"');
    expect(body).toContain('alt=""');
    expect(body).not.toContain('loading="lazy"');
  });

  it('não desenha capa sem template, sem id ou com template inválido', () => {
    expect(corpo({ imagemId: 'alb/1' })).not.toContain('<img');
    expect(corpo({ images: TEMPLATE })).not.toContain('<img');
    expect(
      corpo({ imagemId: 'alb/1', images: { url: 'https://images.example/{size}.jpg', sizes: [] } }),
    ).not.toContain('<img');
    expect(corpo({ imagemId: 'https://atacante.example/x.jpg', images: TEMPLATE })).not.toContain(
      '<img',
    );
  });

  it('só oferece a ação secundária quando existe callback', () => {
    expect(corpo()).not.toContain('Ver detalhe');
    expect(corpo({ aoVerDetalhe: () => {} })).toContain('Ver detalhe');
  });

  it('escapa o texto do título em vez de interpretar markup', () => {
    const body = corpo({ titulo: '<b>Não é negrito</b>' });

    expect(body).not.toContain('<b>Não');
    expect(body).toContain('&lt;b>Não é negrito&lt;/b>');
  });

  it('tripwire: usa o Botao comum e não duplica o CSS dele', () => {
    const origem = fonte();
    const css = origem.slice(origem.indexOf('<style>'));

    expect(origem).toContain("from './Botao.svelte'");
    expect(css).not.toContain('.botao');
    expect(origem).not.toContain('{@html}');
  });
});
