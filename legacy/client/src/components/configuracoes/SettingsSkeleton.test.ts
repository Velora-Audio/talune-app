import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import SettingsSkeleton from './SettingsSkeleton.svelte';

describe('SettingsSkeleton', () => {
  it('anuncia o carregamento e desenha as linhas pedidas', () => {
    const { body } = render(SettingsSkeleton, {
      props: { linhas: 4, rotulo: 'Carregando saídas' },
    });

    expect(body).toContain('role="status"');
    expect(body).toContain('aria-live="polite"');
    expect(body).toContain('Carregando saídas');
    expect((body.match(/class="linha\b/g) ?? []).length).toBe(4);
  });

  it('mínimo de uma linha', () => {
    const { body } = render(SettingsSkeleton, { props: { linhas: 0 } });

    expect((body.match(/class="linha\b/g) ?? []).length).toBe(1);
  });
});
