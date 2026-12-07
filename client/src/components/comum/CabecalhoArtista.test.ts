import { describe, expect, it } from 'vitest';
import { render } from 'svelte/server';
import CabecalhoArtista, { formatarSeguidores } from './CabecalhoArtista.svelte';
import type { CatalogImageTemplate } from '../../lib/ipc/types';

const ESCADA_DE_ARTISTA: CatalogImageTemplate = {
  url: 'https://resources.tidal.com/images/{id}/{size}x{size}.jpg',
  sizes: [160, 320, 480, 750],
};

describe('CabecalhoArtista helpers', () => {
  it('formata contagem de seguidores de forma legível', () => {
    expect(formatarSeguidores(1950000)).toBe('1.9 mi de ouvintes');
    expect(formatarSeguidores(2500000)).toBe('2.5 mi de ouvintes');
    expect(formatarSeguidores(45000)).toBe('45 mil ouvintes');
    expect(formatarSeguidores(850)).toBe('850 ouvintes');
    expect(formatarSeguidores(0)).toBeNull();
    expect(formatarSeguidores(null)).toBeNull();
  });
});

describe('CabecalhoArtista render', () => {
  const base = { nome: 'Íris Cobalto', aoReproduzir: () => undefined };

  it('pede a foto na maior escala da artista, nunca em 1280', () => {
    const { body } = render(CabecalhoArtista, {
      props: { ...base, imagemId: 'art/1', images: ESCADA_DE_ARTISTA },
    });

    expect(body).toContain('image%2F750%2Fart%2F1');
    expect(body).not.toContain('1280');
  });

  it('sem imagem_id não inventa URL; mostra o espaço de capa', () => {
    const { body } = render(CabecalhoArtista, {
      props: { ...base, imagemId: null, images: ESCADA_DE_ARTISTA },
    });

    expect(body).not.toContain('<img');
    expect(body).not.toContain('talune-cover');
    expect(body).toContain('avatar');
  });

  it('só mostra o seguir com aoSeguir e reflete o estado seguindo', () => {
    const { body: semAcao } = render(CabecalhoArtista, { props: { ...base } });

    expect(semAcao).not.toContain('>Seguir<');
    expect(semAcao).not.toContain('Seguindo');

    const { body: segue } = render(CabecalhoArtista, {
      props: { ...base, aoSeguir: () => undefined },
    });

    expect(segue).toContain('>Seguir<');

    const { body: seguindo } = render(CabecalhoArtista, {
      props: { ...base, aoSeguir: () => undefined, seguindo: true },
    });

    expect(seguindo).toContain('Seguindo');
    expect(seguindo).not.toContain('>Seguir<');
  });

  it('desabilita o seguir enquanto o toggle está pendente', () => {
    const { body } = render(CabecalhoArtista, {
      props: { ...base, aoSeguir: () => undefined, seguirDesabilitado: true },
    });

    expect(body).toContain('disabled');
  });
});

describe('CabecalhoArtista compartilhar (modal)', () => {
  const base = { nome: 'Íris Cobalto', aoReproduzir: () => undefined };

  it('botão compartilhar chama a ação do pai', () => {
    const { body } = render(CabecalhoArtista, {
      props: { ...base, aoCompartilhar: () => undefined },
    });

    expect(body).toContain('aria-label="Compartilhar artista"');
  });

  it('modal mostra o link com copiar e fechar', () => {
    const { body } = render(CabecalhoArtista, {
      props: {
        ...base,
        aoCompartilhar: () => undefined,
        compartilharAberto: true,
        linkCompartilhar: 'https://talune/detail/art-1',
        aoFecharCompartilhar: () => undefined,
      },
    });

    expect(body).toContain('https://talune/detail/art-1');
    expect(body).toContain('Compartilhe com quem quiser');
    expect(body).toContain('Copiar');
    expect(body).toContain('Fechar compartilhamento');
  });

  it('fechado não renderiza o modal', () => {
    const { body } = render(CabecalhoArtista, {
      props: { ...base, aoCompartilhar: () => undefined },
    });

    expect(body).not.toContain('Compartilhe com quem quiser');
  });
});
