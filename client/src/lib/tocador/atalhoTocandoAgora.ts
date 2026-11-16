const CAMPOS_DE_TEXTO =
  'input, textarea, select, [contenteditable]:not([contenteditable="false"])';

interface AlvoDeTecla {
  closest?: unknown;
  isContentEditable?: unknown;
}

export interface EventoTeclaL {
  key: string;
  ctrlKey?: boolean;
  metaKey?: boolean;
  altKey?: boolean;
  shiftKey?: boolean;
  repeat?: boolean;
  defaultPrevented?: boolean;
  target: EventTarget | null;
}

function campoDeTexto(alvo: EventTarget | null): boolean {
  if (alvo === null || typeof alvo !== 'object') return false;
  const elemento = alvo as AlvoDeTecla;
  if (elemento.isContentEditable === true) return true;
  if (typeof elemento.closest !== 'function') return false;
  const closest = elemento.closest as (seletor: string) => Element | null;
  return closest(CAMPOS_DE_TEXTO) !== null;
}

export function deveAlternarTocandoAgora(evento: EventoTeclaL): boolean {
  if (evento.key.toLowerCase() !== 'l') return false;
  if (evento.ctrlKey || evento.metaKey || evento.altKey || evento.shiftKey) return false;
  if (evento.repeat || evento.defaultPrevented) return false;
  return !campoDeTexto(evento.target);
}
