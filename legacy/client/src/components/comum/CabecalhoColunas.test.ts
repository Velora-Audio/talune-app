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

  it('sem álbum, sem espaço de coração e sem menu por padrão', () => {
    const padrao = render(CabecalhoColunas).body;
    expect(padrao).not.toContain('espaco-acao');

    const semAlbum = render(CabecalhoColunas, { props: { album: false } }).body;
    expect(semAlbum).not.toContain('Álbum');
    expect(semAlbum).toContain('Duração');
  });

  it('reserva uma célula antes e outra depois da duração para coração e reticências', () => {
    const { body } = render(CabecalhoColunas, { props: { favorito: true, menu: true } });

    expect(body.match(/espaco-acao/g)).toHaveLength(2);
    expect(body.indexOf('espaco-acao')).toBeLessThan(body.indexOf('Duração'));
    expect(body.lastIndexOf('espaco-acao')).toBeGreaterThan(body.indexOf('Duração'));
  });
});
