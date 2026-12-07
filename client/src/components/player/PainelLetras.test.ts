import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import type { LetraPagina } from '../../lib/ipc/types';
import PainelLetras from './PainelLetras.svelte';

const fonte = readFileSync(new URL('./PainelLetras.svelte', import.meta.url), 'utf8');

function letra(parcial: Partial<LetraPagina> = {}): LetraPagina {
  return {
    trackId: 42,
    text: 'sol\nmar',
    lines: [
      { atMs: 0, text: 'sol' },
      { atMs: 3000, text: 'mar' },
    ],
    synced: true,
    instrumental: false,
    provider: 'Musix',
    rtl: false,
    ...parcial,
  };
}

function tela(parcial: Record<string, unknown> = {}) {
  return render(PainelLetras, {
    props: {
      letra: letra(),
      linhaAtiva: 1,
      carregando: false,
      semFaixa: false,
      falha: false,
      aoFechar: () => undefined,
      aoBuscar: () => undefined,
      aoRecarregar: () => undefined,
      ...parcial,
    },
  });
}

describe('PainelLetras', () => {
  it('é um painel lateral de 360px com X e título', () => {
    const { body } = tela();

    expect(fonte).toContain('360px');
    expect(fonte).toContain('token-pendente:');
    expect(body).toContain('aria-label="Fechar letras"');
    expect(body).toContain('Letras');
  });

  it('marca a linha ativa, mostra o Sync e a fonte', () => {
    const { body } = tela();

    expect(body).toContain('data-linha-ativa');
    expect(body).toContain('aria-current="true"');
    expect(body).toContain('>Sync<');
    expect(body).toContain('Musix');
    expect(body).toContain('>sol<');
    expect(body).toContain('>mar<');
  });

  it('sem faixa explica que nada toca', () => {
    const { body } = tela({ letra: null, semFaixa: true, linhaAtiva: -1 });

    expect(body).toContain('Nada tocando');
    expect(body).toContain('Toque uma faixa para ver a letra aqui.');
  });

  it('carregando mostra latência e falha mostra retry', () => {
    expect(tela({ letra: null, carregando: true }).body).toContain('Carregando…');
    expect(tela({ letra: null, carregando: true }).body).not.toContain('>sol<');

    const { body } = tela({ letra: null, falha: true });

    expect(body).toContain('A letra não carregou.');
    expect(body).toContain('Tentar de novo');
  });

  it('instrumental e sem letras têm estados próprios', () => {
    expect(tela({ letra: letra({ instrumental: true, lines: [] }) }).body).toContain(
      'Faixa instrumental',
    );
    expect(tela({ letra: letra({ lines: [] }) }).body).toContain('Sem letra para esta faixa.');
    expect(tela({ letra: null }).body).toContain('Sem letra para esta faixa.');
  });

  it('linha com tempo busca ao clicar e a ativa rola para o centro', () => {
    expect(fonte).toContain('aoBuscar(');
    expect(fonte).toContain('atMs');
    expect(fonte).toContain('scrollIntoView');
    expect(fonte).toContain('prefers-reduced-motion');
    expect(tela().body).toContain('aria-label="Tocar a partir daqui"');
  });
});
