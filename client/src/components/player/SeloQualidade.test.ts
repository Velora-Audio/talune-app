import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import SeloQualidade from './SeloQualidade.svelte';

describe('SeloQualidade', () => {
  it('sem rótulo, não ocupa espaço na barra', () => {
    const { body } = render(SeloQualidade, { props: { rotulo: null, tier: null } });

    expect(body).not.toContain('selo-qualidade');
    expect(body).not.toContain('<span');
  });

  it('escreve o rótulo cru do core, sem reescrever a formatação', () => {
    const { body } = render(SeloQualidade, {
      props: { rotulo: '24-BIT 96KHZ', tier: 'hi_res' },
    });

    expect(body).toContain('24-BIT 96KHZ');
  });

  it('pinta a camada pelo tier que o core manda', () => {
    for (const tier of ['lossy', 'lossless', 'hi_res']) {
      const { body } = render(SeloQualidade, { props: { rotulo: 'Selo', tier } });

      expect(body).toContain(`data-tier="${tier}"`);
    }
  });

  it('tier desconhecido cai na camada neutra, sem atributo', () => {
    const { body } = render(SeloQualidade, { props: { rotulo: 'Selo', tier: 'master' } });

    expect(body).not.toContain('data-tier');
  });
});
