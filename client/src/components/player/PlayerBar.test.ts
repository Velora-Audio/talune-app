import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const fonte = readFileSync(new URL('./PlayerBar.svelte', import.meta.url), 'utf8');
const css = fonte.slice(fonte.indexOf('<style>'));

function regra(seletor: string): string {
  const inicio = css.indexOf(`\n  ${seletor} {`);
  if (inicio === -1) return '';
  const fim = css.indexOf('\n  }', inicio);
  return fim === -1 ? '' : css.slice(inicio, fim + 4);
}

const pill = ".tocador[data-variante='completa']";

describe('PlayerBar', () => {
  it('serve as duas variantes por atributo, sem duplicar componente', () => {
    expect(fonte).toContain('data-variante={variante}');
    expect(css).toContain("[data-variante='completa']");
    expect(css).not.toContain('sobreposta');
  });

  it('mantém a barra compacta com o fundo e o fio do mock dockado', () => {
    const barra = regra('.tocador');

    expect(barra).toContain('background: color-mix(in oklab, var(--tl-color-surface) 76%');
    expect(barra).toContain('border-block-start');
    expect(barra).toContain('box-shadow: var(--tl-elevation-1)');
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

  it('encolhe só sem faixa, nunca com a faixa pausada', () => {
    expect(fonte).toContain('estadoCaixa(tocador.faixaId)');
    expect(fonte).not.toContain('estadoCaixa(tocador.tocando');
  });

  it('esconde transporte e laterais ociosos sem esconder o erro', () => {
    expect(css).toContain(`:not(:has(.erro)) .centro`);
    expect(css).toContain(`.lateral`);
  });

  it('alinha a zona da faixa em duas colunas, com o play da biblioteca à direita', () => {
    const zona = regra('.zona');

    expect(zona).toContain('display: block grid');
    expect(zona).toContain('grid-template-columns: minmax(0, 1fr) auto');
  });

  it('aperta as ações laterais como no mock', () => {
    expect(regra('.lateral')).toContain('gap: var(--tl-space-xs)');
  });

  it('não declara tamanho literal no CSS do componente', () => {
    expect(css).not.toMatch(/(?<![\w-])\d+(\.\d+)?px/);
    expect(css).not.toMatch(/(?<![\w-])\d+(\.\d+)?rem/);
    expect(css).not.toContain('oklch(');
  });
});
