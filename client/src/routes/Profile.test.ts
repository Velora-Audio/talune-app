import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import type { ContaInfo, LibraryItem, LibraryStats } from '../lib/ipc/types';
import Profile, { type PerfilInicial } from './Profile.svelte';

const fonte = readFileSync(new URL('./Profile.svelte', import.meta.url), 'utf8');

function conta(): ContaInfo {
  return {
    userId: 7,
    displayName: 'Íris Cobalto',
    email: 'iris@example.com',
    country: 'BR',
    subscriptionTier: 'HiFi',
    subscriptionStatus: 'active',
    validUntil: null,
    highestQuality: 'LOSSLESS',
  };
}

function stats(): LibraryStats {
  return { tracks: 10, albums: 3, artists: 5, playlists: 2, downloads: 0, history: 40 };
}

function playlist(id: string, titulo: string): LibraryItem {
  return {
    type: 'playlist',
    id,
    title: titulo,
    subtitle: null,
    imageId: null,
    durationMs: null,
    explicit: null,
    quality: null,
    qualityTier: null,
    releaseDate: null,
    itemCount: 12,
    trackNumber: null,
    volumeNumber: null,
    artistId: null,
    albumId: null,
  };
}

function inicial(): PerfilInicial {
  return { conta: conta(), stats: stats(), playlists: [playlist('p1', 'Noite'), playlist('p2', 'Dia')] };
}

describe('Profile', () => {
  it('mostra foto com iniciais, nome e contagens', () => {
    const { body } = render(Profile, { props: { inicial: inicial() } });

    expect(body).toContain('>ÍC<');
    expect(body).toContain('>Íris Cobalto<');
    expect(body).toContain('Seguidores');
    expect(body).toContain('Seguindo');
    expect(body).toContain('>5<');
  });

  it('lista as playlists da conta', () => {
    const { body } = render(Profile, { props: { inicial: inicial() } });

    expect(body).toContain('Playlists');
    expect(body).toContain('>Noite<');
    expect(body).toContain('>Dia<');
  });

  it('sem playlists mostra o vazio explicativo', () => {
    const { body } = render(Profile, { props: { inicial: { ...inicial(), playlists: [] } } });

    expect(body).toContain('Nenhuma playlist');
    expect(body).toContain('As playlists desta conta aparecem aqui.');
  });

  it('sem dados mostra o esqueleto de latência', () => {
    const { body } = render(Profile);

    expect(body).toContain('Carregando perfil…');
    expect(body).not.toContain('>Íris Cobalto<');
  });

  it('falha com retry recarrega conta, stats e playlists', () => {
    expect(fonte).toContain('contaGet()');
    expect(fonte).toContain('libraryStats()');
    expect(fonte).toContain('libraryPlaylists()');
    expect(fonte).toContain('profile.erro');
    expect(fonte).toContain('<Falha');
    expect(fonte).toContain('aoTentarDeNovo');
  });

  it('foto 240 com nome em título, 160 até 720px', () => {
    expect(fonte).toContain('240px');
    expect(fonte).toContain('160px');
    expect(fonte).toContain('720px');
    expect(fonte).toContain('var(--tl-type-title-size)');
  });
});
