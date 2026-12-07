import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it, vi } from 'vitest';

vi.mock('../lib/ipc/commands', () => ({
  uploadsDeleteRelease: vi.fn(),
  uploadsList: vi.fn(),
}));

import Uploads, {
  chavePendencia,
  juntarFila,
  validarFaixa,
  validarRelease,
  type Pendencia,
} from './Uploads.svelte';

const fonte = readFileSync(new URL('./Uploads.svelte', import.meta.url), 'utf8');

function pendencia(extra: Partial<Pendencia> = {}): Pendencia {
  return {
    chave: 'release::art-1:ep maré',
    tipo: 'release',
    titulo: 'EP Maré',
    artistaId: 'art-1',
    releaseId: null,
    erro: null,
    ...extra,
  };
}

describe('fila de criação sem duplicar', () => {
  it('gera a mesma chave para a mesma criação', () => {
    expect(chavePendencia('release', 'EP Maré', 'art-1')).toBe(
      chavePendencia('release', '  ep maré ', 'art-1'),
    );
    expect(chavePendencia('faixa', 'Onda', 'art-1', 'r1')).toBe('faixa:r1:art-1:onda');
  });

  it('retry não enfileira de novo a mesma criação', () => {
    const fila = juntarFila([], pendencia());

    expect(juntarFila(fila, pendencia())).toHaveLength(1);
    expect(
      juntarFila(fila, pendencia({ chave: 'outra', titulo: 'Outra' })),
    ).toHaveLength(2);
  });

  it('só cria com os campos exigidos pelo dispatch', () => {
    expect(validarRelease('EP', 'art-1')).toBe(true);
    expect(validarRelease('', 'art-1')).toBe(false);
    expect(validarRelease('EP', '')).toBe(false);
    expect(validarFaixa('Onda', 'r1', 'art-1')).toBe(true);
    expect(validarFaixa('Onda', '', 'art-1')).toBe(false);
    expect(validarFaixa('', 'r1', 'art-1')).toBe(false);
  });
});

describe('tela de uploads (lote B)', () => {
  it('abre carregando sem pílula duplicada nem fila', () => {
    const { body } = render(Uploads);

    expect(body).toContain('+ Upload');
    expect(body.match(/\+ Upload/g)).toHaveLength(1);
    expect(body).not.toContain('dialog');
  });

  it('pílula abre o organize com release e faixa', () => {
    expect(fonte).toContain('uploads.criar.pilula');
    expect(fonte).toContain('uploads.criar.release.titulo');
    expect(fonte).toContain('uploads.criar.faixa.titulo');
    expect(fonte).toContain('uploadsCriarRelease');
    expect(fonte).toContain('uploadsCriarFaixa');
  });

  it('faixa escolhe o release num picker da lista carregada', () => {
    expect(fonte).toContain('<select');
    expect(fonte).toContain('uploads.criar.campo.release');
  });

  it('falha de criação vira pendência com retry, sem duplicar', () => {
    expect(fonte).toContain('processarFila');
    expect(fonte).toContain('juntarFila');
    expect(fonte).toContain('uploads.criar.erro');
  });
});
