import { createRawSnippet } from 'svelte';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import SettingRow from './SettingRow.svelte';

function controle(texto = '<button type="button">controle</button>') {
  return createRawSnippet(() => ({ render: () => texto }));
}

describe('SettingRow', () => {
  it('agrupa rótulo e descrição para leitor de tela', () => {
    const { body } = render(SettingRow, {
      props: {
        id: 'audio.qualidade',
        titulo: 'Qualidade',
        descricao: 'Formato entregue pelo engine.',
        children: controle(),
      },
    });

    expect(body).toContain('role="group"');
    expect(body).toContain('aria-labelledby="audio.qualidade-titulo"');
    expect(body).toContain('aria-describedby="audio.qualidade-descricao"');
    expect(body).toContain('id="audio.qualidade-titulo"');
    expect(body).toContain('id="audio.qualidade-descricao"');
    expect(body).toContain('<button type="button">controle</button>');
  });

  it('disponivel null vira esqueleto e aria-busy', () => {
    const { body } = render(SettingRow, {
      props: {
        id: 'audio.saida',
        titulo: 'Saída',
        disponivel: null,
        children: controle(),
      },
    });

    expect(body).toContain('aria-busy="true"');
    expect(body).toMatch(/class="esqueleto\b/);
    expect(body).not.toContain('<button type="button">controle</button>');
  });

  it('disponivel false mostra nota e esconde o controle', () => {
    const { body } = render(SettingRow, {
      props: {
        id: 'capas.armazenamento',
        titulo: 'Armazenamento',
        disponivel: false,
        nota: 'Aguardando a wire 1.19.',
        children: controle(),
      },
    });

    expect(body).toContain('Aguardando a wire 1.19.');
    expect(body).toContain('role="group"');
    expect(body).not.toContain('type="button">controle');
  });

  it('erro do core vira alerta associado à linha', () => {
    const { body } = render(SettingRow, {
      props: {
        id: 'audio.qualidade',
        titulo: 'Qualidade',
        erro: 'engine indisponível',
        children: controle(),
      },
    });

    expect(body).toContain('role="alert"');
    expect(body).toContain('engine indisponível');
    expect(body).toContain('aria-describedby="audio.qualidade-erro"');
  });
});
