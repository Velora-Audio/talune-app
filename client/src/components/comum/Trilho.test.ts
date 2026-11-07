import { describe, expect, it } from 'vitest';
import { render } from 'svelte/server';
import { createRawSnippet, type ComponentProps } from 'svelte';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import Trilho, { type ItemTrilho } from './Trilho.svelte';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(): string {
  return readFileSync(join(aqui, 'Trilho.svelte'), 'utf8');
}

const ITENS: ItemTrilho[] = [
  { id: 'a', titulo: 'Maré de Vidro', subtitulo: 'Íris Cobalto · 2026', tipo: 'album' },
  { id: 'b', titulo: 'Cidade Submersa', imagemId: 'capa-b', tipo: 'artist' },
];

function corpo(parcial: Partial<ComponentProps<typeof Trilho>> = {}): string {
  const props = {
    titulo: 'Feito para você',
    itens: ITENS,
    aoAbrirItem: () => {},
    ...parcial,
  } as ComponentProps<typeof Trilho>;

  return render(Trilho, { props }).body;
}

describe('Trilho', () => {
  it('renderiza o cabeçalho e um cartão por item', () => {
    const body = corpo();

    expect(body).toContain('Feito para você');
    expect(body).toContain('Maré de Vidro');
    expect(body).toContain('Cidade Submersa');
    expect(body.match(/aria-label="Abrir /g)).toHaveLength(2);
  });

  it('omite o subtítulo do cabeçalho quando ausente', () => {
    const cabecalho = corpo().split('<ul')[0];

    expect(cabecalho).not.toMatch(/class="subtitulo/);
    expect(corpo({ subtitulo: 'Selecionado para esta noite' }).split('<ul')[0]).toContain(
      'Selecionado para esta noite',
    );
  });

  it('só mostra ver tudo quando existe callback', () => {
    expect(corpo()).not.toContain('Ver tudo');
    expect(corpo({ verTudo: () => {} })).toContain('Ver tudo');
  });

  it('liga o play de cada item quando existe callback de tocar', () => {
    expect(corpo()).not.toContain('Reproduzir');
    expect(corpo({ aoTocarItem: () => {} }).match(/Reproduzir /g)).toHaveLength(2);
  });

  it('rola na horizontal sem forkar a barra global', () => {
    const css = fonte().slice(fonte().indexOf('<style>'));

    expect(css).toContain('overflow-inline: auto');
    expect(css).not.toContain('scrollbar-width: none');
    expect(css).not.toMatch(/scrollbar-color:\s*(?:#|oklch\(|rgba?\()/);
  });

  it('não desenha nada quando a lista está vazia', () => {
    const body = corpo({ itens: [] });

    expect(body).not.toContain('<section');
    expect(body).not.toContain('Feito para você');
    expect(body).not.toContain('Ver tudo');
  });

  it('projeta o cartão do pai no lugar do cartão padrão', () => {
    const projetado = createRawSnippet<[ItemTrilho]>((item) => ({
      render: () => `<span class="projetado">${item().id}</span>`,
    }));

    const body = corpo({ cartao: projetado });

    expect(body).toContain('<span class="projetado">a</span>');
    expect(body).not.toContain('aria-label="Abrir');
  });

  it('tripwire: leva o id do item para abrir e tocar', () => {
    const origem = fonte();

    expect(origem).toContain('aoAbrirItem(item.id)');
    expect(origem).toContain('aoTocarItem');
    expect(origem).toContain('{@render cartao(item)}');
    expect(origem).not.toContain('{@html}');
  });
});
