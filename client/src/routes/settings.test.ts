import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { afterEach, describe, expect, it } from 'vitest';
import { modoTocador } from '../lib/ipc/modoTocador.svelte';
import Settings from './Settings.svelte';

const fonte = readFileSync(new URL('./Settings.svelte', import.meta.url), 'utf8');

afterEach(() => {
  modoTocador.definir('completa');
});

describe('tela de configurações', () => {
  it('mantém o bloco de sessão', () => {
    const { body } = render(Settings);

    expect(body).toContain('Sessão');
  });

  it('oferece as três variantes do tocador no bloco Exibir', () => {
    const { body } = render(Settings);

    expect(body).toContain('Exibir');
    expect(body).toContain('<select');
    expect((body.match(/<option/g) ?? []).length).toBe(3);
    expect(body).toContain('Pill flutuante');
    expect(body).toContain('Barra no rodapé');
    expect(body).toContain('Pill sobreposta');
  });

  it('explica onde cada variante fica', () => {
    const { body } = render(Settings);

    expect(body).toContain('A pill acompanha a rolagem sobre o conteúdo');
    expect(body).toContain('A barra compacta ocupa o rodapé');
  });

  it('marca no select a variante que a store já guarda', () => {
    modoTocador.definir('sobreposta');

    const { body } = render(Settings);

    expect(body).toMatch(/<option value="sobreposta"[^>]*selected/);
  });

  it('liga o select à store e persiste na troca', () => {
    expect(fonte).toContain('bind:value={modoTocador.variante}');
    expect(fonte).toContain('onchange={persistirModo}');
    expect(fonte).toContain('modoTocador.definir(modoTocador.variante)');
  });

  it('usa select nativo: sem radio, sem input e sem HTML injetado', () => {
    expect(fonte).not.toContain('type="radio"');
    expect(fonte).not.toContain('<input');
    expect(fonte).not.toContain('{@html}');
  });

  it('rotula o campo com label associada ao select', () => {
    const { body } = render(Settings);

    expect(body).toMatch(/<label[^>]*for="modo-tocador"/);
    expect(body).toContain('id="modo-tocador"');
    expect(body).toContain('Modo do tocador');
  });
});
