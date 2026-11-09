import { urlDoVideoDaCapa } from './capas';

export interface EntradaDoClipe {
  videoCoverId: string | null | undefined;
  animadas: boolean | null;
  movimentoLivre: boolean;
}

export function urlDoClipe(entrada: EntradaDoClipe): string | null {
  if (entrada.animadas !== true || !entrada.movimentoLivre) {
    return null;
  }
  return urlDoVideoDaCapa(entrada.videoCoverId);
}

export function descreverErroDePreferencia(erro: unknown): string {
  if (typeof erro === 'object' && erro !== null) {
    const mensagem = (erro as { message?: unknown }).message;
    if (typeof mensagem === 'string' && mensagem.trim().length > 0) {
      return mensagem;
    }
  }
  return 'Não foi possível salvar a preferência de capa.';
}
