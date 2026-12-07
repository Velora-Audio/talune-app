const CHAVE_ARMAZEM = 'talune.barra-lateral-recolhida';
const CHAVE_SECOES = 'talune.barra-lateral-secoes';

export interface OrdemSecoes {
  pins: string[];
  ordem: string[];
  pastasAbertas: string[];
}

function armazem(): Storage | null {
  try {
    return (globalThis.localStorage as Storage | undefined) ?? null;
  } catch {
    return null;
  }
}

export function recolhidaGravada(): boolean {
  try {
    return armazem()?.getItem(CHAVE_ARMAZEM) === 'true';
  } catch {
    return false;
  }
}

export function gravarRecolhida(recolhida: boolean): void {
  try {
    armazem()?.setItem(CHAVE_ARMAZEM, recolhida ? 'true' : 'false');
  } catch {
    return;
  }
}

function chaveDaConta(conta: string): string {
  return `${CHAVE_SECOES}:${conta.trim() === '' ? 'visitante' : conta.trim()}`;
}

function listaValida(valor: unknown): string[] {
  if (!Array.isArray(valor)) return [];
  return valor.filter((item): item is string => typeof item === 'string' && item !== '');
}

export function lerOrdemSecoes(conta: string): OrdemSecoes {
  const vazia: OrdemSecoes = { pins: [], ordem: [], pastasAbertas: [] };
  try {
    const bruto = armazem()?.getItem(chaveDaConta(conta));
    if (!bruto) return vazia;
    const parsed: unknown = JSON.parse(bruto);
    if (typeof parsed !== 'object' || parsed === null) return vazia;
    const registro = parsed as Record<string, unknown>;
    return {
      pins: listaValida(registro.pins),
      ordem: listaValida(registro.ordem),
      pastasAbertas: listaValida(registro.pastasAbertas),
    };
  } catch {
    return vazia;
  }
}

export function gravarOrdemSecoes(conta: string, valor: OrdemSecoes): void {
  try {
    armazem()?.setItem(chaveDaConta(conta), JSON.stringify(valor));
  } catch {
    return;
  }
}

// Fixados primeiro (na ordem fixada), depois a ordem manual, depois o resto
// na ordem vinda do core. Ids mortos da ordem/pins são ignorados.
export function aplicarOrdemSecoes<T extends { id: string }>(
  itens: readonly T[],
  pins: readonly string[],
  ordem: readonly string[],
): T[] {
  const porId = new Map(itens.map((item) => [item.id, item]));
  const saida: T[] = [];
  const usados = new Set<string>();
  for (const id of pins) {
    const item = porId.get(id);
    if (item && !usados.has(id)) {
      saida.push(item);
      usados.add(id);
    }
  }
  for (const id of ordem) {
    const item = porId.get(id);
    if (item && !usados.has(id)) {
      saida.push(item);
      usados.add(id);
    }
  }
  for (const item of itens) {
    if (!usados.has(item.id)) saida.push(item);
  }
  return saida;
}

export function alternarPin(pins: readonly string[], id: string): string[] {
  return pins.includes(id) ? pins.filter((pin) => pin !== id) : [...pins, id];
}

export function moverNaOrdem(ordem: readonly string[], id: string, delta: -1 | 1): string[] {
  const atual = ordem.includes(id) ? [...ordem] : [...ordem, id];
  const indice = atual.indexOf(id);
  const alvo = indice + delta;
  if (alvo < 0 || alvo >= atual.length) return atual;
  const [removido] = atual.splice(indice, 1);
  atual.splice(alvo, 0, removido!);
  return atual;
}

export class BarraLateral {
  recolhida = $state(recolhidaGravada());
  pins = $state<string[]>([]);
  ordem = $state<string[]>([]);
  pastasAbertas = $state<string[]>([]);
  #conta = 'visitante';

  constructor() {
    const gravada = lerOrdemSecoes(this.#conta);
    this.pins = gravada.pins;
    this.ordem = gravada.ordem;
    this.pastasAbertas = gravada.pastasAbertas;
  }

  alternar(): void {
    this.recolhida = !this.recolhida;
    gravarRecolhida(this.recolhida);
  }

  definirConta(conta: string | null): void {
    this.#conta = conta?.trim() ? conta.trim() : 'visitante';
    const gravada = lerOrdemSecoes(this.#conta);
    this.pins = gravada.pins;
    this.ordem = gravada.ordem;
    this.pastasAbertas = gravada.pastasAbertas;
  }

  #persistir(): void {
    gravarOrdemSecoes(this.#conta, {
      pins: this.pins,
      ordem: this.ordem,
      pastasAbertas: this.pastasAbertas,
    });
  }

  alternarPin(id: string): void {
    this.pins = alternarPin(this.pins, id);
    this.#persistir();
  }

  moverSecao(id: string, delta: -1 | 1): void {
    this.ordem = moverNaOrdem(this.ordem, id, delta);
    this.#persistir();
  }

  alternarPasta(id: string): void {
    this.pastasAbertas = this.pastasAbertas.includes(id)
      ? this.pastasAbertas.filter((aberta) => aberta !== id)
      : [...this.pastasAbertas, id];
    this.#persistir();
  }
}

export const barraLateral = new BarraLateral();
