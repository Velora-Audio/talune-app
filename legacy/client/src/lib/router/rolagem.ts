export function rolarAoTopoSeMudouRota(
  anterior: string,
  atual: string,
  digitandoBusca: boolean = false,
): boolean {
  return anterior !== atual && !digitandoBusca;
}
