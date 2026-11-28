import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import Esqueleto from './Esqueleto.svelte';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(): string {
  return readFileSync(join(aqui, 'Esqueleto.svelte'), 'utf8');
}

describe('Esqueleto', () => {
  it('anuncia o carregamento em região viva sem expor a caixa', () => {
    const body = render(Esqueleto, { props: { rotulo: 'Carregando a home' } }).body;

    expect(body).toContain('role="status"');
    expect(body).toContain('Carregando a home');
    expect(body).toContain('tl-visualmente-oculto');
  });

  it('desenha blocos decorativos por variante', () => {
    const trilhos = render(Esqueleto, { props: { rotulo: 'Carregando', variante: 'trilhos' } }).body;
    const detalhe = render(Esqueleto, { props: { rotulo: 'Carregando', variante: 'detalhe' } }).body;
    const lista = render(Esqueleto, { props: { rotulo: 'Carregando', variante: 'lista' } }).body;

    expect(trilhos).toContain('data-variante="trilhos"');
    expect(trilhos).toContain('class="bloco-trilho ');
    expect(detalhe).toContain('data-variante="detalhe"');
    expect(detalhe).toContain('class="capa bloco ');
    expect(lista).toContain('data-variante="lista"');
    expect(lista.match(/class="faixa bloco\b/g)).toHaveLength(4);
  });

  it('respeita a quantidade pedida', () => {
    const body = render(Esqueleto, {
      props: { rotulo: 'Carregando', variante: 'grade', quantidade: 6 },
    }).body;

    expect(body.match(/class="cartao bloco\b/g)).toHaveLength(6);
  });

  it('marca os blocos como decorativos', () => {
    const body = render(Esqueleto, { props: { rotulo: 'Carregando', variante: 'grade' } }).body;

    expect(body).toContain('aria-hidden="true"');
  });

  it('anima o shimmer só quando não há preferência por menos movimento', () => {
    const origem = fonte();
    const css = origem.slice(origem.indexOf('<style>'));

    expect(css).toContain('@media (prefers-reduced-motion: no-preference)');
    expect(css).toContain('animation: brilho');
    expect(css.indexOf('animation: brilho')).toBeGreaterThan(
      css.indexOf('@media (prefers-reduced-motion: no-preference)'),
    );
    expect(css).not.toContain('prefers-reduced-motion: reduce');
  });

  it('só usa token no visual', () => {
    const css = fonte().slice(fonte().indexOf('<style>'));

    expect(css).toContain('var(--tl-color-surface-raised)');
    expect(css).toContain('var(--tl-motion-backdrop)');
    expect(css).not.toContain('{@html}');
  });
});
