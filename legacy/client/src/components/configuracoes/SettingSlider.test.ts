import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import SettingSlider from './SettingSlider.svelte';

const fonte = readFileSync(new URL('./SettingSlider.svelte', import.meta.url), 'utf8');

describe('SettingSlider', () => {
  it('publica o valor com unidade em aria-valuetext', () => {
    const { body } = render(SettingSlider, {
      props: {
        rotulo: 'Buffer',
        valor: 200,
        minimo: 50,
        maximo: 500,
        passo: 50,
        unidade: 'ms',
        aoConfirmar: () => undefined,
      },
    });

    expect(body).toContain('type="range"');
    expect(body).toContain('aria-valuetext="200 ms"');
    expect(body).toContain('min="50"');
    expect(body).toContain('max="500"');
    expect(body).toContain('step="50"');
  });

  it('input é só visual e change envia a intenção', () => {
    expect(fonte).toContain('oninput={arrastar}');
    expect(fonte).toContain('onchange={(evento) => void confirmar(evento)}');
    expect(fonte).toContain('await aoConfirmar(numero)');
  });

  it('desabilitado bloqueia o controle', () => {
    const { body } = render(SettingSlider, {
      props: {
        rotulo: 'Buffer',
        valor: 100,
        minimo: 50,
        maximo: 500,
        desabilitado: true,
        aoConfirmar: () => undefined,
      },
    });

    expect(body).toMatch(/<input[^>]*disabled/);
  });
});
