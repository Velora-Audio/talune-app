import { describe, expect, it } from 'vitest';
import {
  CODIGO_ENGINE_INDISPONIVEL,
  codigoDoErro,
  engineIndisponivel,
  mensagemDoErro,
} from './falha';

describe('falha do contrato', () => {
  it('usa a mensagem real do erro do shell', () => {
    expect(mensagemDoErro({ message: 'engine fora do ar' }, 'padrão')).toBe('engine fora do ar');
  });

  it('cai no texto padrão quando o erro não traz mensagem', () => {
    expect(mensagemDoErro(null, 'padrão')).toBe('padrão');
    expect(mensagemDoErro({ message: '   ' }, 'padrão')).toBe('padrão');
    expect(mensagemDoErro('texto solto', 'padrão')).toBe('padrão');
  });

  it('lê o código que o shell devolve no erro', () => {
    expect(codigoDoErro({ code: 'engine_unavailable', message: 'sem pipe' })).toBe(
      'engine_unavailable',
    );
    expect(codigoDoErro({ code: 'engine_timeout' })).toBe('engine_timeout');
    expect(codigoDoErro({ message: 'engine_unavailable: sem pipe' })).toBe(
      'engine_unavailable',
    );
    expect(codigoDoErro({ message: 'falha qualquer' })).toBeNull();
    expect(codigoDoErro(null)).toBeNull();
  });

  it('reconhece engine indisponível pelo código do contrato', () => {
    expect(engineIndisponivel({ code: CODIGO_ENGINE_INDISPONIVEL, message: 'sem pipe' })).toBe(
      true,
    );
    expect(engineIndisponivel({ code: 'engine_timeout', message: 'lento' })).toBe(false);
  });

  it('troca método sem suporte no engine por orientação honesta', () => {
    expect(
      mensagemDoErro({ code: 'unsupported_method', message: 'unknown method' }, 'padrão'),
    ).toBe('Este recurso precisa de um engine mais novo. Atualize o app e tente de novo.');
    expect(mensagemDoErro({ code: 'internal', message: 'rede caiu' }, 'padrão')).toBe(
      'rede caiu',
    );
  });

  it('reconhece engine indisponível pelo texto que o shell já exibiu', () => {
    expect(engineIndisponivel(null, 'engine_unavailable: taluned-win não está rodando')).toBe(
      true,
    );
    expect(engineIndisponivel(null, 'engine indisponível')).toBe(false);
    expect(engineIndisponivel(null, null)).toBe(false);
  });
});
