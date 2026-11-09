import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import QualidadeReproducao from './QualidadeReproducao.svelte';

function propriedades(parcial: Record<string, unknown> = {}) {
  return {
    rotuloAtual: null,
    erro: null,
    aoEscolher: () => Promise.resolve(true),
    ...parcial,
  };
}

describe('QualidadeReproducao', () => {
  it('agrupa os quatro tiers em fieldset com legenda', () => {
    const { body } = render(QualidadeReproducao, { props: propriedades() });

    expect(body).toContain('<fieldset');
    expect(body).toContain('<legend');
    expect(body).toContain('Qualidade de reprodução');
    expect((body.match(/type="radio"/g) ?? []).length).toBe(4);
    for (const valor of ['LOW', 'HIGH', 'LOSSLESS', 'HI_RES_LOSSLESS']) {
      expect(body).toContain(`value="${valor}"`);
    }
  });

  it('mostra rótulo e descrição de cada tier', () => {
    const { body } = render(QualidadeReproducao, { props: propriedades() });

    expect(body).toContain('Baixa');
    expect(body).toContain('AAC 96 kbps');
    expect(body).toContain('Máxima');
    expect(body).toContain('FLAC até 24-bit 192 kHz');
  });

  it('não marca nenhum tier sem o core informar o pedido', () => {
    const { body } = render(QualidadeReproducao, { props: propriedades() });

    expect(body).not.toContain('checked');
  });

  it('mostra o formato que o core está entregando', () => {
    const { body } = render(QualidadeReproducao, {
      props: propriedades({ rotuloAtual: '24-BIT 96KHZ' }),
    });

    expect(body).toContain('24-BIT 96KHZ');
  });

  it('erro do core vira alerta', () => {
    const { body } = render(QualidadeReproducao, {
      props: propriedades({ erro: 'qualidade recusada' }),
    });

    expect(body).toContain('role="alert"');
    expect(body).toContain('qualidade recusada');
  });
});
