export const CODIGO_ENGINE_INDISPONIVEL = 'engine_unavailable';

interface ErroDoContrato {
  code?: unknown;
  message?: unknown;
  retryable?: unknown;
}

function comoObjeto(erro: unknown): ErroDoContrato | null {
  return typeof erro === 'object' && erro !== null ? (erro as ErroDoContrato) : null;
}

export function mensagemDoErro(erro: unknown, padrao: string): string {
  if (codigoDoErro(erro) === 'unsupported_method') {
    return 'Este recurso precisa de um engine mais novo. Atualize o app e tente de novo.';
  }
  const objeto = comoObjeto(erro);
  if (objeto && typeof objeto.message === 'string' && objeto.message.trim().length > 0) {
    return objeto.message;
  }
  return padrao;
}

export function codigoDoErro(erro: unknown): string | null {
  const objeto = comoObjeto(erro);
  if (!objeto) return null;
  if (typeof objeto.code === 'string' && objeto.code.trim().length > 0) {
    return objeto.code;
  }
  if (typeof objeto.message === 'string') {
    const codigo = objeto.message.trim().split(':', 1)[0]?.trim() ?? '';
    return codigo === CODIGO_ENGINE_INDISPONIVEL ? codigo : null;
  }
  return null;
}

export function engineIndisponivel(erro: unknown, mensagem?: string | null): boolean {
  if (codigoDoErro(erro) === CODIGO_ENGINE_INDISPONIVEL) return true;
  const objeto = comoObjeto(erro);
  const texto =
    mensagem ?? (typeof objeto?.message === 'string' ? objeto.message : '');
  return texto.trim().startsWith(CODIGO_ENGINE_INDISPONIVEL);
}
