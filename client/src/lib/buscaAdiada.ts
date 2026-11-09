export const ATRASO_BUSCA_MS = 650;

export interface BuscaAdiada {
  agendar: (texto: string) => void;
  aplicarJa: (texto: string) => void;
  descarregar: () => void;
  cancelar: () => void;
}

export function criarBuscaAdiada(
  aplicar: (texto: string) => void,
  atrasoMs: number = ATRASO_BUSCA_MS,
): BuscaAdiada {
  let temporizador: ReturnType<typeof setTimeout> | null = null;
  let pendente: string | null = null;

  function cancelar(): void {
    if (temporizador !== null) clearTimeout(temporizador);
    temporizador = null;
    pendente = null;
  }

  function aplicarJa(texto: string): void {
    cancelar();
    aplicar(texto);
  }

  function agendar(texto: string): void {
    if (temporizador !== null) clearTimeout(temporizador);
    pendente = texto;
    temporizador = setTimeout(() => {
      aplicarJa(texto);
    }, atrasoMs);
  }

  function descarregar(): void {
    if (pendente !== null) aplicarJa(pendente);
  }

  return { agendar, aplicarJa, descarregar, cancelar };
}
