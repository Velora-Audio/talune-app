import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import SettingSegmented from './SettingSegmented.svelte';

const fonte = readFileSync(new URL('./SettingSegmented.svelte', import.meta.url), 'utf8');

const opcoes = [
  { valor: 'LOW', rotulo: 'Baixa', descricao: 'AAC 96 kbps' },
  { valor: 'LOSSLESS', rotulo: 'Lossless', descricao: 'FLAC 16-bit' },
];

function propriedades(parcial: Record<string, unknown> = {}) {
  return {
    rotulo: 'Qualidade',
    opcoes,
    valor: 'LOSSLESS',
    aoEscolher: () => undefined,
    ...parcial,
  };
}

describe('SettingSegmented', () => {
  it('expõe um radiogroup nomeado e um radio por opção', () => {
    const { body } = render(SettingSegmented, { props: propriedades() });

    expect(body).toContain('role="radiogroup"');
    expect(body).toContain('>Qualidade</span>');
    expect((body.match(/role="radio"/g) ?? []).length).toBe(2);
    expect(body).toContain('aria-checked="true"');
    expect(body).toContain('FLAC 16-bit');
  });

  it('usa tabindex itinerante com a opção escolhida em zero', () => {
    const { body } = render(SettingSegmented, { props: propriedades() });
    const radios = body.match(/<button[^>]*role="radio"[^>]*>/g) ?? [];

    expect(radios.filter((radio) => radio.includes('tabindex="0"')).length).toBe(1);
    expect(radios.filter((radio) => radio.includes('tabindex="-1"')).length).toBe(1);
  });

  it('setas, Home e End movem a escolha e o foco', () => {
    expect(fonte).toContain("evento.key === 'ArrowRight'");
    expect(fonte).toContain("evento.key === 'ArrowLeft'");
    expect(fonte).toContain("evento.key === 'Home'");
    expect(fonte).toContain("evento.key === 'End'");
    expect(fonte).toContain('focar(alvo)');
  });

  it('desabilitado vale para todas as opções', () => {
    const { body } = render(SettingSegmented, { props: propriedades({ desabilitado: true }) });

    expect((body.match(/<button[^>]*disabled/g) ?? []).length).toBe(2);
  });
});
