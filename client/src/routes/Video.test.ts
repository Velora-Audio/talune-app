import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import type { CatalogAlbumCredits, VideoResultado } from '../lib/ipc/types';
import Video, { type VideoInicial } from './Video.svelte';

const fonte = readFileSync(new URL('./Video.svelte', import.meta.url), 'utf8');

function video(): VideoResultado {
  return { mime: 'video/mp4', dataBase64: 'aGk=' };
}

function credits(): CatalogAlbumCredits {
  return {
    review: null,
    roles: [
      {
        role: 'Director',
        contributors: [{ name: 'Marina Sala', artistId: null }],
      },
    ],
  };
}

function inicial(): VideoInicial {
  return { video: video(), credits: credits() };
}

function tela(parcial: Record<string, unknown> = {}) {
  return render(Video, { props: { params: { id: 'vid-9' }, ...parcial } });
}

describe('Video', () => {
  it('toca o mp4 do core num quadro 16:9 com teto e contain', () => {
    const { body } = tela({ inicial: inicial() });

    expect(body).toContain('<video');
    expect(body).toContain('src="data:video/mp4;base64,aGk="');
    expect(body).toContain('controls');
    expect(fonte).toContain('aspect-ratio: 16 / 9');
    expect(fonte).toContain('object-fit: contain');
    expect(fonte).toContain('max-block-size');
  });

  it('a espera usa o mesmo quadro e o fechar fica à direita', () => {
    const espera = tela().body;
    const { body } = tela({ inicial: inicial() });

    expect(espera).toContain('Carregando vídeo…');
    expect(espera).toContain('class="quadro');
    expect(body).toContain('class="quadro');
    expect(body).toContain('aria-label="Fechar vídeo"');
    expect(fonte).toContain('history.back()');
  });

  it('abas Credits/Similar com seleção única e similares vazios', () => {
    const { body } = tela({ inicial: inicial() });

    expect(body).toContain('role="tablist"');
    expect(body).toContain('role="tab"');
    expect(body).toContain('Créditos');
    expect(body).toContain('Similares');
    expect(body.match(/aria-selected="true"/g)).toHaveLength(1);
    expect(body).toContain('Director');
    expect(body).toContain('Marina Sala');
    expect(fonte).toContain('video.similar-vazio');
  });

  it('falha com retry pede o vídeo e os créditos ao core', () => {
    expect(fonte).toContain('videoGet(');
    expect(fonte).toContain('catalogAlbumCredits(');
    expect(fonte).toContain('video.erro');
    expect(fonte).toContain('<Falha');
    expect(fonte).toContain('aoTentarDeNovo');
    expect(fonte).toContain('<Vazio');
  });
});
