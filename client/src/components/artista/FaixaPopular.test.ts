import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import FaixaPopular from './FaixaPopular.svelte';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(): string {
  return readFileSync(join(aqui, 'FaixaPopular.svelte'), 'utf8');
}

describe('FaixaPopular', () => {
  it('mostra capa, título, álbum · ano e menu de ações', () => {
    const { body } = render(FaixaPopular, {
      props: {
        id: 'faixa-1',
        titulo: 'Fio de Luz',
        meta: 'Maré de Vidro · 2026',
        aoTocar: () => {},
        aoSelecionar: () => {},
        aoAbrirAlbum: () => {},
      },
    });

    expect(body).toContain('Fio de Luz');
    expect(body).toContain('Maré de Vidro · 2026');
    expect(body).toContain('aria-label="Mais ações para Fio de Luz"');
    expect(body).toMatch(/class="faixa-popular[ "]/);
  });

  it('usa o menu de contexto com ações reais de tocar e abrir álbum', () => {
    const origem = fonte();

    expect(origem).toContain('MenuContexto');
    expect(origem).toContain('artista.reproduzir');
    expect(origem).toContain('artista.abrir-album');
    expect(origem).toContain("id: 'tocar'");
    expect(origem).toContain("id: 'abrir-album'");
  });

  it('mostra o selo de explícito e destaca a faixa selecionada', () => {
    const { body } = render(FaixaPopular, {
      props: {
        id: 'faixa-1',
        titulo: 'Fio de Luz',
        explicito: true,
        selecionada: true,
        aoTocar: () => {},
      },
    });

    expect(body).toContain('aria-label="Conteúdo explícito"');
    expect(body).toContain('data-selecionada');
  });

  it('não injeta HTML nem decide regra de negócio', () => {
    expect(fonte()).not.toContain('{@html}');
    expect(fonte()).not.toContain('queuePlay');
    expect(fonte()).not.toContain('catalogAlbum');
  });
});
