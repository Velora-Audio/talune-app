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
});
