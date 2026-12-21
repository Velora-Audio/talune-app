import { describe, expect, it } from 'vitest';
import { PreferenciaVolume } from './preferenciaVolume.svelte';

function armazem(inicial: string | null = null): Storage {
  const mapa = new Map<string, string>();
  if (inicial !== null) mapa.set('talune.volume', inicial);
  return {
    get length() {
      return mapa.size;
    },
    clear: () => mapa.clear(),
    getItem: (chave: string) => mapa.get(chave) ?? null,
    key: (indice: number) => [...mapa.keys()][indice] ?? null,
    removeItem: (chave: string) => mapa.delete(chave),
    setItem: (chave: string, valor: string) => mapa.set(chave, valor),
  };
}

describe('PreferenciaVolume', () => {
  it('sem valor gravado não inventa nível nem mudo', () => {
    const preferencia = new PreferenciaVolume(() => armazem());

    expect(preferencia.nivel).toBeNull();
    expect(preferencia.mudo).toBeNull();
  });

  it('grava nível e mudo juntos na chave local', () => {
    const local = armazem();
    const preferencia = new PreferenciaVolume(() => local);

    preferencia.definir(0.35, true);

    expect(preferencia.nivel).toBe(0.35);
    expect(preferencia.mudo).toBe(true);
    expect(local.getItem('talune.volume')).toBe('{"nivel":0.35,"mudo":true}');
  });

  it('lê o nível e o mudo gravados na sessão anterior', () => {
    const preferencia = new PreferenciaVolume(() =>
      armazem('{"nivel":0.8,"mudo":false}'),
    );

    expect(preferencia.nivel).toBe(0.8);
    expect(preferencia.mudo).toBe(false);
  });

  it('ignora valor corrompido ou fora de faixa', () => {
    for (const bruto of ['talvez', '{"nivel":2,"mudo":false}', '{"nivel":0.5}', '{"nivel":0.5,"mudo":"x"}']) {
      const preferencia = new PreferenciaVolume(() => armazem(bruto));

      expect(preferencia.nivel).toBeNull();
      expect(preferencia.mudo).toBeNull();
    }
  });

  it('limita o nível a 0..1 antes de gravar', () => {
    const local = armazem();
    const preferencia = new PreferenciaVolume(() => local);

    preferencia.definir(2, false);
    expect(preferencia.nivel).toBe(1);
    preferencia.definir(-1, false);
    expect(preferencia.nivel).toBe(0);
  });

  it('sem localStorage disponível não quebra', () => {
    const preferencia = new PreferenciaVolume(() => null);

    preferencia.definir(0.4, false);

    expect(preferencia.nivel).toBe(0.4);
    expect(preferencia.mudo).toBe(false);
  });
});
