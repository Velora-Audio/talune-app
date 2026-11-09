import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import CabecalhoColunas from './CabecalhoColunas.svelte';

describe('CabecalhoColunas', () => {
  it('traz Música, Artista, Álbum e Duração, sem coluna de número', () => {
    const { body } = render(CabecalhoColunas);

    for (const rotulo of ['Música', 'Artista', 'Álbum', 'Duração']) {
      expect(body).toContain(rotulo);
    }
    expect(body).not.toContain('>#<');
  });
});
