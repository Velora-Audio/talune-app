import { sessaoAuth } from '../ipc/sessaoAuth.svelte';

// Ponto único das buscas recentes: lista dos últimos termos buscados,
// no máximo MAXIMO_BUSCAS_RECENTES, sem duplicados (o mais novo primeiro),
// persistida em localStorage numa chave por conta para não vazar termos
// entre contas. A conta é o nome da sessão (displayName); sem sessão a
// chave cai em `anonima`.
export const MAXIMO_BUSCAS_RECENTES = 12;

const CHAVE_BASE = 'talune.buscas-recentes';
const CONTA_ANONIMA = 'anonima';

export function chaveBuscasRecentes(conta: string | null | undefined): string {
  const id = (conta ?? '').trim() === '' ? CONTA_ANONIMA : (conta ?? '').trim();
  return `${CHAVE_BASE}:${id}`;
}

function armazem(): Storage | null {
  try {
    return globalThis.localStorage ?? null;
  } catch {
    return null;
  }
}

function lerGravados(chave: string): string[] {
  try {
    const cru = armazem()?.getItem(chave) ?? null;
    if (cru === null) return [];
    const lista: unknown = JSON.parse(cru);
    if (!Array.isArray(lista)) return [];
    return lista
      .filter((termo): termo is string => typeof termo === 'string' && termo.trim() !== '')
      .slice(0, MAXIMO_BUSCAS_RECENTES);
  } catch {
    return [];
  }
}

export class BuscasRecentes {
  termos = $state<string[]>([]);

  #chaveCarregada: string | null = null;

  chaveAtual(): string {
    return chaveBuscasRecentes(sessaoAuth.nome);
  }

  sincronizar(): void {
    const chave = this.chaveAtual();
    if (chave === this.#chaveCarregada) return;
    this.#chaveCarregada = chave;
    this.termos = lerGravados(chave);
  }

  registrar(termo: string): void {
    const limpo = termo.trim();
    if (limpo === '') return;
    this.sincronizar();
    this.termos = [limpo, ...this.termos.filter((atual) => atual !== limpo)].slice(
      0,
      MAXIMO_BUSCAS_RECENTES,
    );
    try {
      armazem()?.setItem(this.chaveAtual(), JSON.stringify(this.termos));
    } catch {
      return;
    }
  }

  limpar(): void {
    this.termos = [];
    this.#chaveCarregada = null;
    try {
      armazem()?.removeItem(this.chaveAtual());
    } catch {
      return;
    }
  }
}

export const buscasRecentes = new BuscasRecentes();
