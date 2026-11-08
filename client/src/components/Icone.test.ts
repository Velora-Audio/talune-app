import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const fonte = readFileSync(new URL('./Icone.svelte', import.meta.url), 'utf8');

describe('Icone', () => {
  it('registra o glifo de reticências do Lucide', () => {
    expect(fonte).toContain("import Ellipsis from '@lucide/svelte/icons/ellipsis'");
    expect(fonte).toContain("reticencias: Ellipsis");
  });

  it('expõe reticências como nome de glifo', () => {
    expect(fonte).toContain("'reticencias'");
  });

  it('guarda um glifo para cada sentido do recolher', () => {
    expect(fonte).toContain("import ArrowLeftToLine from '@lucide/svelte/icons/arrow-left-to-line'");
    expect(fonte).toContain("import ArrowRightFromLine from '@lucide/svelte/icons/arrow-right-from-line'");
    expect(fonte).toContain('recolher: ArrowLeftToLine');
    expect(fonte).toContain('expandir: ArrowRightFromLine');
  });

  it('tem um tamanho pequeno de 16px para o toggle do trilho', () => {
    expect(fonte).toContain("tamanho?: 'padrao' | 'medio' | 'pequeno'");
    expect(fonte).toMatch(/\[data-tamanho='pequeno'\] \{\s*inline-size: var\(--tl-space-lg\);\s*block-size: var\(--tl-space-lg\)/);
  });

  it('tem um tamanho medio de 18px para o hamburger da barra', () => {
    expect(fonte).toMatch(/\[data-tamanho='medio'\] \{\s*inline-size: calc\(var\(--tl-space-lg\) \+ var\(--tl-space-xxs\)\);\s*block-size: calc\(var\(--tl-space-lg\) \+ var\(--tl-space-xxs\)\)/);
  });

  it('registra o glifo de explícito', () => {
    expect(fonte).toContain("import SquareLetterE from '@lucide/svelte/icons/square-letter-e'");
    expect(fonte).toContain('explicito: SquareLetterE');
  });
});
