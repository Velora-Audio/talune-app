import { describe, expect, it } from 'vitest';
import {
  descreverErroDePreferencia,
  OPCOES_QUALIDADE_CAPA,
  urlDoClipe,
} from './capasAnimadas';

describe('OPCOES_QUALIDADE_CAPA', () => {
  it('lista as quatro qualidades do contrato com rótulo e peso estimado', () => {
    expect(OPCOES_QUALIDADE_CAPA).toEqual([
      { valor: 'economy', rotulo: 'Econômica', peso: '~240 KB' },
      { valor: 'standard', rotulo: 'Padrão', peso: '~540 KB' },
      { valor: 'high', rotulo: 'Alta', peso: '~700 KB' },
      { valor: 'maximum', rotulo: 'Máxima', peso: '~1,9 MB' },
    ]);
  });
});

describe('urlDoClipe', () => {
  const liberado = { videoCoverId: 'aa/bb', animadas: true, movimentoLivre: true };

  it('devolve a URL local só com id, interruptor ligado e movimento livre', () => {
    expect(urlDoClipe(liberado)).toBe('talune-cover://localhost/video%2Faa%2Fbb');
  });

  it('não devolve nada com o interruptor desligado ou ainda desconhecido', () => {
    expect(urlDoClipe({ ...liberado, animadas: false })).toBeNull();
    expect(urlDoClipe({ ...liberado, animadas: null })).toBeNull();
  });

  it('não devolve nada quando o sistema pede movimento reduzido', () => {
    expect(urlDoClipe({ ...liberado, movimentoLivre: false })).toBeNull();
  });

  it('não devolve nada sem id ou com id que carrega URL', () => {
    expect(urlDoClipe({ ...liberado, videoCoverId: null })).toBeNull();
    expect(urlDoClipe({ ...liberado, videoCoverId: undefined })).toBeNull();
    expect(urlDoClipe({ ...liberado, videoCoverId: '' })).toBeNull();
    expect(urlDoClipe({ ...liberado, videoCoverId: 'https://x.example/v.mp4' })).toBeNull();
  });
});

describe('descreverErroDePreferencia', () => {
  it('usa a mensagem do core quando existe', () => {
    expect(descreverErroDePreferencia({ message: 'valor inválido' })).toBe('valor inválido');
  });

  it('cai no texto padrão sem mensagem útil', () => {
    const padrao = 'Não foi possível salvar a preferência de capa.';

    expect(descreverErroDePreferencia(null)).toBe(padrao);
    expect(descreverErroDePreferencia({ message: '   ' })).toBe(padrao);
    expect(descreverErroDePreferencia({ message: 3 })).toBe(padrao);
    expect(descreverErroDePreferencia('falhou')).toBe(padrao);
  });
});
