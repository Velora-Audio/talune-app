import type { PlaybackQuality, QualityOption } from '../ipc/types';

export const TIERS_QUALIDADE = ['lossy', 'lossless', 'hi_res', 'hi_res_192'] as const;

export type TierQualidade = (typeof TIERS_QUALIDADE)[number];

export interface OpcaoQualidade {
  valor: PlaybackQuality;
  rotulo: string;
  descricao: string;
  selo: string;
  tier: TierQualidade;
}

export const ROTULOS_QUALIDADE: Record<
  string,
  { rotulo: string; descricao: string; selo: string; tier: TierQualidade }
> = {
  LOW: { rotulo: 'Baixa', descricao: 'AAC 96 kbps, menor consumo de dados', selo: 'AAC 96 kbps', tier: 'lossy' },
  HIGH: { rotulo: 'Alta', descricao: 'AAC 320 kbps', selo: 'AAC 320 kbps', tier: 'lossy' },
  LOSSLESS: { rotulo: 'Lossless', descricao: 'FLAC 16-bit 44.1 kHz', selo: '16-bit 44.1 kHz', tier: 'lossless' },
  HI_RES_LOSSLESS: { rotulo: 'Máxima', descricao: 'FLAC até 24-bit 192 kHz', selo: '24-bit 192 kHz', tier: 'hi_res_192' },
};

export function opcoesDeQualidade(
  qualidades?: readonly QualityOption[] | readonly { id: string; tier: string }[],
): readonly OpcaoQualidade[] {
  if (!qualidades || qualidades.length === 0) {
    return OPCOES_QUALIDADE;
  }
  return qualidades
    .filter((q) => q.id in ROTULOS_QUALIDADE)
    .map((q) => ({
      valor: q.id as PlaybackQuality,
      rotulo: ROTULOS_QUALIDADE[q.id]?.rotulo ?? q.id,
      descricao: ROTULOS_QUALIDADE[q.id]?.descricao ?? q.tier,
      selo: ROTULOS_QUALIDADE[q.id]?.selo ?? q.tier,
      tier: ROTULOS_QUALIDADE[q.id]?.tier ?? 'lossless',
    }));
}

export const OPCOES_QUALIDADE: readonly OpcaoQualidade[] = (
  ['LOW', 'HIGH', 'LOSSLESS', 'HI_RES_LOSSLESS'] as const
).map((valor) => ({ valor, ...ROTULOS_QUALIDADE[valor]! }));

export function tierConhecido(tier: string | null | undefined): TierQualidade | null {
  return TIERS_QUALIDADE.find((conhecido) => conhecido === tier) ?? null;
}
