import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import CrossfadeControle, { rotuloCrossfade } from './CrossfadeControle.svelte';
import { FRAG_EN, FRAG_PTB } from '../../lib/i18n/fragmentos/telas-a';

const fonte = readFileSync(new URL('./CrossfadeControle.svelte', import.meta.url), 'utf8');

describe('rotuloCrossfade', () => {
  it('zero mostra Off e valores mostram x.x s no idioma', () => {
    expect(rotuloCrossfade(0, FRAG_PTB, 'pt-BR')).toBe('Off');
    expect(rotuloCrossfade(2500, FRAG_PTB, 'pt-BR')).toBe('2,5 s');
    expect(rotuloCrossfade(2500, FRAG_EN, 'en')).toBe('2.5 s');
    expect(rotuloCrossfade(12000, FRAG_PTB, 'pt-BR')).toBe('12,0 s');
  });
});

describe('CrossfadeControle', () => {
  it('mostra slider de passo 0,5 s com a caixa Off/x.x s', () => {
    const { body } = render(CrossfadeControle);

    expect(body).toContain('type="range"');
    expect(body).toContain('step="500"');
    expect(body).toContain('max="12000"');
    expect(body).toContain('aria-label="Duração do crossfade"');
    expect(body).toContain('<output');
    expect(body).toContain('>Off<');
  });

  it('em bit-perfect desabilita e explica', () => {
    const { body } = render(CrossfadeControle, { props: { desabilitado: true } });

    expect(body).toContain('disabled');
    expect(body).toContain('Indisponível no modo exclusivo (bit-perfect).');

    const { body: ligado } = render(CrossfadeControle);

    expect(ligado).not.toContain('disabled');
    expect(ligado).not.toContain('Indisponível no modo exclusivo (bit-perfect).');
  });

  it('lê o estado do core e grava cada mudança', () => {
    expect(fonte).toContain('playerCrossfadeGet()');
    expect(fonte).toContain('playerCrossfadeSet(');
    expect(fonte).toContain('crossfade.erro');
  });
});
