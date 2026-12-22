import { beforeEach, describe, expect, it } from 'vitest';
import { falhaDeCapa, MARCA_DE_FALHA } from './capaFalha';
import { recargaDeCapas } from './recargaDeCapas.svelte';

class ImagemFalsa {
  atributos = new Map<string, string>();
  ouvintes = new Map<string, Set<() => void>>();

  setAttribute(nome: string, valor: string): void {
    this.atributos.set(nome, valor);
  }

  removeAttribute(nome: string): void {
    this.atributos.delete(nome);
  }

  addEventListener(tipo: string, ouvinte: () => void): void {
    this.ouvintes.set(tipo, (this.ouvintes.get(tipo) ?? new Set()).add(ouvinte));
  }

  removeEventListener(tipo: string, ouvinte: () => void): void {
    this.ouvintes.get(tipo)?.delete(ouvinte);
  }

  falhar(): void {
    for (const ouvinte of this.ouvintes.get('error') ?? []) ouvinte();
  }
}

function anexar(imagem: ImagemFalsa, url: string | null = 'talune-cover://localhost/x'): () => void {
  const limpar = falhaDeCapa(url)(imagem as unknown as HTMLImageElement);
  return limpar as () => void;
}

beforeEach(() => {
  recargaDeCapas.rearmar();
});

describe('recargaDeCapas', () => {
  it('pede a recarga da página uma única vez até alguém rearmar', () => {
    const inicio = recargaDeCapas.geracao;

    recargaDeCapas.pedir();
    recargaDeCapas.pedir();
    recargaDeCapas.pedir();

    expect(recargaDeCapas.geracao).toBe(inicio + 1);

    recargaDeCapas.rearmar();
    recargaDeCapas.pedir();

    expect(recargaDeCapas.geracao).toBe(inicio + 2);
  });

  it('rearmar sozinho não dispara recarga', () => {
    const inicio = recargaDeCapas.geracao;

    recargaDeCapas.rearmar();
    recargaDeCapas.rearmar();

    expect(recargaDeCapas.geracao).toBe(inicio);
  });
});

describe('falhaDeCapa', () => {
  it('marca a imagem que falhou e pede a recarga uma vez, sem laço', () => {
    const inicio = recargaDeCapas.geracao;
    const primeira = new ImagemFalsa();
    const segunda = new ImagemFalsa();
    anexar(primeira);
    anexar(segunda);

    primeira.falhar();
    segunda.falhar();
    primeira.falhar();

    expect(primeira.atributos.has(MARCA_DE_FALHA)).toBe(true);
    expect(segunda.atributos.has(MARCA_DE_FALHA)).toBe(true);
    expect(recargaDeCapas.geracao).toBe(inicio + 1);
  });

  it('limpa a marca quando o anexo roda de novo com outra URL', () => {
    const imagem = new ImagemFalsa();
    const limpar = anexar(imagem, 'talune-cover://localhost/a');
    imagem.falhar();
    expect(imagem.atributos.has(MARCA_DE_FALHA)).toBe(true);

    limpar();
    anexar(imagem, 'talune-cover://localhost/b');

    expect(imagem.atributos.has(MARCA_DE_FALHA)).toBe(false);
  });

  it('solta o ouvinte ao desmontar', () => {
    const inicio = recargaDeCapas.geracao;
    const imagem = new ImagemFalsa();
    const limpar = anexar(imagem);

    limpar();
    imagem.falhar();

    expect(imagem.atributos.has(MARCA_DE_FALHA)).toBe(false);
    expect(recargaDeCapas.geracao).toBe(inicio);
  });
});
