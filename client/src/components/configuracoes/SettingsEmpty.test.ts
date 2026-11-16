import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import SettingsEmpty from './SettingsEmpty.svelte';

describe('SettingsEmpty', () => {
  it('mostra título, corpo e ação opcional', () => {
    const { body } = render(SettingsEmpty, {
      props: {
        titulo: 'Nada encontrado',
        corpo: 'Nenhuma configuração casa com a busca.',
        acaoRotulo: 'Limpar busca',
        aoAcao: () => undefined,
      },
    });

    expect(body).toContain('Nada encontrado');
    expect(body).toContain('Nenhuma configuração casa com a busca.');
    expect(body).toContain('Limpar busca');
    expect(body).toContain('aria-hidden="true"');
  });

  it('sem ação não cria botão', () => {
    const { body } = render(SettingsEmpty, { props: { titulo: 'Vazio' } });

    expect(body).toContain('Vazio');
    expect(body).not.toContain('<button');
  });

  it('com termo digitado repete o termo na mensagem', () => {
    const { body } = render(SettingsEmpty, {
      props: { titulo: 'Nada encontrado', termo: 'bit-perfect' },
    });

    expect(body).toContain('bit-perfect');
    expect(body).toContain('Nenhum item casa com');
  });

  it('sem termo mantém o corpo padrão', () => {
    const { body } = render(SettingsEmpty, {
      props: { titulo: 'Vazio', corpo: 'Corpo próprio.' },
    });

    expect(body).toContain('Corpo próprio.');
  });
});
