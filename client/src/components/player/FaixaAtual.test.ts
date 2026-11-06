import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import FaixaAtual from './FaixaAtual.svelte';

describe('FaixaAtual', () => {
  it('mostra a faixa e a origem que o core entregou', () => {
    const { body } = render(FaixaAtual, {
      props: { trackId: '14234195', origem: 'Maré de Vidro' },
    });

    expect(body).toContain('14234195');
    expect(body).toContain('Maré de Vidro');
  });

  it('revela o texto truncado no title', () => {
    const { body } = render(FaixaAtual, {
      props: { trackId: '14234195', origem: 'Maré de Vidro' },
    });

    expect(body).toContain('title="14234195"');
    expect(body).toContain('title="Maré de Vidro"');
  });

  it('anuncia a troca de faixa sem mover o foco', () => {
    const { body } = render(FaixaAtual, {
      props: { trackId: '14234195', origem: 'Maré de Vidro' },
    });

    expect(body).toContain('aria-live="polite"');
    expect(body).toContain('aria-atomic="true"');
  });

  it('sem faixa, mostra o vazio neutro e não inventa title', () => {
    const { body } = render(FaixaAtual, { props: { trackId: '', origem: null } });

    expect(body).toContain('Nada tocando');
    expect(body).not.toContain('title="');
    expect(body).not.toContain('class="origem"');
  });
});
