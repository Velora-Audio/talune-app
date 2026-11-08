import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import LinhaFaixa, { formatarDuracao, formatarNumero } from './LinhaFaixa.svelte';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(): string {
  return readFileSync(join(aqui, 'LinhaFaixa.svelte'), 'utf8');
}

function temClasse(markup: string, nome: string): boolean {
  return [...markup.matchAll(/class="([^"]*)"/g)].some((achado) =>
    (achado[1] ?? '').split(' ').includes(nome),
  );
}

describe('formatarNumero', () => {
  it('preenche a posição com dois dígitos', () => {
    expect(formatarNumero(1)).toBe('01');
    expect(formatarNumero(10)).toBe('10');
    expect(formatarNumero(104)).toBe('104');
  });

  it('devolve nulo quando não há posição válida', () => {
    expect(formatarNumero(null)).toBeNull();
    expect(formatarNumero(undefined)).toBeNull();
    expect(formatarNumero(0)).toBeNull();
    expect(formatarNumero(-3)).toBeNull();
    expect(formatarNumero(Number.NaN)).toBeNull();
    expect(formatarNumero(Number.POSITIVE_INFINITY)).toBeNull();
  });
});

describe('formatarDuracao', () => {
  it('formata m:ss', () => {
    expect(formatarDuracao(252_000)).toBe('4:12');
    expect(formatarDuracao(5_000)).toBe('0:05');
    expect(formatarDuracao(59_600)).toBe('1:00');
    expect(formatarDuracao(3_723_000)).toBe('62:03');
  });

  it('devolve nulo quando não há duração válida', () => {
    expect(formatarDuracao(null)).toBeNull();
    expect(formatarDuracao(undefined)).toBeNull();
    expect(formatarDuracao(0)).toBeNull();
    expect(formatarDuracao(-2_000)).toBeNull();
    expect(formatarDuracao(Number.NaN)).toBeNull();
  });
});

describe('LinhaFaixa', () => {
  it('mostra número, título, artista e duração', () => {
    const { body } = render(LinhaFaixa, {
      props: {
        id: 'faixa-1',
        numero: 1,
        titulo: 'Fio de Luz',
        artista: 'Íris Cobalto',
        duracaoMs: 252_000,
        aoTocar: () => {},
      },
    });

    expect(temClasse(body, 'linha-faixa')).toBe(true);
    expect(temClasse(body, 'numero')).toBe(true);
    expect(temClasse(body, 'titulo')).toBe(true);
    expect(temClasse(body, 'artista')).toBe(true);
    expect(temClasse(body, 'duracao')).toBe(true);
    expect(body).toContain('>01<');
    expect(body).toContain('Fio de Luz');
    expect(body).toContain('Íris Cobalto');
    expect(body).toContain('4:12');
  });

  it('mostra o selo de explícito quando a faixa é explícita', () => {
    const { body } = render(LinhaFaixa, {
      props: { id: 'faixa-1', titulo: 'Fio de Luz', explicito: true, aoTocar: () => {} },
    });

    expect(body).toContain('selo-explicito');
    expect(body).toContain('aria-label="Conteúdo explícito"');
  });

  it('omite artista e duração ausentes, sem elemento sobrando', () => {
    const { body } = render(LinhaFaixa, {
      props: { id: 'faixa-1', titulo: 'Fio de Luz', aoTocar: () => {} },
    });

    expect(temClasse(body, 'artista')).toBe(false);
    expect(temClasse(body, 'duracao')).toBe(false);
    expect(temClasse(body, 'numero')).toBe(true);
    expect(body).not.toContain('0:00');
  });

  it('artista em branco também não vira elemento', () => {
    const { body } = render(LinhaFaixa, {
      props: { id: 'faixa-1', titulo: 'Fio de Luz', artista: '   ', aoTocar: () => {} },
    });

    expect(temClasse(body, 'artista')).toBe(false);
  });

  it('número ausente não vira zero nem texto inventado', () => {
    const { body } = render(LinhaFaixa, {
      props: { id: 'faixa-1', numero: null, titulo: 'Fio de Luz', aoTocar: () => {} },
    });

    expect(temClasse(body, 'numero')).toBe(true);
    expect(body).not.toContain('>00<');
    expect(body).not.toContain('>0<');
  });

  it('marca a faixa atual sem inventar estado quando não toca', () => {
    const props = {
      id: 'faixa-1',
      titulo: 'Fio de Luz',
      aoTocar: () => {},
    };

    const parada = render(LinhaFaixa, { props }).body;
    expect(parada).not.toContain('aria-current');
    expect(parada).not.toContain('data-tocando');

    const tocando = render(LinhaFaixa, { props: { ...props, tocando: true } }).body;
    expect(tocando).toContain('aria-current="true"');
    expect(tocando).toContain('data-tocando');
  });

  it('reticências só nascem com callback de menu', () => {
    const semCallback = render(LinhaFaixa, {
      props: { id: 'faixa-1', titulo: 'Fio de Luz', aoTocar: () => {} },
    }).body;

    expect(semCallback).not.toContain('Mais ações');
    expect(temClasse(semCallback, 'menu')).toBe(false);

    const comCallback = render(LinhaFaixa, {
      props: { id: 'faixa-1', titulo: 'Fio de Luz', aoTocar: () => {}, aoAbrirMenu: () => {} },
    }).body;

    expect(comCallback).toContain('Mais ações para Fio de Luz');
    expect(temClasse(comCallback, 'menu')).toBe(true);
  });

  it('tripwire: a linha toca pelo id e o menu recebe o id', () => {
    const origem = fonte();

    expect(origem).toContain('onclick={() => aoTocar(id)}');
    expect(origem).toContain('aoAbrirMenu?.(id)');
    expect(origem).toContain("from '../Icone.svelte'");
    expect(origem).not.toContain('{@html}');
  });
});
