import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import SeloQualidade from './SeloQualidade.svelte';

const fonte = readFileSync(new URL('./SeloQualidade.svelte', import.meta.url), 'utf8');
const css = fonte.slice(fonte.indexOf('<style>'));

describe('SeloQualidade', () => {
  it('sem rótulo, não ocupa espaço na barra', () => {
    const { body } = render(SeloQualidade, { props: { rotulo: null, tier: null } });

    expect(body).not.toContain('selo-qualidade');
    expect(body).not.toContain('<span');
  });

  it('sem rótulo, nem o tier pinta selo', () => {
    const { body } = render(SeloQualidade, { props: { rotulo: null, tier: 'hi_res' } });

    expect(body).not.toContain('selo-qualidade');
    expect(body).not.toContain('data-tier');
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

  it('tier é opcional: sem ele o selo continua neutro', () => {
    const { body } = render(SeloQualidade, { props: { rotulo: 'Lossless' } });

    expect(body).toContain('Lossless');
    expect(body).not.toContain('data-tier');
  });

  it('a pílula carrega o ponto que ancora a cor do tier', () => {
    const { body } = render(SeloQualidade, { props: { rotulo: 'Lossless', tier: 'lossless' } });

    expect(body).toMatch(/class="ponto[^"]*"/);
    expect(css).toContain('.ponto');
  });

  it('a cor nasce do token do tier por color-mix, sem hex autoral', () => {
    expect(css).toContain('color-mix(in oklab');
    expect(css).not.toMatch(/#[0-9a-f]{3,8}\b/i);
    expect(css).toContain('--selo-cor: var(--tl-color-quality-low)');
    expect(css).toContain('--selo-cor: var(--tl-color-quality-lossless)');
    expect(css).toContain('--selo-cor: var(--tl-color-quality-hi-res)');
  });
});
