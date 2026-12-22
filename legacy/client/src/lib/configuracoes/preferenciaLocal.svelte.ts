const LIGADO = 'ligado';
const DESLIGADO = 'desligado';

function armazem(): Storage | null {
  try {
    return globalThis.localStorage ?? null;
  } catch {
    return null;
  }
}

function gravado(chave: string, padrao: boolean): boolean {
  try {
    const valor = armazem()?.getItem(chave) ?? null;
    return valor === null ? padrao : valor === LIGADO;
  } catch {
    return padrao;
  }
}

export class PreferenciaLocal {
  readonly chave: string;
  ligado = $state<boolean>(true);

  constructor(chave: string, padrao: boolean) {
    this.chave = chave;
    this.ligado = gravado(chave, padrao);
  }

  definir(valor: boolean): void {
    this.ligado = valor;
    try {
      armazem()?.setItem(this.chave, valor ? LIGADO : DESLIGADO);
    } catch {
      return;
    }
  }
}

export const accentDoSistema = new PreferenciaLocal('talune.accent-do-sistema', true);

export const seloDeQualidade = new PreferenciaLocal('talune.selo-qualidade', true);
