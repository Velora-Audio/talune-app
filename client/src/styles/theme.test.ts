import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

function ler(caminho: string): string {
  return readFileSync(new URL(caminho, import.meta.url), 'utf8');
}

describe('accent do sistema no tema derivado', () => {
  const tema = ler('./theme.css');

  it('publica o accent efetivo com o accent do design como fallback', () => {
    expect(tema).toContain('--tl-accent-efetivo: var(--tl-accent-sistema, var(--tl-color-accent));');
  });

  it('deriva o tint do accent efetivo para os estados selecionados', () => {
    expect(tema).toContain('--tl-accent-efetivo-tint: color-mix(in oklab, var(--tl-accent-efetivo) 10%, transparent);');
  });

  it('não reescreve o token do design', () => {
    expect(ler('./tokens.css')).toContain('--tl-color-accent: #33FFEE;');
  });

  it('o accent do sistema não tem literal no CSS de componente', () => {
    expect(tema).not.toMatch(/#[0-9a-f]{3,8}\b/i);
  });
});

describe('controles que aceitam o accent do sistema', () => {
  const casos: Array<[string, string]> = [
    ['trilho de navegação', '../components/Sidebar.svelte'],
    ['abas segmentadas', '../components/comum/BotaoSegmentado.svelte'],
    ['filtros', '../components/comum/Filtros.svelte'],
  ];

  for (const [nome, caminho] of casos) {
    it(`${nome} usa o accent efetivo`, () => {
      const fonte = ler(caminho);

      expect(fonte).toContain('var(--tl-accent-efetivo');
      expect(fonte).not.toContain('var(--tl-color-accent)');
    });
  }

  it('ícones herdam a cor do controle por currentColor', () => {
    const icone = ler('../components/Icone.svelte');

    expect(icone).not.toContain('color:');
    expect(icone).toContain('fill="currentColor"');
  });
});
