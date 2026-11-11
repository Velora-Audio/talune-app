import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const tokens = readFileSync(new URL('./tokens.css', import.meta.url), 'utf8');

function ler(caminho: string): string {
  return readFileSync(new URL(caminho, import.meta.url), 'utf8');
}

function valorDaCamada(nome: string): number {
  const achado = tokens.match(new RegExp(`--tl-z-${nome}:\\s*(\\d+)`));
  return Number(achado?.[1]);
}

function camadaDaRegra(fonte: string, seletor: string, depoisDe = '<style>'): string {
  const estilo = fonte.slice(fonte.indexOf('<style>'));
  const inicio = estilo.indexOf(`${seletor} {`, estilo.indexOf(depoisDe));
  const fim = estilo.indexOf('\n  }', inicio);
  const achado = estilo.slice(inicio, fim).match(/z-index:\s*var\(--tl-z-([a-z]+)\)/);
  return achado?.[1] ?? '';
}

const app = ler('../App.svelte');
const fila = ler('../components/fila/PainelFila.svelte');
const volume = ler('../components/player/Volume.svelte');
const folha = ler('../components/player/FolhaQualidade.svelte');

describe('camadas de empilhamento do shell', () => {
  it('a escala é conteúdo < sticky < overlay < sheet < dialog < toast', () => {
    const escala = ['content', 'sticky', 'overlay', 'sheet', 'dialog', 'toast'].map(valorDaCamada);

    expect(escala.every(Number.isFinite)).toBe(true);
    expect([...escala].sort((a, b) => a - b)).toEqual(escala);
  });

  it('o reprodutor, e com ele o popup de volume, fica acima da fila sobreposta', () => {
    const reprodutor = camadaDaRegra(app, '  .reprodutor');
    const sobreposta = camadaDaRegra(fila, '    .fila', '@media (width < 64rem)');

    expect(reprodutor).toBe('overlay');
    expect(sobreposta).toBe('sticky');
    expect(valorDaCamada(reprodutor)).toBeGreaterThan(valorDaCamada(sobreposta));
  });

  it('a fila sobreposta fica acima do conteúdo', () => {
    const sobreposta = camadaDaRegra(fila, '    .fila', '@media (width < 64rem)');

    expect(valorDaCamada(sobreposta)).toBeGreaterThan(valorDaCamada('content'));
  });

  it('o aside ancorado não declara camada: só a sobreposição estreita declara', () => {
    expect(camadaDaRegra(fila, '  .fila')).toBe('');
    expect(camadaDaRegra(fila, '  .coluna')).toBe('');
  });

  it('o popup de volume e a folha de qualidade vivem na camada do reprodutor', () => {
    expect(camadaDaRegra(volume, '  .painel')).toBe('overlay');
    expect(camadaDaRegra(folha, '  .painel')).toBe('overlay');
  });

  it('a fila vem depois do conteúdo e antes do reprodutor, para desempatar a camada sticky pela ordem', () => {
    const posicaoFila = app.indexOf('<PainelFila />');

    expect(app.indexOf('<div class="conteudo">')).toBeLessThan(posicaoFila);
    expect(posicaoFila).toBeLessThan(app.indexOf('<section\n    class="reprodutor"'));
  });

  it('nenhum z-index numérico na casca, na fila e no popup do player', () => {
    for (const origem of [app, fila, volume, folha]) {
      expect(origem).not.toMatch(/z-index:\s*-?\d/);
    }
  });
});
