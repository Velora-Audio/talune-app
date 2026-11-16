import type { FotoFaixa } from './Tocador.svelte';

export interface LinkDaFaixa {
  nome: string;
  destino: string;
}

function rotaDoDetalhe(id: string, tipo: string): string {
  return `#/detail/${encodeURIComponent(id)}?tipo=${tipo}`;
}

export function destinoDaFaixa(foto: FotoFaixa | null, trackId: string): string | null {
  if (foto === null || trackId === '' || !foto.albumId) return null;
  return `${rotaDoDetalhe(foto.albumId, 'album')}&faixa=${encodeURIComponent(trackId)}`;
}

export function destinoDoAlbum(foto: FotoFaixa | null): string | null {
  if (!foto?.albumId) return null;
  return rotaDoDetalhe(foto.albumId, 'album');
}

export function artistasDaFaixa(foto: FotoFaixa | null): LinkDaFaixa[] {
  if (foto === null) return [];
  const lista = foto.artistas ?? [];
  const base =
    lista.length > 0
      ? lista
      : foto.artista && foto.artistaId
        ? [{ id: foto.artistaId, name: foto.artista }]
        : [];
  return base.map((artista) => ({
    nome: artista.name,
    destino: rotaDoDetalhe(artista.id, 'artist'),
  }));
}
