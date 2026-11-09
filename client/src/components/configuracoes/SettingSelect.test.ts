import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import SettingSelect from './SettingSelect.svelte';

const fonte = readFileSync(new URL('./SettingSelect.svelte', import.meta.url), 'utf8');

const opcoes = [
  { valor: 'economy', rotulo: 'Econômica' },
  { valor: 'maximum', rotulo: 'Máxima' },
];

describe('SettingSelect', () => {
  it('usa select nativo com label associada', () => {
    const { body } = render(SettingSelect, {
      props: {
        rotulo: 'Qualidade das capas',
        descricao: 'Vale para os próximos álbuns.',
        opcoes,
        valor: 'maximum',
        aoEscolher: () => undefined,
      },
    });

    expect(body).toContain('<select');
    expect(body).toMatch(/<label[^>]*for="[^"]+"/);
    expect(body).toContain('Qualidade das capas');
    expect(body).toContain('Vale para os próximos álbuns.');
    expect(body).toContain('<option value="economy">Econômica</option>');
    expect(body).toMatch(/<option value="maximum"[^>]*>Máxima<\/option>/);
  });

  it('valor ausente oferece placeholder desabilitado', () => {
    const { body } = render(SettingSelect, {
      props: { rotulo: 'Qualidade', opcoes, valor: null, aoEscolher: () => undefined },
    });

    expect(body).toMatch(/<option value="" disabled[^>]*>Escolha uma opção<\/option>/);
  });

  it('desabilitado bloqueia o select', () => {
    const { body } = render(SettingSelect, {
      props: {
        rotulo: 'Qualidade',
        opcoes,
        valor: 'economy',
        desabilitado: true,
        aoEscolher: () => undefined,
      },
    });

    expect(body).toMatch(/<select[^>]*disabled/);
  });

  it('a troca envia a intenção no change', () => {
    expect(fonte).toContain('onchange={trocar}');
    expect(fonte).toContain('aoEscolher(alvo.value)');
  });
});
