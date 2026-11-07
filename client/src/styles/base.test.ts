import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const css = readFileSync(new URL('./base.css', import.meta.url), 'utf8');

describe('base', () => {
  it('desliga o efeito elástico do documento, que arrastava o toggle fixo', () => {
    const html = css.slice(css.indexOf('html {'), css.indexOf('\n}', css.indexOf('html {')));

    expect(html).toContain('overscroll-behavior: none');
  });
});
