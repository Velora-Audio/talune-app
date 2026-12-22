import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import FolhaQualidade, {
  indicePorTecla,
  subtituloQualidade,
} from './FolhaQualidade.svelte';
import { OPCOES_QUALIDADE } from '../../lib/tocador/qualidades';

const obrigatorias = {
  aberta: true,
  qualidadeAtual: 'HIGH' as const,
  aoEscolher: () => {},
  aoFechar: () => {},
};

describe('FolhaQualidade', () => {
  it('fechada não monta painel nenhum', () => {
    const { body } = render(FolhaQualidade, { props: { ...obrigatorias, aberta: false } });

    expect(body).not.toContain('role="dialog"');
    expect(body).not.toContain('Qualidade do áudio');
  });

  it('abre como painel ancorado, sem modal, scrim nem botão de fechar', () => {
    const { body } = render(FolhaQualidade, { props: obrigatorias });

    expect(body).toContain('role="dialog"');
    expect(body).toContain('class="painel');
    expect(body).toContain('Qualidade do áudio');
    expect(body).not.toContain('<dialog');
    expect(body).not.toContain('aria-label="Fechar"');
    expect(fonte).not.toContain('showModal');
    expect(fonte).not.toContain('::backdrop');
    expect(fonte).toContain('inset-block-end: calc(100% + var(--tl-space-sm))');
  });

  it('mostra a resolução atual no subtítulo, ou o convite padrão', () => {
    const comRotulo = render(FolhaQualidade, {
      props: { ...obrigatorias, rotuloAtual: '24-BIT 96KHZ' },
    });

    expect(comRotulo.body).toContain('24-BIT 96KHZ');
    expect(comRotulo.body).not.toContain('Escolha a resolução para reprodução ao vivo.');

    const semRotulo = render(FolhaQualidade, { props: obrigatorias });

    expect(semRotulo.body).toContain('Escolha a resolução para reprodução ao vivo.');
  });

  it('lista as opções como rádio com título, selo e confirmação', () => {
    const { body } = render(FolhaQualidade, { props: obrigatorias });

    expect(body).toContain('role="radiogroup"');
    expect(body).toContain('aria-label="Qualidade do áudio"');
    expect(body).toContain('role="radio"');
    expect(body).toContain('opcao-titulo');
    expect(body).toContain('opcao-marca');

    for (const opcao of OPCOES_QUALIDADE) {
      expect(body).toContain(opcao.rotulo);
      expect(body).toContain(opcao.selo);
    }
  });

  it('cada selo leva a cor do tier da opção', () => {
    const { body } = render(FolhaQualidade, { props: obrigatorias });

    expect(body).toContain('AAC 96 kbps');
    expect(body).toContain('AAC 320 kbps');
    expect(body).toContain('16-bit 44.1 kHz');
    expect(body).toContain('24-bit 192 kHz');
    expect(body.match(/data-tier="lossy"/g)).toHaveLength(2);
    expect(body).toContain('data-tier="lossless"');
    expect(body).toContain('data-tier="hi_res_192"');
  });

  it('marca só a qualidade pedida e tira o resto da ordem de tabulação', () => {
    const { body } = render(FolhaQualidade, {
      props: { ...obrigatorias, qualidadeAtual: 'LOSSLESS' },
    });
    const partes = body.split('<button');

    expect(body).toContain('aria-checked="true"');
    expect(partes.filter((parte) => parte.includes('aria-checked="true"'))).toHaveLength(1);
    expect(body).toContain('tabindex="0"');
    expect(body).toContain('tabindex="-1"');
    const marcada = partes.find((parte) => parte.includes('Lossless')) ?? '';
    expect(marcada).toContain('aria-checked="true"');
    expect(marcada).toContain('tabindex="0"');
  });

  it('mostra sempre as quatro opções, sem filtrar pela faixa', () => {
    const { body } = render(FolhaQualidade, {
      props: obrigatorias,
    });

    for (const opcao of OPCOES_QUALIDADE) {
      expect(body).toContain(opcao.rotulo);
    }
  });

  it('mostra o erro de qualidade como alerta, sem html cru', () => {
    const { body } = render(FolhaQualidade, {
      props: { ...obrigatorias, erro: '<b>falhou</b>' },
    });

    expect(body).toContain('role="alert"');
    expect(body).toContain('&lt;b>falhou&lt;/b>');
    expect(body).not.toContain('<b>falhou</b>');
  });

  it('sem erro não reserva alerta', () => {
    for (const erro of [null, '', '   ']) {
      const { body } = render(FolhaQualidade, { props: { ...obrigatorias, erro } });

      expect(body).not.toContain('role="alert"');
    }
  });

  it('navega o grupo por setas, Home e End', () => {
    expect(fonte).toContain('onkeydown={moverSelecao}');
    expect(fonte).toContain('indicePorTecla(evento.key, atual, opcoes.length)');
  });

  it('ao escolher, chama o callback com o valor do wire e fecha', () => {
    expect(fonte).toContain('void aoEscolher(opcao.valor)');
    expect(fonte).toContain('fechar(true);');
    expect(fonte).not.toContain('onchange');
  });

  it('fecha por Esc, clique ou foco fora e devolve o foco ao selo', () => {
    expect(fonte).toContain('<svelte:window onpointerdown={aoApontarFora} onfocusin={aoFocarFora} onkeydown={aoTeclar} />');
    expect(fonte).toContain("evento.key !== 'Escape'");
    expect(fonte).toContain('foraDoConjunto(evento.target)');
    expect(fonte).toContain('[data-focus-key="tocador-qualidade"]');
    expect(fonte).toContain('devolverFoco) gatilho?.focus()');
  });
});

describe('subtituloQualidade', () => {
  it('mostra a resolução entregue', () => {
    expect(subtituloQualidade('24-BIT 96KHZ')).toBe('24-BIT 96KHZ');
  });

  it('sem resolução convida a escolher ao vivo', () => {
    expect(subtituloQualidade(null)).toBe('Escolha a resolução para reprodução ao vivo.');
    expect(subtituloQualidade('   ')).toBe('Escolha a resolução para reprodução ao vivo.');
  });
});

describe('indicePorTecla', () => {
  it('seta para frente avança e dá a volta no fim', () => {
    expect(indicePorTecla('ArrowDown', 0, 4)).toBe(1);
    expect(indicePorTecla('ArrowRight', 3, 4)).toBe(0);
  });

  it('seta para trás recua e dá a volta no começo', () => {
    expect(indicePorTecla('ArrowUp', 0, 4)).toBe(3);
    expect(indicePorTecla('ArrowLeft', 2, 4)).toBe(1);
  });

  it('Home e End vão aos extremos', () => {
    expect(indicePorTecla('Home', 2, 4)).toBe(0);
    expect(indicePorTecla('End', 1, 4)).toBe(3);
  });

  it('tecla que não move seleção não é consumida', () => {
    expect(indicePorTecla('Tab', 0, 4)).toBeNull();
    expect(indicePorTecla('Enter', 0, 4)).toBeNull();
  });

  it('grupo vazio não devolve índice', () => {
    expect(indicePorTecla('ArrowDown', 0, 0)).toBeNull();
  });
});

const fonte = readFileSync(new URL('./FolhaQualidade.svelte', import.meta.url), 'utf8');
