const CAMPOS =
  'input, textarea, select, [contenteditable]:not([contenteditable="false"])';

const ROLES_COM_ESPACO_PROPRIO = new Set([
  'checkbox',
  'radio',
  'switch',
  'slider',
  'combobox',
  'listbox',
  'option',
  'tab',
  'menuitem',
  'menuitemcheckbox',
  'menuitemradio',
  'treeitem',
  'gridcell',
  'spinbutton',
  'textbox',
  'searchbox',
]);

const ZONA_LOCAL = '.reprodutor';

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
  if (closest(CAMPOS) !== null) return true;
  const comRole = closest('[role]');
  if (comRole !== null && typeof comRole.getAttribute === 'function') {
    const role = comRole.getAttribute('role')?.trim().toLowerCase() ?? '';
    if (ROLES_COM_ESPACO_PROPRIO.has(role)) return true;
  }
  return closest(ZONA_LOCAL) !== null;
}

export function deveAlternarComEspaco(evento: EventoEspaco): boolean {
  if (evento.key !== ' ') return false;
  if (evento.ctrlKey || evento.metaKey || evento.altKey || evento.shiftKey) return false;
  if (evento.repeat || evento.defaultPrevented) return false;
  return !alvoInterativo(evento.target);
}
