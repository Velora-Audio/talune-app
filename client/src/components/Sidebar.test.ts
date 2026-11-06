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
});
