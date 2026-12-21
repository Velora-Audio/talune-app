import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import SetaNavegacao from './SetaNavegacao.svelte';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(caminho: string): string {
  return readFileSync(join(aqui, caminho), 'utf8');
}

function corpo(propriedades: Record<string, unknown> = {}): string {
  return render(SetaNavegacao, {
    props: { sentido: 'voltar', rotulo: 'Voltar', aoClicar: () => {}, ...propriedades },
  }).body;
}

describe('SetaNavegacao', () => {
  it('desenha o chevron do sentido pedido, sem texto visível', () => {
    expect(corpo()).toContain('bx-chevron-left');
    expect(corpo({ sentido: 'avancar', rotulo: 'Avançar' })).toContain('bx-chevron-right');
    expect(corpo()).toContain('aria-label="Voltar"');
  });

  it('desabilita e liga o controle só quando pedido', () => {
    expect(corpo()).not.toContain('disabled');
    expect(corpo({ desabilitado: true })).toMatch(/aria-label="Voltar"[^>]*disabled/);
    expect(corpo()).not.toContain('aria-controls');
    expect(corpo({ controle: 'lista-1' })).toContain('aria-controls="lista-1"');
  });

  it('guarda o estilo de pílula, o foco visível e o movimento opcional', () => {
    const origem = fonte('SetaNavegacao.svelte');
    const css = origem.slice(origem.indexOf('<style>'));

    expect(css).toContain('border-radius: var(--tl-radius-pill)');
    expect(css).toContain('&:focus-visible');
    expect(css).toContain('&:hover:not(:disabled)');
    expect(css).toContain('prefers-reduced-motion: no-preference');
    expect(origem).toContain('<Icone nome={sentido} />');
  });

  it('a barra de navegação e os trilhos usam o mesmo componente', () => {
    expect(fonte('../nav/BotaoHistorico.svelte')).toContain(
      "from '../comum/SetaNavegacao.svelte'",
    );
    expect(fonte('Trilho.svelte')).toContain("from './SetaNavegacao.svelte'");
    expect(fonte('Trilho.svelte')).not.toContain('icone="voltar"');
    expect(fonte('Trilho.svelte')).not.toContain('icone="avancar"');
    expect(fonte('../nav/BotaoHistorico.svelte')).not.toContain('.controle');
  });
});
