export const TRAVESSAO_TEMPO = '–';

export function formatarTempoMs(totalMs: number): string {
  if (!Number.isFinite(totalMs) || totalMs < 0) return TRAVESSAO_TEMPO;
  const segundos = Math.floor(totalMs / 1000);
  const restoSegundos = segundos % 60;
  const minutos = Math.floor(segundos / 60);
  if (minutos < 60) return `${minutos}:${String(restoSegundos).padStart(2, '0')}`;
  const horas = Math.floor(minutos / 60);
  const restoMinutos = minutos % 60;
  return `${horas}:${String(restoMinutos).padStart(2, '0')}:${String(restoSegundos).padStart(2, '0')}`;
}

export function duracaoISO(totalMs: number): string | null {
  if (!Number.isFinite(totalMs) || totalMs < 0) return null;
  const totalSegundos = Math.floor(totalMs / 1000);
  const segundos = totalSegundos % 60;
  const minutos = Math.floor(totalSegundos / 60) % 60;
  const horas = Math.floor(totalSegundos / 3600);
  if (horas > 0) return `PT${horas}H${minutos}M${segundos}S`;
  if (minutos > 0) return `PT${minutos}M${segundos}S`;
  return `PT${segundos}S`;
}
