import type {
  PlaybackQuality,
  QueueSource,
  QueueStatus,
  QueueView,
  TrackRef,
} from '../types';
import { ALBUNS_POR_ID, FAIXAS, FAIXAS_POR_ID, IMAGENS } from './dados';

interface QualidadeDaFila {
  label: string;
  tier: string;
}

const QUALIDADES: Record<PlaybackQuality, QualidadeDaFila> = {
  LOW: { label: 'AAC 96 kbps', tier: 'lossy' },
  HIGH: { label: 'AAC 320 kbps', tier: 'lossy' },
  LOSSLESS: { label: '16-bit 44.1 kHz', tier: 'lossless' },
  HI_RES_LOSSLESS: { label: '24-bit 192 kHz', tier: 'hi_res_192' },
};

const REPETICOES = ['Off', 'All', 'One'] as const;

const DISPOSITIVO = 'navegador';

interface EstadoDaFila {
  faixas: string[];
  indice: number;
  tocando: boolean;
  posicaoMs: number;
  volume: number;
  volumeForcado: boolean;
  mudo: boolean;
  repeticao: string;
  qualidade: PlaybackQuality;
  embaralhada: boolean;
  modo: 'shared' | 'exclusive';
  dispositivo: string;
  origem: QueueSource | null;
}

export const filaSimulada: EstadoDaFila = {
  faixas: FAIXAS.map((faixa) => faixa.trackId),
  indice: 0,
  tocando: false,
  posicaoMs: 0,
  volume: 0.8,
  volumeForcado: false,
  mudo: false,
  repeticao: 'Off',
  qualidade: 'LOSSLESS',
  embaralhada: false,
  modo: 'shared',
  dispositivo: DISPOSITIVO,
  origem: null,
};

function dentroDoIntervalo(valor: number, total: number): number {
  if (total === 0) return 0;
  return Math.min(Math.max(Math.trunc(valor), 0), total - 1);
}

function limitarVolume(valor: number): number {
  if (!Number.isFinite(valor)) return filaSimulada.volume;
  return Math.min(Math.max(valor, 0), 1);
}

function faixaAtual(): string {
  return filaSimulada.faixas[filaSimulada.indice] ?? '';
}

export function statusDaFila(): QueueStatus {
  const trackId = faixaAtual();
  const faixa = FAIXAS_POR_ID.get(trackId) ?? null;
  const duracaoMs = faixa?.durationMs ?? 0;
  const posicaoMs = duracaoMs > 0 ? Math.min(filaSimulada.posicaoMs, duracaoMs) : 0;
  const qualidade = QUALIDADES[filaSimulada.qualidade];

  return {
    trackId,
    positionMs: posicaoMs,
    durationMs: duracaoMs,
    isPlaying: filaSimulada.tocando && faixa !== null,
    volume: filaSimulada.volume,
    volumeForced: filaSimulada.volumeForcado,
    muted: filaSimulada.mudo,
    qualityRequested: filaSimulada.qualidade,
    volumeLocked: filaSimulada.volumeForcado,
    volumeLockReason: filaSimulada.volumeForcado ? 'forced' : null,
    repeat: filaSimulada.repeticao,
    qualityLabel: qualidade.label,
    qualityTier: qualidade.tier,
    mode: filaSimulada.modo,
    deviceId: filaSimulada.dispositivo,
    fallback: null,
    source: filaSimulada.origem,
    error: null,
    buffering: null,
  };
}

export function vistaDaFila(): QueueView {
  const origem = filaSimulada.origem;

  return {
    trackIds: [...filaSimulada.faixas],
    index: filaSimulada.indice,
    shuffled: filaSimulada.embaralhada,
    source: origem,
    sourceTitle: origem?.title ?? null,
    sourceKind: origem?.kind ?? null,
    sourceItemType: origem?.itemType ?? null,
    sourceItemId: origem?.itemId ?? null,
  };
}

export function faixaDaFila(trackId: string): TrackRef {
  const faixa = FAIXAS_POR_ID.get(trackId) ?? null;
  const album = faixa?.albumId ? ALBUNS_POR_ID.get(faixa.albumId) : undefined;

  return {
    trackId,
    title: faixa?.title ?? null,
    artist: faixa?.artistName ?? null,
    album: album?.title ?? null,
    artistId: faixa?.artistId ?? null,
    albumId: faixa?.albumId ?? null,
    artists: [],
    imageId: faixa?.imageId ?? null,
    images: IMAGENS,
    durationMs: faixa?.durationMs ?? null,
    qualities: ['LOW', 'HIGH', 'LOSSLESS', 'HI_RES_LOSSLESS'],
  };
}

export function tocar(trackId: string | null): QueueStatus {
  if (trackId !== null && trackId.trim() !== '') {
    const alvo = trackId.trim();
    const existente = filaSimulada.faixas.indexOf(alvo);

    if (existente >= 0) {
      if (filaSimulada.indice !== existente) filaSimulada.posicaoMs = 0;
      filaSimulada.indice = existente;
    } else {
      filaSimulada.faixas.push(alvo);
      filaSimulada.indice = filaSimulada.faixas.length - 1;
      filaSimulada.posicaoMs = 0;
    }
  }

  filaSimulada.tocando = filaSimulada.faixas.length > 0;
  return statusDaFila();
}

export function definirFila(
  trackIds: string[],
  indice: number,
  origem: QueueSource | null,
): QueueStatus {
  const anterior = faixaAtual();
  filaSimulada.faixas = [...trackIds];
  filaSimulada.indice = dentroDoIntervalo(indice, filaSimulada.faixas.length);
  if (faixaAtual() !== anterior) filaSimulada.posicaoMs = 0;
  filaSimulada.origem = origem;
  if (filaSimulada.faixas.length === 0) filaSimulada.tocando = false;
  return statusDaFila();
}

export function tocarLista(
  trackIds: string[],
  indice: number,
  origem: QueueSource | null,
): QueueStatus {
  definirFila(trackIds, indice, origem);
  filaSimulada.posicaoMs = 0;
  filaSimulada.tocando = filaSimulada.faixas.length > 0;
  return statusDaFila();
}

export function tocarEmbaralhado(
  trackIds: string[],
  origem: QueueSource | null,
): QueueStatus {
  definirFila(trackIds, 0, origem);
  filaSimulada.posicaoMs = 0;
  filaSimulada.embaralhada = true;
  filaSimulada.tocando = filaSimulada.faixas.length > 0;
  return statusDaFila();
}

export function tocarEscopo(escopo: { kind?: unknown; container?: unknown }): QueueStatus {
  const kind = typeof escopo?.kind === 'string' ? escopo.kind : '';
  const container = typeof escopo?.container === 'number' ? String(escopo.container) : null;
  filaSimulada.embaralhada = true;
  filaSimulada.posicaoMs = 0;
  filaSimulada.tocando = filaSimulada.faixas.length > 0;
  filaSimulada.origem = {
    kind: kind === 'artists' ? 'artist' : 'library',
    title: '',
    itemType: kind === 'artists' ? 'artist' : null,
    itemId: container,
  };
  return statusDaFila();
}

export function pausar(): QueueStatus {
  filaSimulada.tocando = false;
  return statusDaFila();
}

export function proxima(): QueueStatus {
  if (filaSimulada.faixas.length === 0) return statusDaFila();
  filaSimulada.indice = (filaSimulada.indice + 1) % filaSimulada.faixas.length;
  filaSimulada.posicaoMs = 0;
  return statusDaFila();
}

export function anterior(): QueueStatus {
  if (filaSimulada.faixas.length === 0) return statusDaFila();

  if (filaSimulada.posicaoMs > 3_000) {
    filaSimulada.posicaoMs = 0;
    return statusDaFila();
  }

  const total = filaSimulada.faixas.length;
  filaSimulada.indice = (filaSimulada.indice - 1 + total) % total;
  filaSimulada.posicaoMs = 0;
  return statusDaFila();
}

export function parar(): QueueStatus {
  filaSimulada.tocando = false;
  filaSimulada.posicaoMs = 0;
  return statusDaFila();
}

export function buscar(segundos: number): QueueStatus {
  filaSimulada.posicaoMs = Number.isFinite(segundos) ? Math.max(0, Math.round(segundos * 1000)) : 0;
  return statusDaFila();
}

export function ajustarVolume(volume: number, forcado: boolean): QueueStatus {
  filaSimulada.volume = limitarVolume(volume);
  filaSimulada.volumeForcado = forcado;
  return statusDaFila();
}

export function definirMudo(mudo: boolean): QueueStatus {
  filaSimulada.mudo = mudo;
  return statusDaFila();
}

export function embaralhar(): QueueStatus {
  filaSimulada.embaralhada = true;
  return statusDaFila();
}

export function desembaralhar(): QueueStatus {
  filaSimulada.embaralhada = false;
  return statusDaFila();
}

export function definirRepeticao(modo: string): QueueStatus {
  if (REPETICOES.some((aceito) => aceito === modo)) filaSimulada.repeticao = modo;
  return statusDaFila();
}

export function definirQualidade(qualidade: string): QueueStatus {
  if (qualidade in QUALIDADES) filaSimulada.qualidade = qualidade as PlaybackQuality;
  return statusDaFila();
}

export function definirExclusivo(ativo: boolean): QueueStatus {
  filaSimulada.modo = ativo ? 'exclusive' : 'shared';
  return statusDaFila();
}

export function selecionarDispositivo(id: string): QueueStatus {
  filaSimulada.dispositivo = id.trim() === '' ? DISPOSITIVO : id.trim();
  return statusDaFila();
}
