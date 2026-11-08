import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { afterEach, describe, expect, it } from 'vitest';
import { efeitos } from '../lib/janela/efeitos.svelte';
import { modoTocador } from '../lib/ipc/modoTocador.svelte';
import Settings from './Settings.svelte';

const fonte = readFileSync(new URL('./Settings.svelte', import.meta.url), 'utf8');

afterEach(() => {
  modoTocador.definir('completa');
  efeitos.definir(true);
});

describe('tela de configurações', () => {
  it('mantém o bloco de sessão', () => {
    const { body } = render(Settings);

    expect(body).toContain('Sessão');
  });

  it('oferece as duas variantes do tocador no bloco Exibir', () => {
    const { body } = render(Settings);

    expect(body).toContain('Exibir');
    expect(body).toContain('<select');
    expect((body.match(/<option/g) ?? []).length).toBe(4);
    expect((body.match(/value="(completa|compacta)"/g) ?? []).length).toBe(2);
    expect(body).toContain('Pill flutuante');
    expect(body).toContain('Barra no rodapé');
  });

  it('explica onde cada variante fica', () => {
    const { body } = render(Settings);

    expect(body).toContain('A pill acompanha a rolagem sobre o conteúdo');
    expect(body).toContain('a barra compacta ocupa o rodapé');
  });

  it('oferece ligado e desligado para os efeitos de transparência', () => {
    const { body } = render(Settings);

    expect(body).toContain('Efeitos de transparência');
    expect(body).toMatch(/<option value="ligado"/);
    expect(body).toMatch(/<option value="desligado"/);
  });

  it('explica o material ligado e o fundo sólido desligado', () => {
    const { body } = render(Settings);

    expect(body).toContain('Mica no Windows e LiquidGlass no Apple');
    expect(body).toContain('fundo sólido, como no navegador');
  });

  it('liga o seletor ao estado e publica o material no documento', () => {
    expect(fonte).toContain('bind:value={selecaoEfeitos}');
    expect(fonte).toContain('onchange={persistirEfeitos}');
    expect(fonte).toContain("efeitos.definir(selecaoEfeitos === 'ligado')");
    expect(fonte).toContain('plataforma.aplicarMaterial()');
  });

  it('marca no select a variante que a store já guarda', () => {
    modoTocador.definir('compacta');

    const { body } = render(Settings);

    expect(body).toMatch(/<option value="compacta"[^>]*selected/);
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
