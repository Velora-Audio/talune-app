import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import Falha from './Falha.svelte';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(): string {
  return readFileSync(join(aqui, 'Falha.svelte'), 'utf8');
}

function corpo(parcial: Record<string, unknown> = {}): string {
  return render(Falha, {
    props: { mensagem: 'O catálogo não respondeu.', ...parcial },
  }).body;
}

describe('Falha', () => {
  it('anuncia o erro e mostra a mensagem real do core', () => {
    const body = corpo({ mensagem: 'engine fora do ar' });

    expect(body).toContain('role="alert"');
    expect(body).toContain('data-tom="erro"');
    expect(body).toContain('engine fora do ar');
  });

  it('oferece tentar de novo quando existe ação', () => {
    expect(corpo()).not.toContain('Tentar de novo');
    expect(corpo({ aoTentarDeNovo: () => {} })).toContain('Tentar de novo');
  });

  it('respeita o título da tela', () => {
    expect(corpo({ titulo: 'Não foi possível buscar' })).toContain('Não foi possível buscar');
    expect(corpo()).toContain('Não foi possível carregar');
  });

  it('vira o estado offline só com o código real de indisponibilidade', () => {
    const indisponivel = corpo({
      mensagem: 'engine_unavailable: taluned-win não está rodando',
      offline: true,
      aoTentarDeNovo: () => {},
    });

    expect(indisponivel).toContain('data-offline');
    expect(indisponivel).toContain('Engine indisponível');
    expect(indisponivel).toContain('taluned-win não está rodando');
    expect(indisponivel).toContain('Tentar de novo');
  });

  it('não inventa indisponibilidade para erro comum', () => {
    const body = corpo({ mensagem: 'engine indisponível' });

    expect(body).not.toContain('data-offline');
    expect(body).not.toContain('Engine indisponível');
  });

  it('reusa o Vazio e não duplica o markup de erro', () => {
    const origem = fonte();

    expect(origem).toContain("from './Vazio.svelte'");
    expect(origem).toContain('tom="erro"');
    expect(origem).not.toContain('{@html}');
  });
});
