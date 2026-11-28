import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import SettingsSearch from './SettingsSearch.svelte';

const fonte = readFileSync(new URL('./SettingsSearch.svelte', import.meta.url), 'utf8');

describe('SettingsSearch', () => {
  it('é uma região de busca com input rotulado', () => {
    const { body } = render(SettingsSearch, {
      props: { valor: 'capas', rotulo: 'Buscar nas configurações' },
    });

    expect(body).toContain('role="search"');
    expect(body).toContain('type="search"');
    expect(body).toContain('Buscar nas configurações');
    expect(body).toContain('value="capas"');
  });

  it('com texto oferece o botão de limpar', () => {
    const { body } = render(SettingsSearch, { props: { valor: 'saída' } });

    expect(body).toContain('aria-label="Limpar busca"');
  });

  it('vazio não mostra o botão de limpar', () => {
    const { body } = render(SettingsSearch, { props: { valor: '' } });

    expect(body).not.toContain('aria-label="Limpar busca"');
  });

  it('Escape limpa e a tecla / foca o campo', () => {
    expect(fonte).toContain("evento.key !== 'Escape'");
    expect(fonte).toContain("evento.key !== '/'");
    expect(fonte).toContain('campo?.focus()');
    expect(fonte).toContain('bind:this={campo}');
  });

  it('Escape com o campo vazio tira o foco do campo', () => {
    expect(fonte).toContain('campo?.blur()');
    expect(fonte).toMatch(/valor === ''[\s\S]*?campo\?\.blur\(\)/);
  });

  it('tripwire: sem HTML injetado', () => {
    expect(fonte).not.toContain('{@html');
  });
});
