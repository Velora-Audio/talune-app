import { describe, expect, it } from 'vitest';
import {
  OPCOES_QUALIDADE,
  tierConhecido,
} from './qualidades';

describe('opções de qualidade', () => {
  it('seguem os tiers do wire em ordem crescente', () => {
    expect(OPCOES_QUALIDADE.map((opcao) => opcao.valor)).toEqual([
      'LOW',
      'HIGH',
      'LOSSLESS',
      'HI_RES_LOSSLESS',
    ]);
  });

  it('toda opção tem rótulo e descrição', () => {
    for (const opcao of OPCOES_QUALIDADE) {
      expect(opcao.rotulo.length).toBeGreaterThan(0);
      expect(opcao.descricao.length).toBeGreaterThan(0);
    }
  });
});

describe('tier de qualidade', () => {
  it('aceita só os tiers do wire e devolve null para o resto', () => {
    expect(tierConhecido('lossy')).toBe('lossy');
    expect(tierConhecido('lossless')).toBe('lossless');
    expect(tierConhecido('hi_res')).toBe('hi_res');
    expect(tierConhecido('HI_RES')).toBeNull();
    expect(tierConhecido(null)).toBeNull();
    expect(tierConhecido(undefined)).toBeNull();
  });
});

describe('selo das opções', () => {
  it('cada opção traz o selo textual e o tier da cor', () => {
    expect(OPCOES_QUALIDADE.map((opcao) => [opcao.selo, opcao.tier])).toEqual([
      ['AAC 96 kbps', 'lossy'],
      ['AAC 320 kbps', 'lossy'],
      ['16-bit 44.1 kHz', 'lossless'],
      ['24-bit 192 kHz', 'hi_res_192'],
    ]);
  });
});

describe('tier 24/192', () => {
  it('tierConhecido aceita hi_res_192', () => {
    expect(tierConhecido('hi_res_192')).toBe('hi_res_192');
  });
});
