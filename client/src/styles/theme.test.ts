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

describe('player e selo de qualidade seguem o accent do sistema', () => {
  function regraDoTier(fonte: string, tier: string): string {
    const achado = fonte.match(new RegExp(`\\[data-tier='${tier}'\\]\\s*\\{[^}]*\\}`));
    return achado ? achado[0] : '';
  }

  const superficies: Array<[string, string, string]> = [
    ['barra do player', '../components/player/PlayerBar.svelte', '--trilho-cor'],
    ['pill do player', '../components/player/PlayerPill.svelte', '--trilho-cor'],
    ['selo de qualidade', '../components/player/SeloQualidade.svelte', '--selo-cor'],
  ];

  for (const [nome, caminho, variavel] of superficies) {
    it(`${nome}: o tier lossless usa o accent efetivo`, () => {
      const regra = regraDoTier(ler(caminho), 'lossless');

      expect(regra).toContain(`${variavel}: var(--tl-accent-efetivo)`);
      expect(regra).not.toContain('--tl-color-quality-lossless');
    });

    it(`${nome}: lossy, hi-res e 24/192 mantêm a identidade do tier`, () => {
      const fonte = ler(caminho);

      expect(regraDoTier(fonte, 'lossy')).toContain('var(--tl-color-quality-low)');
      expect(regraDoTier(fonte, 'hi_res')).toContain('var(--tl-color-quality-hi-res)');
      expect(regraDoTier(fonte, 'hi_res_192')).toContain('var(--tl-color-quality-hi-res) 58%');
    });
  }

  it('trilho sem tier preenche com o accent efetivo e desliga junto com o toggle', () => {
    const trilho = ler('../components/player/Trilho.svelte');

    expect(trilho).toContain('var(--trilho-cor, var(--tl-accent-efetivo))');
    expect(trilho).not.toContain('var(--tl-color-accent)');
  });

  it('folha de qualidade pinta a opção marcada com o accent efetivo', () => {
    const folha = ler('../components/player/FolhaQualidade.svelte');

    expect(folha).toContain('var(--tl-accent-efetivo-tint)');
    expect(folha).toContain('color-mix(in oklab, var(--tl-accent-efetivo) 50%, transparent)');
    expect(folha).toContain('color: var(--tl-accent-efetivo)');
    expect(folha).not.toContain('var(--tl-color-accent)');
    expect(folha).not.toContain('--tl-color-quality-lossless-stroke');
  });

  it('controles do player não pintam com o teal fixo', () => {
    for (const arquivo of ['PlayerBar', 'PlayerPill', 'Controles', 'Progresso', 'Volume', 'BotaoIcone']) {
      const fonte = ler(`../components/player/${arquivo}.svelte`);

      expect(fonte, arquivo).not.toContain('var(--tl-color-accent');
      expect(fonte, arquivo).not.toContain('--tl-color-quality-lossless');
    }
  });
});
