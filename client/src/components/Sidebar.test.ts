import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const fonte = readFileSync(new URL('./Sidebar.svelte', import.meta.url), 'utf8');
const css = fonte.slice(fonte.indexOf('<style>'));

function regra(seletor: string): string {
  const inicio = css.indexOf(`\n  ${seletor} {`);
  const fim = css.indexOf('\n  }', inicio);
  return inicio === -1 || fim === -1 ? '' : css.slice(inicio, fim + 3);
}

describe('Sidebar', () => {
  it('ocupa só a célula do trilho, sem altura própria de viewport', () => {
    const trilho = regra('.trilho');

    expect(trilho).toContain('block-size: 100%');
    expect(trilho).not.toContain('100dvb');
    expect(trilho).not.toContain('position: sticky');
    expect(trilho).not.toContain('overflow');
  });

  it('só a navegação do meio rola; cabeçalho e ajustes ficam fixos', () => {
    const navegacao = regra('.navegacao');

    expect(navegacao).toContain('flex: 1 1 auto');
    expect(navegacao).toContain('min-block-size: 0');
    expect(navegacao).toContain('overflow-block: auto');
  });

  it('prende os ajustes no fim sem depender de rolagem', () => {
    expect(regra('.rodape')).toContain('margin-block-start: auto');
  });

  it('lista a coleção direto, sem accordion', () => {
    expect(fonte).not.toContain('<details');
    expect(fonte).not.toContain('<summary');
    expect(fonte).toContain('class="titulo-grupo"');
  });

  it('o título do grupo some na rail recolhida', () => {
    const recolhida = fonte.slice(fonte.indexOf("[data-recolhida='true']"));

    expect(recolhida).toContain('.titulo-grupo');
  });

  it('título do grupo em 10px fixos, uppercase, tracking', () => {
    const titulo = regra('.titulo-grupo');

    expect(titulo).toContain('font-size: var(--tl-type-size-micro)');
    expect(titulo).toContain('letter-spacing: var(--tl-type-label-tracking)');
    expect(titulo).toContain('text-transform: var(--tl-type-label-transform)');
    expect(titulo).toContain('color: var(--tl-color-text-muted)');
  });
});
