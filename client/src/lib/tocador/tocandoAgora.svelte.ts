import type { FotoFaixa } from './Tocador.svelte';

export interface TocadorDaTela {
  faixaId: string;
  foto: FotoFaixa | null;
  tocando: boolean;
  embaralhado: boolean;
  repeat: string | null;
  qualidadeTier: string | null;
  exibicaoMs: number;
  duracaoMs: number;
  fracao: number;
  erro: string | null;
  alternarReproducao: () => Promise<void>;
  anterior: () => Promise<void>;
  proxima: () => Promise<void>;
  alternarEmbaralhamento: () => Promise<void>;
  alternarRepeticao: () => Promise<void>;
  pedirSeekVisual: (fracao: number) => void;
  confirmarSeek: (fracao: number) => void;
  cancelarSeek: () => void;
}

interface ElementoFocavel {
  isConnected: boolean;
  focus: () => void;
}

function focoAtual(): ElementoFocavel | null {
  const ativo: unknown = globalThis.document?.activeElement ?? null;
  if (ativo === null || typeof ativo !== 'object') return null;
  if (!('focus' in ativo) || typeof ativo.focus !== 'function') return null;
  return ativo as ElementoFocavel;
}

export class TocandoAgora {
  aberta = $state(false);
  #foco: ElementoFocavel | null = null;

  abrir(): void {
    if (this.aberta) return;
    this.#foco = focoAtual();
    this.aberta = true;
  }

  fechar(): void {
    if (!this.aberta) return;
    this.aberta = false;
    const alvo = this.#foco;
    this.#foco = null;
    if (alvo !== null && alvo.isConnected) alvo.focus();
  }

  alternar(): void {
    if (this.aberta) this.fechar();
    else this.abrir();
  }
}

export const tocandoAgora = new TocandoAgora();
