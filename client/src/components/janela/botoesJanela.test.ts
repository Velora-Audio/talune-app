import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const fonte = readFileSync(new URL('./BotoesJanela.svelte', import.meta.url), 'utf8');
const css = fonte.slice(fonte.indexOf('<style>') + '<style>'.length, fonte.indexOf('</style>'));

describe('BotoesJanela', () => {
  it('ocupa a terceira coluna da barra de título, para a faixa de arrasto ficar no meio', () => {
    const bloco = css.match(/\.controles \{[\s\S]*?\n  \}/)?.[0] ?? '';

    expect(bloco).toContain('grid-column: 3;');
  });

  it('botão escurece ao segurar o clique', () => {
    const bloco = css.match(/\.botao \{[\s\S]*?\n  \}/)?.[0] ?? '';

    expect(bloco).toContain('&:active');
    expect(bloco).toContain('background-color: var(--tl-color-overlay-pressed);');
  });

  it('fechar escurece ao segurar o clique, sem virar hover vermelho', () => {
    const bloco = css.match(/\.fechar \{[\s\S]*?\n  \}/)?.[0] ?? '';

    expect(bloco).toContain('&:active');
    expect(bloco).toContain(
      'background-color: color-mix(in oklab, var(--tl-color-danger) 80%, var(--tl-color-background));',
    );
    expect(bloco).toContain('color: var(--tl-color-background);');
  });

  it('CSS usa só tokens, sem px, rem nem cor em hexadecimal', () => {
    expect(css).not.toMatch(/\b\d+(?:\.\d+)?px\b/);
    expect(css).not.toMatch(/\brem\b/);
    expect(css).not.toMatch(/#[0-9a-fA-F]{3,8}/);
  });
});
