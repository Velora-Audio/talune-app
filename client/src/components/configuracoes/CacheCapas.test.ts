import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import CacheCapas from './CacheCapas.svelte';

describe('CacheCapas', () => {
  it('renderiza os 4 presets de cache', () => {
    const { body } = render(CacheCapas);

    expect(body).toContain('Armazenamento em disco das capas');
    expect(body).toContain('Otimizado (1 GB)');
    expect(body).toContain('Compromisso (10 GB)');
    expect(body).toContain('Conforto (30 GB)');
    expect(body).toContain('Personalizado');
    expect(body).toContain('Limpar cache de capas');
  });

  it('o preset compromisso vem marcado por padrão', () => {
    const { body } = render(CacheCapas);

    expect(body).toMatch(/value="compromisso"[^>]*checked|checked[^>]*value="compromisso"/);
  });
});
