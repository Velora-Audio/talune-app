import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import FilaPainel from './FilaPainel.svelte';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(): string {
  return readFileSync(join(aqui, 'FilaPainel.svelte'), 'utf8');
}

function temClasse(markup: string, nome: string): boolean {
  return [...markup.matchAll(/class="([^"]*)"/g)].some((achado) =>
    (achado[1] ?? '').split(' ').includes(nome),
  );
}

const itens = [
  { id: 'a', titulo: 'Fio de Luz', artista: 'Íris Cobalto', duracaoMs: 252_000 },
  { id: 'b', titulo: 'Maré de Vidro', artista: 'Íris Cobalto', duracaoMs: 303_000 },
];

describe('FilaPainel', () => {
  it('mostra título e contagem quando o total existe', () => {
    const { body } = render(FilaPainel, {
      props: { titulo: 'Fila', total: 12, itens, aoTocarFaixa: () => {} },
    });

    expect(temClasse(body, 'fila')).toBe(true);
    expect(temClasse(body, 'titulo')).toBe(true);
    expect(body).toContain('Fila');
    expect(body).toContain('12 faixas');
  });

  it('contagem no singular e no zero', () => {
    const um = render(FilaPainel, {
      props: { titulo: 'Fila', total: 1, itens, aoTocarFaixa: () => {} },
    }).body;
    expect(um).toContain('1 faixa');
    expect(um).not.toContain('1 faixas');

    const zero = render(FilaPainel, {
      props: { titulo: 'Fila', total: 0, itens: [], aoTocarFaixa: () => {} },
    }).body;
    expect(zero).toContain('0 faixas');
  });

  it('sem total não desenha contagem', () => {
    const semTotal = render(FilaPainel, {
      props: { titulo: 'Fila', itens, aoTocarFaixa: () => {} },
    }).body;
    expect(temClasse(semTotal, 'contagem')).toBe(false);

    const totalNulo = render(FilaPainel, {
      props: { titulo: 'Fila', total: null, itens, aoTocarFaixa: () => {} },
    }).body;
    expect(temClasse(totalNulo, 'contagem')).toBe(false);
  });

  it('mostra a origem só quando ela existe', () => {
    const comOrigem = render(FilaPainel, {
      props: { titulo: 'Fila', origem: 'Disco · Maré de Vidro', itens, aoTocarFaixa: () => {} },
    }).body;

    expect(temClasse(comOrigem, 'origem')).toBe(true);
    expect(comOrigem).toContain('Disco · Maré de Vidro');

    const semOrigem = render(FilaPainel, {
      props: { titulo: 'Fila', origem: '  ', itens, aoTocarFaixa: () => {} },
    }).body;

    expect(temClasse(semOrigem, 'origem')).toBe(false);
  });

  it('lista as faixas numeradas pela posição, sem menu sem callback', () => {
    const { body } = render(FilaPainel, {
      props: { titulo: 'Fila', itens, aoTocarFaixa: () => {} },
    });

    expect(body).toContain('<ul');
    expect(body.split('<li').length - 1).toBe(2);
    expect(body).toContain('>01<');
    expect(body).toContain('>02<');
    expect(body).toContain('Fio de Luz');
    expect(body).toContain('Maré de Vidro');
    expect(body).not.toContain('Mais ações');
  });

  it('destaca só a faixa atual', () => {
    const { body } = render(FilaPainel, {
      props: { titulo: 'Fila', itens, faixaAtualId: 'b', aoTocarFaixa: () => {} },
    });

    expect(body.match(/aria-current="true"/g)?.length).toBe(1);
    expect(body).toContain('data-tocando');
  });

  it('sem faixa atual nenhuma linha fica marcada', () => {
    const { body } = render(FilaPainel, {
      props: { titulo: 'Fila', itens, faixaAtualId: null, aoTocarFaixa: () => {} },
    });

    expect(body).not.toContain('aria-current');
    expect(body).not.toContain('data-tocando');
  });

  it('fila vazia usa o Vazio comum, sem lista inventada', () => {
    const { body } = render(FilaPainel, {
      props: { titulo: 'Fila', total: 0, itens: [], aoTocarFaixa: () => {} },
    });

    expect(temClasse(body, 'vazio')).toBe(true);
    expect(body).not.toContain('<ul');
    expect(body).not.toContain('<li');
  });

  it('tripwire: reaproveita Vazio e LinhaFaixa em vez de reinventar', () => {
    const origem = fonte();

    expect(origem).toContain("from './Vazio.svelte'");
    expect(origem).toContain("from './LinhaFaixa.svelte'");
    expect(origem).not.toContain('{@html}');
    expect(origem).not.toContain('<button');
  });
});
