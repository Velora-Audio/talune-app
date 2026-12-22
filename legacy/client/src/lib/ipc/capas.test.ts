import { beforeEach, describe, expect, it, vi } from 'vitest';

const { convertFileSrc } = vi.hoisted(() => ({ convertFileSrc: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ convertFileSrc }));

import { ESQUEMA_DE_CAPAS, MOLDE_DE_CAPA_LOCAL, urlDaCapa, urlDoVideoDaCapa } from './capas';
import type { CatalogImageTemplate } from './types';

function template(extra: Partial<CatalogImageTemplate> = {}): CatalogImageTemplate {
  return {
    url: 'https://images.example/{id}/{size}x{size}.jpg',
    sizes: [80, 160, 320, 640],
    ...extra,
  };
}

function local(caminho: string): string {
  return `talune-cover://localhost/${encodeURIComponent(caminho)}`;
}

function comTauri(): void {
  convertFileSrc.mockImplementation((caminho: string, esquema: string) => {
    return `http://${esquema}.localhost/${encodeURIComponent(caminho)}`;
  });
}

beforeEach(() => {
  convertFileSrc.mockReset();
  convertFileSrc.mockImplementation(() => {
    throw new Error('sem tauri');
  });
});

describe('urlDaCapa', () => {
  it('monta a URL do esquema local com tamanho e id, sem host do TIDAL', () => {
    const url = urlDaCapa(template(), 'art/1', 160);

    expect(url).toBe(local('image/160/art/1'));
    expect(url).not.toContain('tidal');
    expect(url).not.toContain('images.example');
  });

  it('pede ao Tauri a origem do esquema quando ele existe', () => {
    comTauri();

    expect(urlDaCapa(template(), 'art/1', 160)).toBe(
      'http://talune-cover.localhost/image%2F160%2Fart%2F1',
    );
    expect(convertFileSrc).toHaveBeenCalledWith('image/160/art/1', ESQUEMA_DE_CAPAS);
  });

  it('nunca lê o campo url do molde', () => {
    const url = urlDaCapa(template({ url: 'https://atacante.example/{id}' }), 'art/1', 160);

    expect(url).not.toContain('atacante');
  });

  it('escolhe o menor tamanho que cobre o pedido', () => {
    expect(urlDaCapa(template(), 'a', 300)).toBe(local('image/320/a'));
  });

  it('aceita o tamanho exato', () => {
    expect(urlDaCapa(template(), 'a', 320)).toBe(local('image/320/a'));
  });

  it('cai no maior tamanho quando o pedido passa da lista', () => {
    expect(urlDaCapa(template(), 'a', 4096)).toBe(local('image/640/a'));
  });

  it('cai no menor tamanho quando o pedido é zero', () => {
    expect(urlDaCapa(template(), 'a', 0)).toBe(local('image/80/a'));
  });

  it('ordena a lista sem mudar a ordem recebida', () => {
    const lista = [640, 80, 320, 160];
    const entrada = template({ sizes: lista });

    expect(urlDaCapa(entrada, 'a', 100)).toBe(local('image/160/a'));
    expect(lista).toEqual([640, 80, 320, 160]);
  });

  it('devolve null sem template', () => {
    expect(urlDaCapa(null, 'art/1', 320)).toBeNull();
  });

  it('o molde local usa os tamanhos do esquema sem host externo', () => {
    expect(urlDaCapa(MOLDE_DE_CAPA_LOCAL, 'pl/1', 160)).toBe(local('image/160/pl/1'));
  });

  it('devolve null sem id de imagem', () => {
    expect(urlDaCapa(template(), null, 320)).toBeNull();
    expect(urlDaCapa(template(), '', 320)).toBeNull();
    expect(urlDaCapa(template(), '   ', 320)).toBeNull();
  });

  it('devolve null quando a lista de tamanhos está vazia', () => {
    expect(urlDaCapa(template({ sizes: [] }), 'art/1', 320)).toBeNull();
  });

  it('recusa id que carrega outra URL', () => {
    expect(urlDaCapa(template(), 'https://atacante.example/x', 320)).toBeNull();
    expect(urlDaCapa(template(), 'http://x', 320)).toBeNull();
  });

  it('carrega o ticket de mix no mesmo caminho, codificado em um segmento', () => {
    const url = urlDaCapa(template(), 't:00112233445566778899aabbccddeeff', 160);

    expect(url).toBe(local('image/160/t:00112233445566778899aabbccddeeff'));
    expect(url).toContain('%3A');
    expect(url).not.toContain('/t:');
  });
});

describe('urlDaCapa de mix com o molde local', () => {
  it('monta a URL do ticket sem depender do molde do catálogo', () => {
    expect(urlDaCapa(MOLDE_DE_CAPA_LOCAL, 't:00112233445566778899aabbccddeeff', 640)).toBe(
      local('image/640/t:00112233445566778899aabbccddeeff'),
    );
  });

  it('monta a URL do id público de mix sem depender do molde do catálogo', () => {
    expect(urlDaCapa(MOLDE_DE_CAPA_LOCAL, 'ab12/cd34/ef56', 640)).toBe(
      local('image/640/ab12/cd34/ef56'),
    );
  });
});

describe('urlDaCapa com id cru da biblioteca', () => {
  it('troca o traço do TIDAL pela barra do esquema local', () => {
    expect(urlDaCapa(template(), 'aa-bb-cc', 160)).toBe(local('image/160/aa/bb/cc'));
  });

  it('normaliza com o molde local da barra', () => {
    expect(urlDaCapa(MOLDE_DE_CAPA_LOCAL, 'pl-1', 160)).toBe(local('image/160/pl/1'));
  });

  it('mantém o ticket de mix sem trocar nada', () => {
    const ticket = 't:00112233445566778899aabbccddeeff';

    expect(urlDaCapa(template(), ticket, 160)).toBe(local(`image/160/${ticket}`));
  });

  it('recusa o id com traço que carrega outra URL', () => {
    expect(urlDaCapa(template(), 'https://atacante.example/a-b', 160)).toBeNull();
  });
});

describe('urlDoVideoDaCapa', () => {
  it('monta a URL local do vídeo só com o id', () => {
    expect(urlDoVideoDaCapa('aa/bb/cc')).toBe(local('video/aa/bb/cc'));
  });

  it('troca o traço do TIDAL pela barra do esquema local', () => {
    expect(urlDoVideoDaCapa('11-22-33-44-55')).toBe(local('video/11/22/33/44/55'));
  });

  it('pede ao Tauri a origem do esquema quando ele existe', () => {
    comTauri();

    expect(urlDoVideoDaCapa('aa/bb')).toBe('http://talune-cover.localhost/video%2Faa%2Fbb');
  });

  it('devolve null sem id ou com id que carrega URL', () => {
    expect(urlDoVideoDaCapa(null)).toBeNull();
    expect(urlDoVideoDaCapa(undefined)).toBeNull();
    expect(urlDoVideoDaCapa('')).toBeNull();
    expect(urlDoVideoDaCapa('  ')).toBeNull();
    expect(urlDoVideoDaCapa('https://resources.tidal.com/videos/a/640x640.mp4')).toBeNull();
  });
});
