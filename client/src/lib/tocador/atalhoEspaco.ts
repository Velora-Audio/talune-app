const EDITAVEIS =
  'input, textarea, select, button, a[href], summary, [contenteditable]:not([contenteditable="false"])';

const ROLES_INTERATIVOS = new Set([
  'button',
  'link',
  'checkbox',
  'radio',
  'switch',
  'tab',
  'menuitem',
  'menuitemcheckbox',
  'menuitemradio',
  'option',
  'slider',
  'spinbutton',
  'combobox',
  'textbox',
  'searchbox',
  'listbox',
  'gridcell',
  'treeitem',
]);

interface AlvoDeTecla {
  closest?: unknown;
  isContentEditable?: unknown;
  getAttribute?: unknown;
}

export interface EventoEspaco {
  key: string;
  ctrlKey?: boolean;
  metaKey?: boolean;
  altKey?: boolean;
  shiftKey?: boolean;
  repeat?: boolean;
  defaultPrevented?: boolean;
  target: EventTarget | null;
}

function alvoInterativo(alvo: EventTarget | null): boolean {
  if (alvo === null || typeof alvo !== 'object') return false;
  const elemento = alvo as AlvoDeTecla;
  if (elemento.isContentEditable === true) return true;
  if (typeof elemento.closest !== 'function') return false;
  const closest = elemento.closest as (seletor: string) => Element | null;
  if (closest(EDITAVEIS) !== null) return true;
  const comRole = closest('[role]');
  if (comRole === null || typeof comRole.getAttribute !== 'function') return false;
  const role = comRole.getAttribute('role')?.trim().toLowerCase() ?? '';
  return ROLES_INTERATIVOS.has(role);
}

export function deveAlternarComEspaco(evento: EventoEspaco): boolean {
  if (evento.key !== ' ') return false;
  if (evento.ctrlKey || evento.metaKey || evento.altKey || evento.shiftKey) return false;
  if (evento.repeat || evento.defaultPrevented) return false;
  return !alvoInterativo(evento.target);
}
