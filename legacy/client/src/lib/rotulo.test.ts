import { describe, expect, it } from 'vitest';
import { rotuloDeTitulo, TITULO_INDISPONIVEL } from './rotulo';

describe('rótulo do título da biblioteca', () => {
  it('mantém o título real do contrato', () => {
    expect(rotuloDeTitulo('3005', 'Faixa Cinco')).toBe('Faixa Cinco');
  });

  it('não mostra o id quando o core gravou o id no lugar do título', () => {
    expect(rotuloDeTitulo('3005', '3005')).toBe(TITULO_INDISPONIVEL);
    expect(rotuloDeTitulo('album-1', 'album-1 ')).toBe(TITULO_INDISPONIVEL);
  });

  it('título vazio ou só de espaço cai no rótulo neutro', () => {
    expect(rotuloDeTitulo('3005', '')).toBe(TITULO_INDISPONIVEL);
    expect(rotuloDeTitulo('3005', '   ')).toBe(TITULO_INDISPONIVEL);
  });

  it('o rótulo neutro não inventa nome, id nem artista', () => {
    expect(TITULO_INDISPONIVEL).toBe('Título indisponível');
  });
});
