import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const fonte = readFileSync(new URL('./PlayerBar.svelte', import.meta.url), 'utf8');
const css = fonte.slice(fonte.indexOf('<style>'));

function regra(seletor: string): string {
  const inicio = css.indexOf(`${seletor} {`);
  const fim = css.indexOf('}', inicio);
  return inicio === -1 ? '' : css.slice(inicio, fim + 1);
}

const pill = ".tocador:is([data-variante='completa'], [data-variante='sobreposta'])";

describe('PlayerBar', () => {
  it('serve as três variantes por atributo, sem duplicar componente', () => {
    expect(fonte).toContain('data-variante={variante}');
    expect(css).toContain("[data-variante='completa']");
    expect(css).toContain("[data-variante='sobreposta']");
  });

  it('mantém a barra compacta com a faixa de fundo atual', () => {
    const barra = regra('.tocador');

    expect(barra).toContain('background: var(--tl-color-surface)');
    expect(barra).toContain('border-block-start');
    expect(barra).not.toContain('border-radius');
  });

  it('faz da pill uma superfície translúcida, arredondada e elevada', () => {
    const superficie = regra(pill);

    expect(superficie).toContain('color-mix(in oklab, var(--tl-color-surface)');
    expect(superficie).toContain('border-radius: var(--tl-radius-pill)');
    expect(superficie).toContain('box-shadow: var(--tl-elevation-3)');
    expect(superficie).toContain('max-inline-size: var(--tl-size-content-max)');
    expect(superficie).toContain('inline-size: 100%');
  });

  it('encolhe a pill ociosa e só anima com movimento permitido', () => {
    const ociosa = regra(`${pill}[data-estado='idle']`);

    expect(ociosa).toContain('calc(var(--tl-size-content-max)');
    expect(ociosa).toContain('min-block-size: var(--tl-size-mini-player)');
    expect(css).toContain('@media (prefers-reduced-motion: no-preference)');
  });

  it('esconde transporte e laterais ociosos sem esconder o erro', () => {
    expect(css).toContain(`:not(:has(.erro)) .centro`);
    expect(css).toContain(`.lateral`);
  });

  it('não declara tamanho literal no CSS do componente', () => {
    expect(css).not.toMatch(/(?<![\w-])\d+(\.\d+)?px/);
    expect(css).not.toMatch(/(?<![\w-])\d+(\.\d+)?rem/);
    expect(css).not.toContain('oklch(');
  });
});
