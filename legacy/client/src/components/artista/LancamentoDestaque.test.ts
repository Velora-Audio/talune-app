import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import LancamentoDestaque from './LancamentoDestaque.svelte';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(): string {
  return readFileSync(join(aqui, 'LancamentoDestaque.svelte'), 'utf8');
}

describe('LancamentoDestaque', () => {
  it('mostra capa, título, artista, data e tipo do lançamento', () => {
    const { body } = render(LancamentoDestaque, {
      props: {
        titulo: 'Maré de Vidro',
        artista: 'Íris Cobalto',
        data: '5 de setembro de 2026',
        tipo: 'Álbum',
        aoAbrir: () => {},
      },
    });

    expect(body).toContain('Lançamento recente');
    expect(body).toContain('Maré de Vidro');
    expect(body).toContain('Íris Cobalto');
    expect(body).toContain('5 de setembro de 2026');
    expect(body).toContain('Álbum');
    expect(body).toContain('aria-label="Abrir Maré de Vidro"');
  });

  it('abre o álbum pelo clique no cartão', () => {
    expect(fonte()).toContain('onclick={aoAbrir}');
    expect(fonte()).toContain('class="lancamento-cartao"');
  });

  it('não cria controle de tocar ou favoritar sem contrato', () => {
    expect(fonte()).not.toContain('favorito');
    expect(fonte()).not.toContain('Icone');
  });
});
