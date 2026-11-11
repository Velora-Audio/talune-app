export interface EventoAtalhoFila {
  key: string;
  ctrlKey?: boolean;
  metaKey?: boolean;
  altKey?: boolean;
  shiftKey?: boolean;
  repeat?: boolean;
  defaultPrevented?: boolean;
}

export function deveAlternarFila(evento: EventoAtalhoFila): boolean {
  if (evento.defaultPrevented || evento.repeat) return false;
  if (evento.altKey) return false;
  if (!evento.shiftKey) return false;
  if (!evento.ctrlKey && !evento.metaKey) return false;
  return evento.key.toLowerCase() === 'f';
}
