import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import Controles from './Controles.svelte';

const fonte = readFileSync(new URL('./Controles.svelte', import.meta.url), 'utf8');
const css = fonte.slice(fonte.indexOf('<style>'));

function propriedades(parcial: Record<string, unknown> = {}) {
  return {
    tocando: false,
    podeTransportar: true,
    embaralhado: false,
    repeticao: 'Off',
    aoAlternar: () => {},
    aoAnterior: () => {},
    aoProxima: () => {},
    aoEmbaralhar: () => {},
    aoRepetir: () => {},
    ...parcial,
  };
}

describe('Controles', () => {
  it('mantém a ordem embaralhar, anterior, tocar, próxima e repetir', () => {
    const { body } = render(Controles, { props: propriedades() });
    const ordem = [
      'aria-label="Embaralhar"',
      'aria-label="Anterior"',
      'aria-label="Tocar"',
      'aria-label="Próxima"',
      'aria-label="Repetir: desligado"',
    ];
    const posicoes = ordem.map((trecho) => body.indexOf(trecho));

    expect(posicoes.every((posicao) => posicao !== -1)).toBe(true);
    expect([...posicoes].sort((a, b) => a - b)).toEqual(posicoes);
  });

  it('sem faixa, desabilita todo o transporte com motivo', () => {
    const { body } = render(Controles, { props: propriedades({ podeTransportar: false }) });

    expect(body.match(/aria-disabled="true"/g) ?? []).toHaveLength(5);
    expect(body).toContain('title="Nada tocando"');
  });

  it('expõe o play como único destaque do transporte', () => {
    const { body } = render(Controles, { props: propriedades({ tocando: true }) });

    expect(body).toContain('aria-label="Pausar"');
    expect((fonte.match(/destaque/g) ?? []).length).toBe(1);
  });

  it('no estreito guarda só tocar/pausar e próxima', () => {
    expect(css).toMatch(/@container tocador-pill \(inline-size < 45rem\) \{ \/\* token-pendente:/);
    expect(css).toContain('.controle-opcional');
    expect(css).toContain('display: none');
  });
});
