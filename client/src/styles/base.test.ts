import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const css = readFileSync(new URL('./base.css', import.meta.url), 'utf8');

function bloco(seletor: string): string {
  const inicio = css.indexOf(seletor);

  return css.slice(inicio, css.indexOf('\n}', inicio));
}

describe('base', () => {
  it('desliga o efeito elástico do documento, que arrastava o toggle fixo', () => {
    expect(bloco('html {')).toContain('overscroll-behavior: none');
  });
});

describe('material nativo', () => {
  it('base nasce sólida e só abre com material confirmado pelo shell', () => {
    expect(bloco('body {')).toContain('background: var(--tl-color-background)');
    expect(css).toContain('html[data-material] body');
    expect(bloco("html[data-material] body {")).toContain('background: transparent');
  });

  it('o documento e a barra de título abzem para o material; o player fica sólido', () => {
    expect(css).not.toContain('html[data-material] .reprodutor');
    expect(css).toContain('html[data-material] .barra');
    expect(bloco('html[data-material] body {')).toContain('background: transparent');
    expect(bloco('html[data-material] .barra {')).toContain('background-color: transparent');
    expect(bloco(".reprodutor[data-variante='compacta'] {")).toContain(
      'background-color: var(--tl-color-surface)',
    );
  });
});

describe('barra de rolagem', () => {
  const legado = css.slice(css.indexOf('@supports not (scrollbar-color: auto)'));

  it('declara barra fina sobre token no documento inteiro', () => {
    const html = bloco('html {');

    expect(html).toContain('scrollbar-width: thin');
    expect(html).toContain('scrollbar-color: var(--tl-color-surface-overlay) transparent');
  });

  it('cobre o WebKit antigo só quando falta scrollbar-color', () => {
    expect(css).toContain('@supports not (scrollbar-color: auto)');
    expect(legado).toContain('::-webkit-scrollbar-thumb');
    expect(legado).toContain('border-radius: var(--tl-radius-pill)');
    expect(legado).toContain('background: var(--tl-color-surface-overlay)');
  });

  it('não deixa literal autoral no fallback', () => {
    expect(legado).not.toMatch(/#[0-9a-f]{3,8}\b/i);
    expect(legado).not.toMatch(/\b(?:oklch|rgba?|hsla?)\(/);
    expect(legado).not.toMatch(/(?<![\w-])\d+(?:\.\d+)?(?:px|rem|em)\b/);
  });

  it('mantém o thumb sempre visível e ganha hover com color-mix sobre token', () => {
    expect(css).not.toContain('scrollbar-width: none');
    expect(css).not.toMatch(/scrollbar[^{]*\{[^}]*opacity:\s*0\b/);
    expect(legado).toContain('::-webkit-scrollbar-thumb:hover');
    expect(legado).toContain('color-mix(in oklab, var(--tl-color-surface-overlay)');
  });
});
