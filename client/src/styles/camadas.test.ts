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

  it('a fila e o reprodutor sobem para a camada do diálogo, acima da tela cheia', () => {
    const reprodutor = camadaDaRegra(app, '  .reprodutor');
    const coluna = camadaDaRegra(fila, '  .coluna');

    expect(reprodutor).toBe('dialog');
    expect(coluna).toBe('dialog');
    expect(valorDaCamada(reprodutor)).toBeGreaterThan(valorDaCamada('sheet'));
    expect(valorDaCamada(coluna)).toBeGreaterThan(valorDaCamada('sheet'));
  });

  it('o reprodutor vem depois da fila, para a camada igual ser vencida pela ordem', () => {
    const painel = app.indexOf('<PainelFila />');

    expect(painel).toBeGreaterThan(-1);
    expect(painel).toBeLessThan(app.indexOf('<section\n    class="reprodutor"'));
  });

  it('a sobreposição estreita não declara camada própria: herda a da coluna', () => {
    expect(camadaDaRegra(fila, '    .fila', '@media (width < 64rem)')).toBe('');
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
