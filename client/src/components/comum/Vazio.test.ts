import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import Vazio from './Vazio.svelte';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(): string {
  return readFileSync(join(aqui, 'Vazio.svelte'), 'utf8');
}

function temClasse(markup: string, nome: string): boolean {
  return [...markup.matchAll(/class="([^"]*)"/g)].some((achado) =>
    (achado[1] ?? '').split(' ').includes(nome),
  );
}

function glifo(markup: string): string {
  return markup.match(/class="[^"]*\bbxf?\s+(bx-[a-z-]+)/)?.[1] ?? '';
}

describe('Vazio', () => {
  it('mostra glifo, título e corpo', () => {
    const { body } = render(Vazio, {
      props: { titulo: 'Nada neste recorte', corpo: 'Remova um filtro ou amplie o período.' },
    });

    expect(temClasse(body, 'vazio')).toBe(true);
    expect(temClasse(body, 'glifo')).toBe(true);
    expect(temClasse(body, 'icone')).toBe(true);
    expect(body).toContain('Nada neste recorte');
    expect(body).toContain('Remova um filtro ou amplie o período.');
    expect(body).not.toContain('<button');
  });

  it('sem corpo não deixa parágrafo vazio', () => {
    const semCorpo = render(Vazio, { props: { titulo: 'Fila vazia' } });
    expect(temClasse(semCorpo.body, 'corpo')).toBe(false);

    const corpoEmBranco = render(Vazio, { props: { titulo: 'Fila vazia', corpo: '   ' } });
    expect(temClasse(corpoEmBranco.body, 'corpo')).toBe(false);
  });

  it('ação nasce desligada e só aparece com rótulo e callback', () => {
    const semCallback = render(Vazio, { props: { titulo: 'Erro', acaoRotulo: 'Tentar de novo' } });
    expect(semCallback.body).not.toContain('<button');

    const semRotulo = render(Vazio, { props: { titulo: 'Erro', aoAcao: () => {} } });
    expect(semRotulo.body).not.toContain('<button');

    const rotuloEmBranco = render(Vazio, {
      props: { titulo: 'Erro', acaoRotulo: '  ', aoAcao: () => {} },
    });
    expect(rotuloEmBranco.body).not.toContain('<button');

    const completo = render(Vazio, {
      props: { titulo: 'Erro', acaoRotulo: 'Tentar de novo', aoAcao: () => {} },
    });

    expect(completo.body).toContain('<button');
    expect(completo.body).toContain('type="button"');
    expect(completo.body).toContain('Tentar de novo');
  });

  it('tom neutro usa ação secundária e tom erro usa ação primária', () => {
    const neutro = render(Vazio, {
      props: { titulo: 'Fila vazia', acaoRotulo: 'Buscar', aoAcao: () => {} },
    });

    expect(neutro.body).toContain('data-tom="neutro"');
    expect(neutro.body).toContain('data-variante="secundario"');
    expect(neutro.body).not.toContain('data-tom="erro"');

    const erro = render(Vazio, {
      props: {
        titulo: 'Não foi possível carregar',
        acaoRotulo: 'Tentar de novo',
        aoAcao: () => {},
        tom: 'erro',
      },
    });

    expect(erro.body).toContain('data-tom="erro"');
    expect(erro.body).toContain('data-variante="primario"');
  });

  it('o glifo muda com o tom: buscar no neutro, aviso no erro', () => {
    const neutro = glifo(render(Vazio, { props: { titulo: 'Fila vazia' } }).body);
    const erro = glifo(render(Vazio, { props: { titulo: 'Falhou', tom: 'erro' } }).body);

    expect(neutro).not.toBe('');
    expect(erro).not.toBe('');
    expect(erro).not.toBe(neutro);
  });

  it('aceita glifo explícito e mantém o padrão por tom', () => {
    const padraoErro = glifo(render(Vazio, { props: { titulo: 'Falhou', tom: 'erro' } }).body);
    const semTom = glifo(render(Vazio, { props: { titulo: 'Fila vazia' } }).body);
    const sobreposto = glifo(
      render(Vazio, { props: { titulo: 'Fila vazia', glifo: 'fila' } }).body,
    );

    expect(sobreposto).not.toBe('');
    expect(sobreposto).not.toBe(semTom);
    expect(sobreposto).not.toBe(padraoErro);

    const erroComGlifo = glifo(
      render(Vazio, { props: { titulo: 'Falhou', tom: 'erro', glifo: 'buscar' } }).body,
    );

    expect(erroComGlifo).toBe(semTom);
    expect(erroComGlifo).not.toBe(padraoErro);
  });

  it('tripwire: o tom escolhe o glifo e o Botao comum', () => {
    const origem = fonte();

    expect(origem).toContain("tom === 'erro' ? 'aviso' : 'buscar'");
    expect(origem).toContain("from './Botao.svelte'");
    expect(origem).toContain('aoClicar={aoAcao}');
    expect(origem).not.toContain('.botao {');
    expect(origem).not.toContain('{@html}');
  });

  it('tripwire: glifo vem do Icone do repositório', () => {
    const origem = fonte();

    expect(origem).toContain("from '../Icone.svelte'");
    expect(origem).toContain('<Icone nome={glifoVisivel}');
  });
});
