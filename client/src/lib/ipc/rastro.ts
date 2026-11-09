export type TipoRastro = 'click' | 'nav' | 'error' | 'unhandledrejection' | 'invoke';
export type DetalheRastro = Record<string, string | number | boolean>;
export type EnviarRastro = (tipo: TipoRastro, detalhe: DetalheRastro) => Promise<void>;

type ValorBruto = string | number | boolean | null | undefined;

interface ElementoRastreavel {
  tagName: string;
  textContent: string | null;
  getAttribute: (nome: string) => string | null;
  closest?: (seletor: string) => ElementoRastreavel | null;
}

export const COMANDO_RASTRO = 'trace_ui';
const LIMITE_TEXTO = 60;
const MARCAS_SEGREDO = ['token', 'bearer', 'http', 'code='];
const SELETOR_INTERATIVO = 'button, a, input, select, textarea, label, [role], [data-focus-key]';

let enviar: EnviarRastro | null = null;

export function rastroAtivo(): boolean {
  return enviar !== null;
}

export function textoSeguro(texto: string | null | undefined): string | null {
  if (!texto) return null;
  const limpo = texto.replace(/\s+/g, ' ').trim();
  if (limpo === '') return null;
  const minusculo = limpo.toLowerCase();
  if (MARCAS_SEGREDO.some((marca) => minusculo.includes(marca))) return null;
  return limpo.slice(0, LIMITE_TEXTO);
}

export function detalheSeguro(bruto: Record<string, ValorBruto>): DetalheRastro {
  const saida: DetalheRastro = {};
  for (const [chave, valor] of Object.entries(bruto)) {
    if (typeof valor === 'string') {
      const texto = textoSeguro(valor);
      if (texto !== null) saida[chave] = texto;
    } else if (typeof valor === 'number' || typeof valor === 'boolean') {
      saida[chave] = valor;
    }
  }
  return saida;
}

export function descreverAlvo(alvo: EventTarget | null): DetalheRastro {
  if (!ehElemento(alvo)) return {};
  const elemento = alvo.closest?.(SELETOR_INTERATIVO) ?? alvo;
  return detalheSeguro({
    tag: elemento.tagName.toLowerCase(),
    role: elemento.getAttribute('role'),
    label: elemento.getAttribute('aria-label'),
    focus: elemento.getAttribute('data-focus-key'),
    text: elemento.textContent,
  });
}

export function registrarComando(comando: string, duracaoMs: number, erro: unknown): void {
  if (comando === COMANDO_RASTRO) return;
  const falha = erro === null ? null : camposDoErro(erro);
  registrar(
    'invoke',
    detalheSeguro({
      cmd: comando,
      ms: Math.round(duracaoMs),
      ok: falha === null,
      code: falha?.code,
      message: falha?.message,
    }),
  );
}

export function instalarRastro(janela: Window, enviarRastro: EnviarRastro): () => void {
  enviar = enviarRastro;
  const hash = () => janela.location.hash;
  const aoClicar = (evento: Event) =>
    registrar('click', { ...descreverAlvo(evento.target), ...detalheSeguro({ hash: hash() }) });
  const aoNavegar = () => registrar('nav', detalheSeguro({ hash: hash() }));
  const aoErro = (evento: Event) => {
    const erro = evento as ErrorEvent;
    registrar(
      'error',
      detalheSeguro({ message: erro.message, line: erro.lineno, col: erro.colno, hash: hash() }),
    );
  };
  const aoRejeitar = (evento: Event) => {
    const motivo = (evento as PromiseRejectionEvent).reason;
    registrar(
      'unhandledrejection',
      detalheSeguro({ message: camposDoErro(motivo).message, hash: hash() }),
    );
  };

  janela.addEventListener('click', aoClicar, { capture: true });
  janela.addEventListener('hashchange', aoNavegar);
  janela.addEventListener('error', aoErro);
  janela.addEventListener('unhandledrejection', aoRejeitar);
  aoNavegar();

  return () => {
    janela.removeEventListener('click', aoClicar, { capture: true });
    janela.removeEventListener('hashchange', aoNavegar);
    janela.removeEventListener('error', aoErro);
    janela.removeEventListener('unhandledrejection', aoRejeitar);
    if (enviar === enviarRastro) enviar = null;
  };
}

function registrar(tipo: TipoRastro, detalhe: DetalheRastro): void {
  const atual = enviar;
  if (atual === null) return;
  void atual(tipo, detalhe).catch(() => undefined);
}

function ehElemento(alvo: unknown): alvo is ElementoRastreavel {
  return (
    alvo !== null &&
    typeof alvo === 'object' &&
    'tagName' in alvo &&
    typeof alvo.tagName === 'string' &&
    'getAttribute' in alvo &&
    typeof alvo.getAttribute === 'function'
  );
}

function camposDoErro(erro: unknown): { code: string | null; message: string | null } {
  if (typeof erro === 'string') return { code: null, message: erro };
  if (erro === null || typeof erro !== 'object') return { code: null, message: null };
  const code = 'code' in erro && typeof erro.code === 'string' ? erro.code : null;
  const message = 'message' in erro && typeof erro.message === 'string' ? erro.message : null;
  return { code, message };
}
