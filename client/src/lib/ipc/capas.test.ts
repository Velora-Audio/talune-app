import { describe, expect, it } from 'vitest';
import { urlDaCapa } from './capas';
import type { CatalogImageTemplate } from './types';

function template(extra: Partial<CatalogImageTemplate> = {}): CatalogImageTemplate {
  return {
    url: 'https://images.example/{id}/{size}x{size}.jpg',
    sizes: [80, 160, 320, 640],
    ...extra,
  };
}

describe('urlDaCapa', () => {
  it('troca o id e o tamanho no template', () => {
    expect(urlDaCapa(template(), 'art/1', 160)).toBe('https://images.example/art/1/160x160.jpg');
  });

  it('troca todas as ocorrências do marcador de tamanho', () => {
    const url = urlDaCapa(template({ url: 'https://images.example/{id}-{size}-{size}.jpg' }), 'a', 80);

    expect(url).toBe('https://images.example/a-80-80.jpg');
  });

  it('escolhe o menor tamanho que cobre o pedido', () => {
    expect(urlDaCapa(template(), 'a', 300)).toBe('https://images.example/a/320x320.jpg');
  });

  it('aceita o tamanho exato', () => {
    expect(urlDaCapa(template(), 'a', 320)).toBe('https://images.example/a/320x320.jpg');
  });

  it('cai no maior tamanho quando o pedido passa da lista', () => {
    expect(urlDaCapa(template(), 'a', 4096)).toBe('https://images.example/a/640x640.jpg');
  });

  it('cai no menor tamanho quando o pedido é zero', () => {
    expect(urlDaCapa(template(), 'a', 0)).toBe('https://images.example/a/80x80.jpg');
  });

  it('ordena a lista sem mudar a ordem recebida', () => {
    const lista = [640, 80, 320, 160];
    const entrada = template({ sizes: lista });

    expect(urlDaCapa(entrada, 'a', 100)).toBe('https://images.example/a/160x160.jpg');
    expect(lista).toEqual([640, 80, 320, 160]);
  });

  it('devolve null sem template', () => {
    expect(urlDaCapa(null, 'art/1', 320)).toBeNull();
  });

  it('devolve null sem id de imagem', () => {
    expect(urlDaCapa(template(), null, 320)).toBeNull();
    expect(urlDaCapa(template(), '', 320)).toBeNull();
    expect(urlDaCapa(template(), '   ', 320)).toBeNull();
  });

  it('devolve null quando o template não tem o marcador de id', () => {
    expect(urlDaCapa(template({ url: 'https://images.example/{size}.jpg' }), 'art/1', 320)).toBeNull();
  });

  it('devolve null quando o template pede tamanho e a lista está vazia', () => {
    expect(urlDaCapa(template({ sizes: [] }), 'art/1', 320)).toBeNull();
  });

  it('devolve a URL sem tamanho quando o template não tem o marcador', () => {
    expect(urlDaCapa(template({ url: 'https://images.example/{id}.jpg' }), 'art/1', 320)).toBe(
      'https://images.example/art/1.jpg',
    );
  });

  it('recusa id que carrega outra URL', () => {
    expect(urlDaCapa(template(), 'https://atacante.example/x', 320)).toBeNull();
  });
});
