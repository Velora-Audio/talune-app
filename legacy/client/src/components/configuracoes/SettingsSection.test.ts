import { readFileSync } from 'node:fs';
import { createRawSnippet } from 'svelte';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import SettingsSection from './SettingsSection.svelte';

const fonte = readFileSync(new URL('./SettingsSection.svelte', import.meta.url), 'utf8');

function conteudo(texto: string) {
  return createRawSnippet(() => ({ render: () => `<p>${texto}</p>` }));
}

describe('SettingsSection', () => {
  it('é uma seção com id estável e nomeada pelo próprio título', () => {
    const { body } = render(SettingsSection, {
      props: { id: 'audio.saida', titulo: 'Saída', children: conteudo('controles') },
    });

    expect(body).toContain('<section');
    expect(body).toContain('id="audio.saida"');
    expect(body).toContain('aria-labelledby="audio.saida-titulo"');
    expect(body).toContain('id="audio.saida-titulo"');
    expect(body).toContain('>Saída</h2>');
    expect(body).toContain('tabindex="-1"');
  });

  it('mostra a descrição e o conteúdo projetado', () => {
    const { body } = render(SettingsSection, {
      props: {
        id: 'capas',
        titulo: 'Capas',
        descricao: 'Arte dos álbuns.',
        children: conteudo('controles'),
      },
    });

    expect(body).toContain('Arte dos álbuns.');
    expect(body).toContain('<p>controles</p>');
  });

  it('sem descrição não deixa parágrafo vazio', () => {
    const { body } = render(SettingsSection, {
      props: { id: 'conta', titulo: 'Conta', children: conteudo('controles') },
    });

    expect(body).not.toContain('class="descricao"');
  });

  it('tripwire: sem HTML injetado e só token no CSS', () => {
    const css = fonte.slice(fonte.indexOf('<style>'));

    expect(fonte).not.toContain('{@html');
    expect(css).not.toMatch(/#[0-9a-fA-F]{3,8}\b/);
    expect(css).not.toMatch(/\d(px|rem|em)\b/);
    expect(css).toContain('var(--tl-');
  });
});
