import { createRawSnippet, type ComponentProps } from 'svelte';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import Botao from './Botao.svelte';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(): string {
  return readFileSync(join(aqui, 'Botao.svelte'), 'utf8');
}

function rotulo(texto: string) {
  return createRawSnippet(() => ({ render: () => `<span>${texto}</span>` }));
}

function corpo(parcial: Partial<ComponentProps<typeof Botao>> = {}): string {
  const props = { children: rotulo('Confirmar'), ...parcial } as ComponentProps<typeof Botao>;
  return render(Botao, { props }).body;
}

describe('Botao', () => {
  it('nasce secundário com data-variante', () => {
    const body = corpo();

    expect(body).toContain('data-variante="secundario"');
    expect(body).toContain('<button');
    expect(body).toContain('type="button"');
  });

  it('troca a variante pelo atributo, sem classe por tom', () => {
    expect(corpo({ variante: 'primario' })).toContain('data-variante="primario"');
    expect(corpo({ variante: 'perigo' })).toContain('data-variante="perigo"');

    const body = corpo({ variante: 'perigo' });
    expect(body).not.toContain('data-variante="secundario"');
    expect(body).not.toContain('botao-perigo');
  });

  it('renderiza o conteúdo projetado', () => {
    const body = corpo({ children: rotulo('Apagar da fila') });

    expect(body).toContain('Apagar da fila');
  });

  it('só declara autofocus quando pedido', () => {
    expect(corpo()).not.toContain('autofocus');
    expect(corpo({ autofocus: true })).toContain('autofocus');
  });

  it('desabilita quando pedido, para ações ocupadas', () => {
    expect(corpo()).not.toContain('disabled');
    expect(corpo({ desabilitado: true })).toContain('disabled');
  });

  it('tripwire: área de toque mobile usa o token mobile sob ponteiro grosso', () => {
    const origem = fonte();
    const css = origem.slice(origem.indexOf('<style>'));

    expect(css).toContain('@media (pointer: coarse)');
    expect(css).toContain('var(--tl-size-control-height-mobile)');
    expect(css).toContain('var(--tl-size-control-height-desktop)');
  });

  it('tripwire: liga o clique recebido e não usa diretiva antiga', () => {
    const origem = fonte();

    expect(origem).toContain('onclick={aoClicar}');
    expect(origem).not.toContain('on:click');
    expect(origem).not.toContain('{@html}');
  });
});
