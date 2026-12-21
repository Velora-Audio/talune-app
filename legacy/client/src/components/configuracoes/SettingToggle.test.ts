import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import SettingToggle from './SettingToggle.svelte';

const fonte = readFileSync(new URL('./SettingToggle.svelte', import.meta.url), 'utf8');

function propriedades(parcial: Record<string, unknown> = {}) {
  return {
    rotulo: 'Capas animadas',
    descricao: 'Toca o clipe no cabeçalho do álbum.',
    marcado: false,
    aoAlternar: () => Promise.resolve(true),
    ...parcial,
  };
}

describe('SettingToggle', () => {
  it('usa role switch com aria-checked vindo do core', () => {
    const { body } = render(SettingToggle, { props: propriedades({ marcado: true }) });

    expect(body).toContain('role="switch"');
    expect(body).toContain('aria-checked="true"');
    expect(body).toContain('Capas animadas');
    expect(body).toContain('Toca o clipe no cabeçalho do álbum.');
  });

  it('sem resposta do core fica desabilitado e desligado', () => {
    const { body } = render(SettingToggle, { props: propriedades({ marcado: null }) });

    expect(body).toContain('aria-checked="false"');
    expect(body).toContain('disabled');
  });

  it('aria-busy aparece enquanto envia a intenção', () => {
    const { body } = render(SettingToggle, { props: propriedades({ enviando: true }) });

    expect(body).toContain('aria-busy="true"');
    expect(body).toContain('disabled');
  });

  it('otimismo visual reverte quando o core recusa', () => {
    expect(fonte).toContain('const desejado = !ligado');
    expect(fonte).toContain('otimista = aceito === false ? null : desejado');
    expect(fonte).toContain('enviandoInterno');
  });

  it('tripwire: botão nativo, sem HTML injetado e só token no CSS', () => {
    const css = fonte.slice(fonte.indexOf('<style>'));

    expect(fonte).toContain('type="button"');
    expect(fonte).not.toContain('{@html');
    expect(css).not.toMatch(/#[0-9a-fA-F]{3,8}\b/);
    expect(css).not.toMatch(/\d(px|rem|em)\b/);
  });
});
