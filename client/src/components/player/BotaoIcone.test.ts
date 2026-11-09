import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import BotaoIcone from './BotaoIcone.svelte';

const fonte = readFileSync(new URL('./BotaoIcone.svelte', import.meta.url), 'utf8');
const css = fonte.slice(fonte.indexOf('<style>'));

function bloco(seletor: string): string {
  const inicio = css.indexOf(`${seletor} {`);
  if (inicio === -1) return '';
  let profundidade = 0;
  for (let i = css.indexOf('{', inicio); i < css.length; i += 1) {
    if (css[i] === '{') profundidade += 1;
    if (css[i] === '}') {
      profundidade -= 1;
      if (profundidade === 0) return css.slice(inicio, i + 1);
    }
  }
  return '';
}

const base = { rotulo: 'Embaralhar', nome: 'embaralhar' as const, foco: 'tocador-embaralhar' };

describe('BotaoIcone', () => {
  it('expõe o estado de alternância no aria-pressed', () => {
    const ligado = render(BotaoIcone, { props: { ...base, pressionado: true, aoAcionar: () => {} } });
    const desligado = render(BotaoIcone, {
      props: { ...base, pressionado: false, aoAcionar: () => {} },
    });

    expect(ligado.body).toContain('aria-pressed="true"');
    expect(desligado.body).toContain('aria-pressed="false"');
  });

  it('expõe painel associado por aria-expanded quando o controle o abre', () => {
    const aberto = render(BotaoIcone, {
      props: { ...base, expandido: true, aoAcionar: () => {} },
    });
    const fechado = render(BotaoIcone, {
      props: { ...base, expandido: false, aoAcionar: () => {} },
    });

    expect(aberto.body).toContain('aria-expanded="true"');
    expect(fechado.body).toContain('aria-expanded="false"');
  });

  it('mostra o motivo só quando o controle está desabilitado', () => {
    const bloqueado = render(BotaoIcone, {
      props: {
        ...base,
        desabilitado: true,
        motivo: 'Painel fora desta entrega',
        aoAcionar: () => {},
      },
    });
    const ativo = render(BotaoIcone, { props: { ...base, aoAcionar: () => {} } });

    expect(bloqueado.body).toContain('disabled');
    expect(bloqueado.body).toContain('title="Painel fora desta entrega"');
    expect(ativo.body).not.toContain('title="');
  });

  it('mantém a cor de hover no controle com ação sem herdar o accent de qualidade', () => {
    const pressionado = bloco("&[aria-pressed='true']");

    expect(pressionado).toContain('color: var(--tl-color-text-primary)');
    expect(pressionado).toContain('background: var(--tl-color-overlay-hover)');
  });

  it('usa o tamanho de ação do tocador', () => {
    const acao = bloco('.botao-icone');

    expect(acao).toContain('inline-size: var(--tl-size-player-action)');
    expect(acao).toContain('block-size: var(--tl-size-player-action)');
  });

  it('dá retorno tátil no clique com token de overlay', () => {
    const ativo = bloco('&:active:not(:disabled)');

    expect(ativo).toContain('background: var(--tl-color-overlay-pressed)');
    expect(css).toContain('prefers-reduced-motion: no-preference');
  });

  it('não declara tamanho literal no CSS do componente', () => {
    expect(css).not.toMatch(/(?<![\w-])\d+(\.\d+)?px/);
    expect(css).not.toMatch(/(?<![\w-])\d+(\.\d+)?rem/);
    expect(css).not.toContain('oklch(');
  });
});
