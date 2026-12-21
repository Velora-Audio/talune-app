import { describe, expect, it } from 'vitest';
import { descreverErroDeSaida, rotuloModoSaida, textoFallbackSaida } from './saida';

describe('texto da saída de áudio', () => {
  it('rotula os modos do contrato', () => {
    expect(rotuloModoSaida('exclusive')).toBe('exclusivo');
    expect(rotuloModoSaida('shared')).toBe('compartilhado');
    expect(rotuloModoSaida('outro')).toBe('desconhecido');
    expect(rotuloModoSaida(null)).toBe('desconhecido');
  });

  it('explica o fallback pelo código do core', () => {
    expect(
      textoFallbackSaida({ requestedMode: 'exclusive', mode: 'shared', code: 'device_busy' }),
    ).toBe('A saída exclusiva está em uso por outro processo. Reproduzindo em modo compartilhado.');
    expect(
      textoFallbackSaida({
        requestedMode: 'exclusive',
        mode: 'shared',
        code: 'format_unsupported',
      }),
    ).toContain('não aceitou o formato');
    expect(
      textoFallbackSaida({ requestedMode: 'exclusive', mode: 'shared', code: 'device_not_found' }),
    ).toContain('não foi encontrado');
    expect(
      textoFallbackSaida({ requestedMode: 'exclusive', mode: 'shared', code: 'novo' }),
    ).toContain('não aceitou o modo pedido');
    expect(textoFallbackSaida(null)).toBeNull();
  });

  it('usa a mensagem do core ou o texto padrão', () => {
    expect(descreverErroDeSaida({ message: 'device_busy' })).toBe('device_busy');
    expect(descreverErroDeSaida({ message: '  ' })).toBe('Não foi possível falar com a saída de áudio.');
    expect(descreverErroDeSaida(null)).toBe('Não foi possível falar com a saída de áudio.');
  });
});
