import type { PlaybackQuality, QualityOption } from '../ipc/types';
import type { Dicionario } from '../i18n/dicionario';
import { t } from '../i18n/dicionario';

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
  dicio?: Dicionario | null,
): readonly OpcaoQualidade[] {
  if (!qualidades || qualidades.length === 0) {
    if (dicio) return traduzirOpcoes(OPCOES_QUALIDADE, dicio);
    return OPCOES_QUALIDADE;
  }
  return qualidades
    .filter((q) => q.id in ROTULOS_QUALIDADE)
    .map((q) => traduzirOpcao(q.id, ROTULOS_QUALIDADE[q.id]?.tier ?? 'lossless', dicio));
}

function traduzirOpcao(
  valor: string,
  tier: TierQualidade,
  dicio?: Dicionario | null,
): OpcaoQualidade {
  const base = ROTULOS_QUALIDADE[valor];
  if (!base) {
    return { valor: valor as PlaybackQuality, rotulo: valor, descricao: tier, selo: tier, tier };
  }
  if (!dicio) return { valor: valor as PlaybackQuality, ...base };
  return {
    valor: valor as PlaybackQuality,
    rotulo: t(dicio, CHAVE_ROTULO[valor] ?? valor),
    descricao: CHAVE_DESCRICAO[valor] ? t(dicio, CHAVE_DESCRICAO[valor]!) : base.descricao,
    selo: base.selo,
    tier,
  };
}

function traduzirOpcoes(
  opcoes: readonly OpcaoQualidade[],
  dicio: Dicionario,
): readonly OpcaoQualidade[] {
  return opcoes.map((opcao) => traduzirOpcao(opcao.valor, opcao.tier, dicio));
}

const CHAVE_ROTULO: Record<string, string> = {
  LOW: 'player.qualidade.baixa',
  HIGH: 'player.qualidade.alta',
  LOSSLESS: 'player.qualidade.lossless',
  HI_RES_LOSSLESS: 'player.qualidade.maxima',
};

const CHAVE_DESCRICAO: Record<string, string> = {
  LOW: 'player.qualidade.desc.baixa',
  HIGH: 'player.qualidade.desc.alta',
  LOSSLESS: 'player.qualidade.desc.lossless',
  HI_RES_LOSSLESS: 'player.qualidade.desc.maxima',
};

export const OPCOES_QUALIDADE: readonly OpcaoQualidade[] = (
  ['LOW', 'HIGH', 'LOSSLESS', 'HI_RES_LOSSLESS'] as const
).map((valor) => ({ valor, ...ROTULOS_QUALIDADE[valor]! }));

export function tierConhecido(tier: string | null | undefined): TierQualidade | null {
  return TIERS_QUALIDADE.find((conhecido) => conhecido === tier) ?? null;
}
