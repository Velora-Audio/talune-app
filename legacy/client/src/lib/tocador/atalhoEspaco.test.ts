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
  it('alterna no espaço com body em foco', () => {
    expect(deveAlternarComEspaco(evento())).toBe(true);
  });

  it('alterna com button de cartão ou link em foco', () => {
    expect(deveAlternarComEspaco(evento({ target: alvo({ button: {} }) }))).toBe(true);
    expect(deveAlternarComEspaco(evento({ target: alvo({ 'a[href]': {} }) }))).toBe(true);
  });

  it('alterna com role button ou link em foco', () => {
    expect(deveAlternarComEspaco(evento({ target: comRole('button') }))).toBe(true);
    expect(deveAlternarComEspaco(evento({ target: comRole('link') }))).toBe(true);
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

  it('não age em input, textarea, select ou contenteditable', () => {
    const campos = [
      'input',
      'textarea',
      'select',
      '[contenteditable]:not([contenteditable="false"])',
    ];

    for (const seletor of campos) {
      expect(deveAlternarComEspaco(evento({ target: alvo({ [seletor]: {} }) }))).toBe(false);
    }
  });

  it('não age quando o foco está em elemento contenteditable por propriedade', () => {
    expect(deveAlternarComEspaco(evento({ target: { isContentEditable: true } }))).toBe(false);
  });

  it('não age em role que já consome espaço', () => {
    const roles = [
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
    ];

    for (const role of roles) {
      expect(deveAlternarComEspaco(evento({ target: comRole(role) }))).toBe(false);
    }
  });

  it('não age quando o foco está em controle do próprio player', () => {
    expect(
      deveAlternarComEspaco(evento({ target: alvo({ button: {}, '.reprodutor': {} }) })),
    ).toBe(false);
  });

  it('age com o foco em botão de diálogo, para a tela cheia responder ao espaço', () => {
    expect(
      deveAlternarComEspaco(evento({ target: alvo({ button: {}, '[role="dialog"]': {} }) })),
    ).toBe(true);
  });

  it('age em role não interativo', () => {
    expect(deveAlternarComEspaco(evento({ target: comRole('article') }))).toBe(true);
    expect(deveAlternarComEspaco(evento({ target: comRole('group') }))).toBe(true);
  });
});
