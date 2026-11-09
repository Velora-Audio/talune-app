export const SELETOR_FOCAVEL =
  'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

export function proximoIndiceFoco(
  total: number,
  atual: number,
  recuo: boolean,
): number | null {
  if (total <= 0) return null;
  if (recuo) return atual <= 0 ? total - 1 : atual - 1;
  return atual < 0 || atual >= total - 1 ? 0 : atual + 1;
}
