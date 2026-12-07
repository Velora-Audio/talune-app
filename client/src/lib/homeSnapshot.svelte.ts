import { sessaoAuth } from './ipc/sessaoAuth.svelte';
import type { FeedHome } from './ipc/types';
import type { CatalogHomePage } from './ipc/types';

const PREFIXO = 'talune.home';

function armazem(): Storage | null {
  try {
    return globalThis.localStorage ?? null;
  } catch {
    return null;
  }
}

function contaAtual(): string {
  if (!sessaoAuth.logada) return 'visitante';
  return sessaoAuth.nome ?? 'conta';
}

interface DepsSnapshotHome {
  conta: () => string;
  ler: (chave: string) => string | null;
  gravar: (chave: string, valor: string) => void;
}

export function chaveDoSnapshot(conta: string, feed: FeedHome): string {
  return `${PREFIXO}.${conta}.${feed}`;
}

export class HomeSnapshot {
  pagina = $state.raw<CatalogHomePage | null>(null);

  constructor(private readonly deps: DepsSnapshotHome) {}

  restaurar(feed: FeedHome): void {
    const bruto = this.deps.ler(chaveDoSnapshot(this.deps.conta(), feed));
    if (!bruto) {
      this.pagina = null;
      return;
    }
    try {
      this.pagina = JSON.parse(bruto) as CatalogHomePage;
    } catch {
      this.pagina = null;
    }
  }

  salvar(feed: FeedHome, pagina: CatalogHomePage): void {
    this.pagina = pagina;
    try {
      this.deps.gravar(chaveDoSnapshot(this.deps.conta(), feed), JSON.stringify(pagina));
    } catch {
      return;
    }
  }
}

export const homeSnapshot = new HomeSnapshot({
  conta: contaAtual,
  ler: (chave) => {
    try {
      return armazem()?.getItem(chave) ?? null;
    } catch {
      return null;
    }
  },
  gravar: (chave, valor) => {
    try {
      armazem()?.setItem(chave, valor);
    } catch {
      return;
    }
  },
});
