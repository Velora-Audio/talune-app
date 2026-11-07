import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { afterEach, describe, expect, it } from 'vitest';
import App from './App.svelte';
import { modoTocador } from './lib/ipc/modoTocador.svelte';

const fonte = readFileSync(new URL('./App.svelte', import.meta.url), 'utf8');
const css = fonte.slice(fonte.indexOf('<style>'));

function regra(seletor: string): string {
  const inicio = css.indexOf(`${seletor} {`);
  const fim = css.indexOf('}', inicio);
  return css.slice(inicio, fim + 1);
}

afterEach(() => {
  modoTocador.definir('compacta');
});

describe('app', () => {
  it('abre com a barra compacta, sem pill', () => {
    const { body } = render(App);

    expect(body).toContain('data-variante="compacta"');
    expect(body).not.toContain('flutuante');
  });

  it('mostra a pill flutuante quando o modo gravado pede', () => {
    modoTocador.definir('completa');

    const { body } = render(App);

    expect(body).toContain('data-variante="completa"');
    expect(body).toContain('flutuante');
  });

  it('escolhe a variante a partir do modo do tocador', () => {
    expect(fonte).toContain('data-variante={variante}');
    expect(fonte).toContain('modoTocador.variante');
    expect(fonte).not.toContain('style:');
  });

  it('mantém o reprodutor sticky nas duas variantes', () => {
    expect(regra('.reprodutor')).toContain('position: sticky');
    expect(regra('.reprodutor')).toContain('inset-block-end: 0');
  });

  it('reprodutor ocupa a largura inteira abaixo do trilho, como o mock', () => {
    expect(regra('.reprodutor')).toContain('grid-column: 1 / -1');
    expect(regra('.reprodutor')).toContain('grid-row: 2');
    expect(regra('.coluna-trilho')).toContain('grid-row: 1');
    expect(regra('.conteudo')).toContain('grid-row: 1');
  });

  it('cada região rola por conta própria, sem rolagem de página', () => {
    expect(regra('.casca')).toContain('block-size: 100dvb');
    expect(regra('.casca')).toContain('overflow: hidden');
    expect(regra('.coluna-trilho')).toContain('overflow: hidden');
    expect(regra('main')).toContain('overflow-block: auto');
  });

  it('expõe o reprodutor como região com nome, não como rodapé', () => {
    const { body } = render(App);

    expect(body).toMatch(/<section[^>]*aria-label="Reprodutor"/);
    expect(body).not.toContain('<footer');
  });

  it('só pinta o fundo do reprodutor na barra compacta', () => {
    expect(regra(".reprodutor[data-variante='compacta']")).toContain(
      'background-color: var(--tl-color-surface)',
    );
    expect(regra('.reprodutor')).not.toContain('background');
    expect((css.match(/var\(--tl-color-surface\)/g) ?? []).length).toBe(1);
  });

  it('deixa o main em largura total, com a barra de rolagem na borda', () => {
    const principal = regra('main');

    expect(principal).toContain('max-inline-size: none');
    expect(principal).not.toContain('margin-inline: auto');
    expect(principal).not.toContain('var(--tl-size-content-max)');
  });

  it('preserva o respiro da página e a calha da barra', () => {
    const principal = regra('main');

    expect(principal).toContain('padding-block: var(--tl-space-xl)');
    expect(principal).toContain('padding-inline: var(--tl-size-page-padding)');
    expect(principal).toContain('scrollbar-gutter: stable');
  });
});
