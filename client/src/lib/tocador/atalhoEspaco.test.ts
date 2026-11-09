import { describe, expect, it } from 'vitest';
import { deveAlternarComEspaco } from './atalhoEspaco';

function alvo(seletores: Record<string, unknown> = {}): EventTarget {
  return {
    closest: (seletor: string) => {
      for (const [chave, valor] of Object.entries(seletores)) {
        if (seletor.includes(chave)) return valor;
      }
      return null;
    },
  } as unknown as EventTarget;
}

function comRole(role: string): EventTarget {
  return alvo({ '[role]': { getAttribute: () => role } });
}

function evento(extra: Record<string, unknown> = {}) {
  return {
    key: ' ',
    target: alvo(),
    ...extra,
  };
}

describe('deveAlternarComEspaco', () => {
  it('alterna no espaço sem modificador fora de controle interativo', () => {
    expect(deveAlternarComEspaco(evento())).toBe(true);
  });

  it('ignora teclas que não são espaço', () => {
    expect(deveAlternarComEspaco(evento({ key: 'Enter' }))).toBe(false);
  });

  it('ignora espaço com modificador, repetição ou já tratado', () => {
    expect(deveAlternarComEspaco(evento({ ctrlKey: true }))).toBe(false);
    expect(deveAlternarComEspaco(evento({ metaKey: true }))).toBe(false);
    expect(deveAlternarComEspaco(evento({ altKey: true }))).toBe(false);
    expect(deveAlternarComEspaco(evento({ shiftKey: true }))).toBe(false);
    expect(deveAlternarComEspaco(evento({ repeat: true }))).toBe(false);
    expect(deveAlternarComEspaco(evento({ defaultPrevented: true }))).toBe(false);
  });

  it('não age em input, textarea, select, button, link, summary ou contenteditable', () => {
    const editaveis = [
      'input',
      'textarea',
      'select',
      'button',
      'a[href]',
      'summary',
      '[contenteditable]:not([contenteditable="false"])',
    ];

    for (const seletor of editaveis) {
      expect(deveAlternarComEspaco(evento({ target: alvo({ [seletor]: {} }) }))).toBe(false);
    }
  });

  it('não age quando o foco está em elemento contenteditable por propriedade', () => {
    expect(deveAlternarComEspaco(evento({ target: { isContentEditable: true } }))).toBe(false);
  });

  it('não age em role interativo que já consome espaço', () => {
    for (const role of ['button', 'link', 'switch', 'tab', 'menuitem', 'option', 'slider']) {
      expect(deveAlternarComEspaco(evento({ target: comRole(role) }))).toBe(false);
    }
  });

  it('age em role não interativo', () => {
    expect(deveAlternarComEspaco(evento({ target: comRole('article') }))).toBe(true);
    expect(deveAlternarComEspaco(evento({ target: comRole('group') }))).toBe(true);
  });
});
