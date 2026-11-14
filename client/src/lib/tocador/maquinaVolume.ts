import { PIXELS_POR_PASSO_RODA } from './roda';
import type { Dicionario } from '../i18n/dicionario';
import { t } from '../i18n/dicionario';
import { ptBR } from '../i18n/pt-BR';

export const INTERVALO_ENVIO_VOLUME_MS = 75;
export const PASSO_VOLUME_TECLADO = 0.05;
export const PASSO_VOLUME_RODA = 0.05;
export const PASSO_VOLUME_PAGINA = 0.1;

export interface VolumeEstado {
  nivel: number;
  anteriorMudo: number | null;
  travado: boolean;
}

export interface VolumePendente {
  nivel: number;
  ultimoEnvioEm: number | null;
  pendente: number | null;
}

export type IconeVolume = 'mudo' | 'baixo' | 'alto' | 'travado';
export type TeclaVolume = 'ArrowUp' | 'ArrowDown' | 'PageUp' | 'PageDown' | 'Home' | 'End';

export function limitarVolume01(valor: number): number {
  if (!Number.isFinite(valor)) return 0;
  if (valor <= 0) return 0;
  if (valor >= 1) return 1;
  return valor;
}

export function deveEnviarVolumeAgora(ultimoEnvioEm: number | null, agoraMs: number): boolean {
  if (ultimoEnvioEm === null) return true;
  return agoraMs - ultimoEnvioEm >= INTERVALO_ENVIO_VOLUME_MS;
}

export function alternarMudo(estado: VolumeEstado): VolumeEstado {
  if (estado.travado) return estado;
  if (estado.nivel > 0) return { nivel: 0, anteriorMudo: estado.nivel, travado: false };
  return { nivel: estado.anteriorMudo ?? 1, anteriorMudo: null, travado: false };
}

export function nivelSobTrava(nivel: number, travado: boolean): number {
  if (travado) return 1;
  return limitarVolume01(nivel);
}

export function tipoIconeVolume(nivel: number, travado: boolean): IconeVolume {
  if (travado) return 'travado';
  if (!(nivel > 0)) return 'mudo';
  return nivel < 0.5 ? 'baixo' : 'alto';
}

export function dicaVolume(nivel: number, travado: boolean, dicio?: Dicionario | null): string {
  const base = dicio ?? ptBR;
  if (travado) return t(base, 'player.volume.travado-100');
  if (!(nivel > 0)) return t(base, 'player.volume.mudo');
  return t(base, 'player.volume.valor', { n: Math.round(limitarVolume01(nivel) * 100) });
}

export function nivelPorRoda(nivel: number, deltaY: number, travado: boolean): number {
  if (travado || !Number.isFinite(deltaY) || deltaY === 0) return nivel;
  return limitarVolume01(nivel - (deltaY / PIXELS_POR_PASSO_RODA) * PASSO_VOLUME_RODA);
}

export function nivelPorTecla(nivel: number, tecla: TeclaVolume, travado: boolean): number {
  if (travado) return nivel;
  switch (tecla) {
    case 'ArrowUp':
      return limitarVolume01(nivel + PASSO_VOLUME_TECLADO);
    case 'ArrowDown':
      return limitarVolume01(nivel - PASSO_VOLUME_TECLADO);
    case 'PageUp':
      return limitarVolume01(nivel + PASSO_VOLUME_PAGINA);
    case 'PageDown':
      return limitarVolume01(nivel - PASSO_VOLUME_PAGINA);
    case 'Home':
      return 0;
    case 'End':
      return 1;
    default:
      return nivel;
  }
}

export function motivoVolumeBloqueado(
  conhecido: boolean,
  travado: boolean,
  motivo?: string | null,
  dicio?: Dicionario | null,
): string | null {
  const base = dicio ?? ptBR;
  if (!conhecido) return t(base, 'player.volume.sem-engine');
  if (travado) {
    if (motivo === 'exclusive') return t(base, 'player.volume.modo-exclusivo');
    if (motivo === 'forced') return t(base, 'player.volume.fixo-engine');
    return t(base, 'player.volume.fixo-engine');
  }
  return null;
}
