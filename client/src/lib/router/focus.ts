const KEY = 'data-focus-key';

let remembered: string | null = null;

function keyOf(target: EventTarget | null): string | null {
  if (!(target instanceof HTMLElement)) {
    return null;
  }

  const holder = target.closest<HTMLElement>(`[${KEY}]`);

  return holder?.getAttribute(KEY) ?? null;
}

export function rememberFocus(event: FocusEvent): void {
  const key = keyOf(event.target);

  if (key !== null) {
    remembered = key;
  }
}

export function restoreFocus(): void {
  if (remembered === null) {
    return;
  }

  const next = document.querySelector<HTMLElement>(`[${KEY}="${CSS.escape(remembered)}"]`);

  if (next === null) {
    return;
  }

  next.focus({ preventScroll: true });
}

export function resetFocusMemory(): void {
  remembered = null;
}
