import { describe, expect, it } from 'vitest';
import { formatarSeguidores } from './CabecalhoArtista.svelte';

describe('CabecalhoArtista helpers', () => {
  it('formata contagem de seguidores de forma legível', () => {
    expect(formatarSeguidores(1950000)).toBe('1.9 mi de ouvintes');
    expect(formatarSeguidores(2500000)).toBe('2.5 mi de ouvintes');
    expect(formatarSeguidores(45000)).toBe('45 mil ouvintes');
    expect(formatarSeguidores(850)).toBe('850 ouvintes');
    expect(formatarSeguidores(0)).toBeNull();
    expect(formatarSeguidores(null)).toBeNull();
  });
});
