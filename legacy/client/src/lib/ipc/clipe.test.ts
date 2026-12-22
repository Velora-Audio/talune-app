import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { controlarClipe } from './clipe';

type Entrada = { isIntersecting: boolean };

class ObservadorFalso {
  static ativo: ObservadorFalso | null = null;
  desconectado = false;
  alvo: unknown = null;

  constructor(readonly aoMudar: (entradas: Entrada[]) => void) {
    ObservadorFalso.ativo = this;
  }

  observe(alvo: unknown): void {
    this.alvo = alvo;
  }

  disconnect(): void {
    this.desconectado = true;
  }

  emitir(naTela: boolean): void {
    this.aoMudar([{ isIntersecting: naTela }]);
  }
}

class DocumentoFalso {
  visibilityState: 'visible' | 'hidden' = 'visible';
  ouvintes = new Set<() => void>();

  addEventListener(tipo: string, ouvinte: () => void): void {
    if (tipo === 'visibilitychange') this.ouvintes.add(ouvinte);
  }

  removeEventListener(tipo: string, ouvinte: () => void): void {
    if (tipo === 'visibilitychange') this.ouvintes.delete(ouvinte);
  }

  mudar(estado: 'visible' | 'hidden'): void {
    this.visibilityState = estado;
    for (const ouvinte of [...this.ouvintes]) ouvinte();
  }
}

function criarVideo() {
  return {
    play: vi.fn(() => Promise.resolve()),
    pause: vi.fn(),
    load: vi.fn(),
    removeAttribute: vi.fn(),
  };
}

let documento: DocumentoFalso;

beforeEach(() => {
  documento = new DocumentoFalso();
  ObservadorFalso.ativo = null;
  vi.stubGlobal('IntersectionObserver', ObservadorFalso);
  vi.stubGlobal('document', documento);
});

afterEach(() => {
  vi.unstubAllGlobals();
});

function anexar(video: ReturnType<typeof criarVideo>): () => void {
  return controlarClipe(video as unknown as HTMLVideoElement) as () => void;
}

describe('controlarClipe', () => {
  it('observa o próprio vídeo e só toca quando ele está na tela e a aba visível', () => {
    const video = criarVideo();
    anexar(video);
    const observador = ObservadorFalso.ativo!;

    expect(observador.alvo).toBe(video);

    observador.emitir(true);
    expect(video.play).toHaveBeenCalledTimes(1);
    expect(video.pause).not.toHaveBeenCalled();
  });

  it('pausa quando sai da tela', () => {
    const video = criarVideo();
    anexar(video);
    const observador = ObservadorFalso.ativo!;

    observador.emitir(true);
    observador.emitir(false);

    expect(video.pause).toHaveBeenCalledTimes(1);
  });

  it('pausa com a aba oculta e volta a tocar quando ela reaparece', () => {
    const video = criarVideo();
    anexar(video);
    const observador = ObservadorFalso.ativo!;
    observador.emitir(true);
    video.play.mockClear();

    documento.mudar('hidden');
    expect(video.pause).toHaveBeenCalledTimes(1);

    documento.mudar('visible');
    expect(video.play).toHaveBeenCalledTimes(1);
  });

  it('não toca com a aba oculta mesmo na tela', () => {
    const video = criarVideo();
    documento.visibilityState = 'hidden';
    anexar(video);

    ObservadorFalso.ativo!.emitir(true);

    expect(video.play).not.toHaveBeenCalled();
    expect(video.pause).toHaveBeenCalled();
  });

  it('engole a recusa de autoplay do WebView sem erro', async () => {
    const video = criarVideo();
    video.play.mockImplementation(() => Promise.reject(new Error('recusado')));
    anexar(video);

    ObservadorFalso.ativo!.emitir(true);
    await Promise.resolve();

    expect(video.play).toHaveBeenCalled();
  });

  it('ao desmontar desconecta, solta o ouvinte e libera o decodificador', () => {
    const video = criarVideo();
    const limpar = anexar(video);
    const observador = ObservadorFalso.ativo!;

    limpar();

    expect(observador.desconectado).toBe(true);
    expect(documento.ouvintes.size).toBe(0);
    expect(video.pause).toHaveBeenCalled();
    expect(video.removeAttribute).toHaveBeenCalledWith('src');
    expect(video.load).toHaveBeenCalledTimes(1);
  });
});
