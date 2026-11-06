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
  modoTocador.definir('completa');
});

describe('app', () => {
  it('abre com a pill flutuante completa', () => {
    const { body } = render(App);

    expect(body).toContain('data-variante="completa"');
    expect(body).toContain('flutuante');
  });

  it('mostra a barra compacta, sem pill, quando o modo pede', () => {
    modoTocador.definir('compacta');

    const { body } = render(App);

    expect(body).toContain('data-variante="compacta"');
    expect(body).not.toContain('flutuante');
  });

  it('mostra a pill sobreposta quando o modo pede', () => {
    modoTocador.definir('sobreposta');

    const { body } = render(App);

    expect(body).toContain('data-variante="sobreposta"');
    expect(body).toContain('flutuante');
  });

  it('escolhe a variante a partir do modo do tocador', () => {
    expect(fonte).toContain('data-variante={variante}');
    expect(fonte).toContain('modoTocador.variante');
    expect(fonte).not.toContain('style:');
  });

  it('mantém o rodapé sticky nas três variantes', () => {
    expect(regra('.rodape')).toContain('position: sticky');
    expect(regra('.rodape')).toContain('inset-block-end: 0');
  });

  it('nomeia o rodapé como reprodutor, como o mock', () => {
    const { body } = render(App);

    expect(body).toMatch(/<footer[^>]*aria-label="Reprodutor"/);
  });

  it('só pinta o fundo do rodapé na barra compacta', () => {
    expect(regra(".rodape[data-variante='compacta']")).toContain(
      'background-color: var(--tl-color-surface)',
    );
    expect(regra('.rodape')).not.toContain('background');
    expect((css.match(/var\(--tl-color-surface\)/g) ?? []).length).toBe(1);
  });
});
