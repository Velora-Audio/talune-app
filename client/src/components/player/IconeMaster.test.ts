import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import IconeMaster from './IconeMaster.svelte';

describe('IconeMaster', () => {
  it('aparece só para hi_res e hi_res_192', () => {
    for (const tier of ['hi_res', 'hi_res_192']) {
      const { body } = render(IconeMaster, { props: { tier } });

      expect(body).toContain('aria-label="Master"');
      expect(body).toContain(`data-tier="${tier}"`);
      expect(body).toContain('currentColor');
    }
    for (const tier of ['lossy', 'lossless', 'x', null]) {
      expect(render(IconeMaster, { props: { tier } }).body).not.toContain('Master');
    }
  });
});
