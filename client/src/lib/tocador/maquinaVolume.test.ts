import { describe, expect, it } from 'vitest';
import {
  alternarMudo,
  deveEnviarVolumeAgora,
  dicaVolume,
  motivoVolumeBloqueado,
  nivelPorRoda,
  nivelPorTecla,
  nivelSobTrava,
  tipoIconeVolume,
} from './maquinaVolume';

describe('maquinaVolume', () => {
  it('deveEnviarVolumeAgora: envia fora da janela', () => {
    expect(deveEnviarVolumeAgora(null, 1_000)).toBe(true);
    expect(deveEnviarVolumeAgora(925, 1_000)).toBe(true);
  });

  it('deveEnviarVolumeAgora: adia dentro da janela', () => {
    expect(deveEnviarVolumeAgora(926, 1_000)).toBe(false);
  });

  it('alternarMudo: guarda e restaura nível', () => {
    const ponto = { nivel: 0.6, anteriorMudo: null, travado: false };
    const mudo = alternarMudo(ponto);

    expect(mudo).toEqual({ nivel: 0, anteriorMudo: 0.6, travado: false });
    expect(alternarMudo(mudo)).toEqual({ nivel: 0.6, anteriorMudo: null, travado: false });
  });

  it('alternarMudo: zero sem anterior restaura cheio', () => {
    expect(alternarMudo({ nivel: 0, anteriorMudo: null, travado: false })).toEqual({
      nivel: 1,
      anteriorMudo: null,
      travado: false,
    });
  });

  it('nivelSobTrava e tipoIconeVolume: trava ignora slider e mudo', () => {
    expect(nivelSobTrava(0.3, true)).toBe(1);
    expect(nivelSobTrava(0.3, false)).toBe(0.3);
    expect(tipoIconeVolume(0.3, true)).toBe('travado');
    expect(alternarMudo({ nivel: 0.4, anteriorMudo: null, travado: true })).toEqual({
      nivel: 0.4,
      anteriorMudo: null,
      travado: true,
    });
    expect(nivelPorRoda(0.5, -100, true)).toBe(0.5);
    expect(nivelPorTecla(0.5, 'ArrowUp', true)).toBe(0.5);
    expect(nivelPorRoda(0.5, -100, false)).toBeCloseTo(0.55, 6);
    expect(nivelPorRoda(0.5, -4, false)).toBeCloseTo(0.502, 6);
    expect(nivelPorTecla(0.5, 'ArrowUp', false)).toBeCloseTo(0.55, 6);
  });

  it('dicaVolume: texto honesto por faixa', () => {
    const mudo = dicaVolume(0, false);
    const meio = dicaVolume(0.6, false);
    const trava = dicaVolume(0.6, true);

    expect(new Set([mudo, meio, trava]).size).toBe(3);
  });

  it('motivoVolumeBloqueado explica controle parado e some quando livre', () => {
    expect(motivoVolumeBloqueado(true, false)).toBeNull();
    expect(motivoVolumeBloqueado(false, false)).toBe('Volume ainda não chegou do engine');
    expect(motivoVolumeBloqueado(true, true)).toBe('Volume fixo em 100% pelo engine');
    expect(motivoVolumeBloqueado(true, true, 'exclusive')).toBe('Volume travado pelo modo exclusivo');
    expect(motivoVolumeBloqueado(true, true, 'forced')).toBe('Volume fixo em 100% pelo engine');
    expect(motivoVolumeBloqueado(false, true)).toBe('Volume ainda não chegou do engine');
  });
});
