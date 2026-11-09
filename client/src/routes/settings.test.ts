import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('../lib/tocador/Tocador.svelte', () => ({
  getTocador: () => ({
    qualidadeRotulo: '16-BIT 44.1KHZ',
    erroQualidade: null,
    definirQualidade: () => Promise.resolve(true),
  }),
  setTocador: () => {},
}));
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

  it('oferece a qualidade de reprodução com os tiers do wire', () => {
    const { body } = render(Settings);

    expect(body).toContain('Qualidade de reprodução');
    expect((body.match(/name="qualidade-reproducao"/g) ?? []).length).toBe(4);
    expect(body).toContain('16-BIT 44.1KHZ');
  });

  it('oferece a seção de capas animadas com o interruptor e gerenciamento de cache', () => {
    const { body } = render(Settings);

    expect(body).toContain('>Capas</h2>');
    expect(body).toContain('Capas animadas');
    expect(body).toContain('role="switch"');
    expect(body).toContain('Armazenamento em disco das capas');
    for (const rotulo of ['Otimizado (1 GB)', 'Compromisso (10 GB)', 'Conforto (30 GB)', 'Personalizado']) {
      expect(body).toContain(rotulo);
    }
  });

  it('sem resposta do core as preferências de capa ficam desabilitadas', () => {
    const { body } = render(Settings);

    expect(body).toMatch(/<input class="interruptor[^"]*"[^>]*disabled/);
    expect(body).toContain('não estão disponíveis agora');
  });

  it('lê e grava as preferências de capa pelo store, nunca por URL', () => {
    expect(fonte).toContain('preferenciasDeCapa.carregar()');
    expect(fonte).toContain('preferenciasDeCapa.definirQualidade(qualidade)');
    expect(fonte).toContain('preferenciasDeCapa.definirAnimadas(ligada)');
    expect(fonte).not.toContain('fetch(');
  });

  it('a escolha de qualidade passa pelo tocador', () => {
    expect(fonte).toContain('tocador.definirQualidade');
  });
});
