import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const fonte = readFileSync(new URL('./BarraTitulo.svelte', import.meta.url), 'utf8');

describe('BarraTitulo', () => {
  it('mostra o nome escrito como link para o início, sem a marca desenhada', () => {
    expect(fonte).toContain('class="nome"');
    expect(fonte).toContain('Talune');
    expect(fonte).not.toContain('Simbolo');
  });

  it('hambúrguer de 28px como no TidalFast, na barra de 32px', () => {
    expect(fonte).toContain('inline-size: calc(var(--tl-space-xl) + var(--tl-space-xs))');
    expect(fonte).toContain('block-size: calc(var(--tl-space-xl) + var(--tl-space-xs))');
    expect(fonte).toContain('tamanho="medio"');
    expect(fonte).toContain('block-size: var(--tl-size-player-action)');
  });

  it('usa a fonte do sistema do Windows, com fallback', () => {
    expect(fonte).toContain("font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif");
    expect(fonte).toContain('font-size: var(--tl-type-size-caption)');
  });

  it('deixa hamburger e nome antes da região de arrasto', () => {
    const hamburger = fonte.indexOf('class="menu-botao"');
    const marca = fonte.indexOf('class="nome"');
    const arrasto = fonte.indexOf('class="arrasto"');

    expect(hamburger).toBeGreaterThan(-1);
    expect(marca).toBeGreaterThan(hamburger);
    expect(arrasto).toBeGreaterThan(marca);
  });

  it('arrasta pela faixa vazia, sem mexer nos botões de janela', () => {
    const arrasto = fonte.slice(fonte.indexOf('class="arrasto"'));

    expect(arrasto).toContain('data-tauri-drag-region');
    expect(fonte).not.toMatch(/<(button)[^>]*data-tauri-drag-region/);
  });

  it('a faixa de arrasto fica na coluna do meio, mesmo sem a marca desenhada', () => {
    const estilo = fonte.slice(fonte.indexOf('<style>'));

    expect(estilo).toContain('  .marca {\n    grid-column: 1;');
    expect(estilo).toContain('  .arrasto {\n    grid-column: 2;');
  });
  it('acompanha o mica no Windows e volta ao sólido sem material', () => {
    const base = readFileSync(new URL('../../styles/base.css', import.meta.url), 'utf8');

    expect(base).toContain('html:not([data-material]) .barra');
    expect(base).toContain('background-color: var(--tl-color-background)');
  });

});
