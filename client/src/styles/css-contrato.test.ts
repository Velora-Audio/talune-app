import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { blocosDeEstilo, PADROES, violacoesDeCss } from '../../scripts/css-contrato.mjs';

const RAIZ = fileURLToPath(new URL('../../', import.meta.url));

function caminhar(diretorio: string, coleta: string[] = []): string[] {
  for (const entrada of readdirSync(diretorio)) {
    const caminho = join(diretorio, entrada);
    if (statSync(caminho).isDirectory()) {
      caminhar(caminho, coleta);
    } else if (caminho.endsWith('.svelte')) {
      coleta.push(caminho);
    }
  }
  return coleta;
}

describe('contrato de CSS de componente', () => {
  it('nenhum .svelte viola o contrato hoje (a varredura corre no gate de teste)', () => {
    const achados: string[] = [];
    for (const arquivo of caminhar(join(RAIZ, 'src'))) {
      for (const css of blocosDeEstilo(readFileSync(arquivo, 'utf8'))) {
        const relativo = relative(RAIZ, arquivo).replaceAll('\\', '/');
        achados.push(...violacoesDeCss(css, relativo).map(({ mensagem }) => mensagem));
      }
    }
    expect(achados).toEqual([]);
  });

  it('cada proibição tem casamento próprio', () => {
    const casos: Array<[string, string]> = [
      ['color-mix(in oklab, var(--x) 50%, transparent)', ''],
      ['oklch(40% 0.15 150deg)', 'oklch'],
      ['outline: #33FFEE', 'hex'],
      ['background: rgba(0, 0, 0, .5)', 'rgb'],
      ['shadow: hsl(120deg 60% 40%)', 'hsl'],
      ['transition: color 150ms var(--e)', 'duracao'],
      ['inline-size: 12px', 'px'],
      ['float: 2em', 'em'],
      ['z-index: 1.25rem', 'rem'],
    ];

    for (const [css, esperado] of casos) {
      const nomes = violacoesDeCss(css).map(({ nome }) => nome);
      if (esperado === '') {
        expect(nomes).toEqual([]);
      } else {
        expect(nomes).toContain(esperado);
      }
    }
  });

  it('clamp abriga rem, comentário abriga prosa e marcado escapa', () => {
    expect(violacoesDeCss('max-inline-size: clamp(1rem, 2cqi, 2rem)')).toEqual([]);

    const comMarcado = 'inline-size: 10px /* token-pendente: liberado pelo dono */';
    expect(violacoesDeCss(comMarcado)).toEqual([]);

    const comComment = '/* a referência usa 28px, aqui vai token */\ninline-size: var(--x)';
    expect(violacoesDeCss(comComment)).toEqual([]);

    const comBlocoMultiLinha =
      '/* primeira linha\n segunda linha */\ninline-size: 10px /* token-pendente: liberado pelo dono */';
    expect(violacoesDeCss(comBlocoMultiLinha)).toEqual([]);
  });

  it('o catálogo de regras tem mensagem honesta', () => {
    for (const { nome, mensagem } of PADROES) {
      expect(mensagem, nome).toMatch(/proibid[oah]|use token|use --tl-motion/);
    }
  });
});
