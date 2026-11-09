import { PIXELS_POR_PASSO_RODA } from './roda';

export const PASSO_TRILHO_TECLA = 0.05;
export const PASSO_TRILHO_PAGINA = 0.1;
export const PASSO_TRILHO_RODA = 0.01;

export type TeclaTrilho = 'ArrowUp' | 'ArrowDown' | 'PageUp' | 'PageDown' | 'Home' | 'End';

export function ehTeclaTrilho(tecla: string): tecla is TeclaTrilho {
  switch (tecla) {
    case 'ArrowUp':
    case 'ArrowDown':
    case 'PageUp':
    case 'PageDown':
    case 'Home':
    case 'End':
      return true;
    default:
      return false;
  }
}

export function limitarFracao(fracao: number): number {
  if (!Number.isFinite(fracao)) return 0;
  if (fracao <= 0) return 0;
  if (fracao >= 1) return 1;
  return fracao;
}

export function fracaoDeClienteX(largura: number, clientX: number): number {
  if (!(largura > 0) || !Number.isFinite(clientX)) return 0;
  return limitarFracao(clientX / largura);
}

export function fracaoDeClienteY(altura: number, deslocamentoY: number): number {
  if (!(altura > 0) || !Number.isFinite(altura) || !Number.isFinite(deslocamentoY)) return 0;
  return limitarFracao(1 - deslocamentoY / altura);
}

export function fracaoPorPasso(fracao: number, delta: number): number {
  const base = limitarFracao(fracao);
  if (!Number.isFinite(delta) || delta === 0) return base;
  return limitarFracao(base + delta);
}

export function fracaoPorRoda(fracao: number, deltaY: number, passo = PASSO_TRILHO_RODA): number {
  if (!Number.isFinite(deltaY) || deltaY === 0 || !(passo > 0)) return limitarFracao(fracao);
  return fracaoPorPasso(fracao, (-deltaY / PIXELS_POR_PASSO_RODA) * passo);
}

export function fracaoPorTecla(
  fracao: number,
  tecla: TeclaTrilho,
  passoTecla = PASSO_TRILHO_TECLA,
  passoPagina = PASSO_TRILHO_PAGINA,
): number {
  switch (tecla) {
    case 'ArrowUp':
      return fracaoPorPasso(fracao, passoTecla);
    case 'ArrowDown':
      return fracaoPorPasso(fracao, -passoTecla);
    case 'PageUp':
      return fracaoPorPasso(fracao, passoPagina);
    case 'PageDown':
      return fracaoPorPasso(fracao, -passoPagina);
    case 'Home':
      return 0;
    case 'End':
      return 1;
    default:
      return limitarFracao(fracao);
  }
}
