import type { CatalogDetailItem, CatalogDetailSection } from './ipc/types';

export const SECAO_TOP_TRACKS = 'top_tracks';
export const SECAO_LANCAMENTO_RECENTE = 'latest_release';
export const SECOES_DISCOGRAFIA = ['albums', 'singles', 'compilations'] as const;

const TITULOS: Record<string, string> = {
  [SECAO_TOP_TRACKS]: 'Músicas mais populares',
  albums: 'Álbuns',
  singles: 'Singles e EPs',
  compilations: 'Coletâneas',
};

const ROTULOS: Record<string, [string, string]> = {
  [SECAO_TOP_TRACKS]: ['música', 'músicas'],
  albums: ['álbum', 'álbuns'],
  singles: ['single ou EP', 'singles e EPs'],
  compilations: ['coletânea', 'coletâneas'],
};

const MESES = [
  'janeiro',
  'fevereiro',
  'março',
  'abril',
  'maio',
  'junho',
  'julho',
  'agosto',
  'setembro',
  'outubro',
  'novembro',
  'dezembro',
];

interface DataIso {
  ano: number;
  mes: number;
  dia: number;
}

function lerData(iso: string | null | undefined): DataIso | null {
  if (typeof iso !== 'string') return null;
  const partes = /^(\d{4})-(\d{2})-(\d{2})/.exec(iso.trim());
  if (!partes) return null;
  const ano = Number(partes[1]);
  const mes = Number(partes[2]);
  const dia = Number(partes[3]);
  const data = new Date(Date.UTC(ano, mes - 1, dia));
  if (
    data.getUTCFullYear() !== ano ||
    data.getUTCMonth() !== mes - 1 ||
    data.getUTCDate() !== dia
  ) {
    return null;
  }
  return { ano, mes, dia };
}

export function tituloDaSecao(
  secao: string,
  tituloDoCore: string | null | undefined,
  artista: string,
): string {
  const base = TITULOS[secao] ?? tituloDoCore?.trim();
  return base ? `${base} de ${artista}` : artista;
}

export function rotuloDoTotal(secao: string, total: number | null | undefined): string | null {
  if (typeof total !== 'number' || !Number.isFinite(total) || total < 0) return null;
  const [um, muitos] = ROTULOS[secao] ?? ['item', 'itens'];
  return `${total} ${total === 1 ? um : muitos}`;
}

export function rotaDaSecao(artistaId: string, secao: string): string {
  return `#/artist/${artistaId}/${secao}`;
}

export function ehSecaoDeDiscografia(secao: string): boolean {
  return secao === SECAO_TOP_TRACKS || (SECOES_DISCOGRAFIA as readonly string[]).includes(secao);
}

export function mesclarItens(
  atuais: readonly CatalogDetailItem[],
  novos: readonly CatalogDetailItem[],
): CatalogDetailItem[] {
  const vistos = new Set<string>();
  const resultado: CatalogDetailItem[] = [];

  for (const item of [...atuais, ...novos]) {
    if (vistos.has(item.id)) continue;
    vistos.add(item.id);
    resultado.push(item);
  }

  return resultado;
}

export function lancamentoDoCore(
  secoes: readonly CatalogDetailSection[],
): CatalogDetailItem | null {
  const secao = secoes.find(
    (atual) => atual.id === SECAO_LANCAMENTO_RECENTE || atual.kind === SECAO_LANCAMENTO_RECENTE,
  );
  return secao?.items[0] ?? null;
}

export function anoDoLancamento(iso: string | null | undefined): string | null {
  const data = lerData(iso);
  return data ? String(data.ano) : null;
}

export function formatarDataLancamento(iso: string | null | undefined): string | null {
  const data = lerData(iso);
  if (!data) return null;
  return `${data.dia} de ${MESES[data.mes - 1]} de ${data.ano}`;
}
