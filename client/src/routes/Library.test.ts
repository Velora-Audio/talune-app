import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const fonte = readFileSync(new URL('./Library.svelte', import.meta.url), 'utf8');

describe('tela da biblioteca', () => {
  it('oferece embaralhar e tocar como ação primária real', () => {
    expect(fonte).toContain('Embaralhar e tocar');
    expect(fonte).toContain('getTocador');
    expect(fonte).toContain('tocarBibliotecaEmbaralhada');
    expect(fonte).toContain('variante="primario"');
  });

  it('trava a ação enquanto busca e anuncia o erro', () => {
    expect(fonte).toContain('ocupadoBiblioteca');
    expect(fonte).toContain('role="alert"');
  });

  it('não inventa o resto da tela: segue placeholder', () => {
    expect(fonte).toContain('A biblioteca ainda não foi implementada');
    expect(fonte).not.toContain('trackId');
  });
});
