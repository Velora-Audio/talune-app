import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it, vi } from 'vitest';
import FolhaEmbaralhar, {
  escolherEscopo,
  escopoInicial,
  indicePorTecla,
  type EscopoEmbaralhar,
} from './FolhaEmbaralhar.svelte';

const fonte = readFileSync(new URL('./FolhaEmbaralhar.svelte', import.meta.url), 'utf8');

const escopos: EscopoEmbaralhar[] = [
  { id: 'artista', rotulo: 'Top faixas do artista' },
  { id: 'disco', rotulo: 'Faixas do disco' },
  { id: 'colecao', rotulo: 'Faixas da coleção' },
];

const obrigatorias = {
  aberta: true,
  escopos,
  aoEscolher: () => {},
  aoFechar: () => {},
};

function botaoCom(body: string, rotulo: string): string {
  return body.split('<button').find((parte) => parte.includes(rotulo)) ?? '';
}

describe('FolhaEmbaralhar', () => {
  it('fechada não monta diálogo nenhum', () => {
    const { body } = render(FolhaEmbaralhar, { props: { ...obrigatorias, aberta: false } });

    expect(body).not.toContain('<dialog');
    expect(body).not.toContain('Embaralhar o quê?');
    expect(body).not.toContain('role="radiogroup"');
  });

  it('aberta usa o Dialogo comum, com confirmar primário e não destrutivo', () => {
    const { body } = render(FolhaEmbaralhar, { props: obrigatorias });

    expect(body).toContain('<dialog');
    expect(body).toContain('Embaralhar o quê?');
    expect(body).toContain('data-variante="primario"');
    expect(body).not.toContain('data-variante="perigo"');
  });

  it('lista os escopos como grupo de rádio, marcando o atual', () => {
    const { body } = render(FolhaEmbaralhar, {
      props: { ...obrigatorias, escopoAtual: 'disco' },
    });

    expect(body).toContain('role="radiogroup"');
    expect(body).toContain('aria-label="Escopo do embaralhamento"');

    for (const escopo of escopos) {
      expect(body).toContain(escopo.rotulo);
      expect(botaoCom(body, escopo.rotulo)).toContain('role="radio"');
    }

    expect(botaoCom(body, 'Faixas do disco')).toContain('aria-checked="true"');
    expect(botaoCom(body, 'Top faixas do artista')).toContain('aria-checked="false"');
    expect(botaoCom(body, 'Faixas da coleção')).toContain('aria-checked="false"');
  });

  it('sem escopo atual, marca o primeiro da lista', () => {
    const { body } = render(FolhaEmbaralhar, { props: obrigatorias });

    expect(botaoCom(body, 'Top faixas do artista')).toContain('aria-checked="true"');
  });

  it('escopo atual fora da lista não inventa seleção', () => {
    const { body } = render(FolhaEmbaralhar, {
      props: { ...obrigatorias, escopoAtual: 'sumiu' },
    });

    expect(botaoCom(body, 'Top faixas do artista')).toContain('aria-checked="true"');
  });

  it('semente ausente ou em branco não vira pill', () => {
    for (const semente of [null, '', '   ']) {
      const { body } = render(FolhaEmbaralhar, { props: { ...obrigatorias, semente } });

      expect(body).not.toContain('Semente');
      expect(body).not.toContain('mesmo seed');
      expect(body).not.toContain('semente-valor');
    }
  });

  it('semente presente aparece como texto, sem html cru', () => {
    const { body } = render(FolhaEmbaralhar, {
      props: { ...obrigatorias, semente: '<b>9A21</b>' },
    });

    expect(body).toContain('Semente');
    expect(body).toContain('&lt;b>9A21&lt;/b>');
    expect(body).not.toContain('<b>');
    expect(fonte).not.toContain('{@html}');
  });

  it('o grupo de rádio anda pelas setas, Home e End', () => {
    expect(fonte).toContain('onkeydown={moverSelecao}');
    expect(fonte).toContain('indicePorTecla(evento.key, atual, escopos.length)');
  });

  it('só o escopo marcado entra na ordem de tabulação', () => {
    const { body } = render(FolhaEmbaralhar, {
      props: { ...obrigatorias, escopoAtual: 'disco' },
    });

    expect(botaoCom(body, 'Faixas do disco')).toContain('tabindex="0"');
    expect(botaoCom(body, 'Top faixas do artista')).toContain('tabindex="-1"');
    expect(botaoCom(body, 'Faixas da coleção')).toContain('tabindex="-1"');
  });

  it('tripwire: fecha por fechar no cancelar e escolhe por aoEscolher no confirmar', () => {
    expect(fonte).toContain("import Dialogo from './Dialogo.svelte'");
    expect(fonte).toContain('aoCancelar={fechar}');
    expect(fonte).toContain('aoConfirmar={confirmar}');
    expect(fonte).toContain('escolherEscopo(selecionado, aoEscolher)');
    expect(fonte).toContain('aoFechar();');
    expect(fonte).toContain('onclick={() => (escolhido = escopo.id)}');
  });
});

describe('escopoInicial', () => {
  it('mantém o escopo atual quando ele existe na lista', () => {
    expect(escopoInicial(escopos, 'disco')).toBe('disco');
  });

  it('cai no primeiro escopo quando o atual não existe', () => {
    expect(escopoInicial(escopos, 'sumiu')).toBe('artista');
    expect(escopoInicial(escopos, null)).toBe('artista');
  });

  it('sem escopo devolve nulo, sem simular escolha', () => {
    expect(escopoInicial([], 'disco')).toBeNull();
  });
});

describe('indicePorTecla', () => {
  it('seta para frente avança e dá a volta no fim', () => {
    expect(indicePorTecla('ArrowDown', 0, 3)).toBe(1);
    expect(indicePorTecla('ArrowRight', 0, 3)).toBe(1);
    expect(indicePorTecla('ArrowDown', 2, 3)).toBe(0);
  });

  it('seta para trás recua e dá a volta no começo', () => {
    expect(indicePorTecla('ArrowUp', 2, 3)).toBe(1);
    expect(indicePorTecla('ArrowLeft', 2, 3)).toBe(1);
    expect(indicePorTecla('ArrowUp', 0, 3)).toBe(2);
  });

  it('Home e End vão aos extremos', () => {
    expect(indicePorTecla('Home', 1, 3)).toBe(0);
    expect(indicePorTecla('End', 1, 3)).toBe(2);
  });

  it('nada focado entra pela ponta certa', () => {
    expect(indicePorTecla('ArrowDown', -1, 3)).toBe(0);
    expect(indicePorTecla('ArrowUp', -1, 3)).toBe(2);
  });

  it('tecla que não move seleção não é consumida', () => {
    expect(indicePorTecla('Tab', 0, 3)).toBeNull();
    expect(indicePorTecla('Enter', 0, 3)).toBeNull();
    expect(indicePorTecla('a', 0, 3)).toBeNull();
  });

  it('grupo vazio não devolve índice', () => {
    expect(indicePorTecla('ArrowDown', 0, 0)).toBeNull();
  });
});

describe('escolherEscopo', () => {
  it('entrega ao chamador o id escolhido', () => {
    const aoEscolher = vi.fn();

    expect(escolherEscopo('disco', aoEscolher)).toBe(true);
    expect(aoEscolher).toHaveBeenCalledWith('disco');
  });

  it('sem escolha não chama o callback', () => {
    const aoEscolher = vi.fn();

    expect(escolherEscopo(null, aoEscolher)).toBe(false);
    expect(aoEscolher).not.toHaveBeenCalled();
  });
});
