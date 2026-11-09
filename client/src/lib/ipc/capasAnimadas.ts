import { urlDoVideoDaCapa } from './capas';
import type { CoverQualityId } from './types';

export interface OpcaoQualidadeCapa {
  valor: CoverQualityId;
  rotulo: string;
  peso: string;
}

export const OPCOES_QUALIDADE_CAPA: readonly OpcaoQualidadeCapa[] = [
  { valor: 'economy', rotulo: 'Econômica', peso: '~240 KB' },
  { valor: 'standard', rotulo: 'Padrão', peso: '~540 KB' },
  { valor: 'high', rotulo: 'Alta', peso: '~700 KB' },
  { valor: 'maximum', rotulo: 'Máxima', peso: '~1,9 MB' },
];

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
