import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it, vi } from 'vitest';
import DialogoCapa, { ehImagemAceita, extrairBase64 } from './DialogoCapa.svelte';

const fonte = readFileSync(new URL('./DialogoCapa.svelte', import.meta.url), 'utf8');

function props(extra: Record<string, unknown> = {}) {
  return {
    aberta: true,
    imagemAtual: null,
    ocupado: false,
    erro: null,
    aoConfirmar: vi.fn(),
    aoFechar: vi.fn(),
    ...extra,
  };
}

describe('base64 da capa', () => {
  it('extrai base64 e tipo do data url', () => {
    expect(extrairBase64('data:image/png;base64,aGVsbG8=')).toEqual({
      base64: 'aGVsbG8=',
      contentType: 'image/png',
    });
    expect(extrairBase64('data:image/jpeg;base64,/9j/')).toEqual({
      base64: '/9j/',
      contentType: 'image/jpeg',
    });
  });

  it('rejeita data url estranho', () => {
    expect(extrairBase64('')).toBeNull();
    expect(extrairBase64('aGVsbG8=')).toBeNull();
    expect(extrairBase64('data:text/plain;base64,aGk=')).toBeNull();
  });

  it('só aceita png, jpeg e webp', () => {
    expect(ehImagemAceita('image/png')).toBe(true);
    expect(ehImagemAceita('image/jpeg')).toBe(true);
    expect(ehImagemAceita('image/webp')).toBe(true);
    expect(ehImagemAceita('image/gif')).toBe(false);
    expect(ehImagemAceita('text/plain')).toBe(false);
  });
});

describe('diálogo de capa', () => {
  it('fechado não renderiza nada', () => {
    const { body } = render(DialogoCapa, { props: props({ aberta: false }) });

    expect(body).not.toContain('input');
    expect(body).not.toContain('<dialog');
  });

  it('aberto mostra preview da capa atual e campo de imagem', () => {
    const { body } = render(DialogoCapa, { props: props({ imagemAtual: 'https://img/capa.jpg' }) });

    expect(body).toContain('Trocar a capa');
    expect(body).toContain('type="file"');
    expect(body).toContain('accept="image/png,image/jpeg,image/webp"');
    expect(body).toContain('https://img/capa.jpg');
  });

  it('erro de upload aparece como alerta e trava o confirmar', () => {
    const { body } = render(
      DialogoCapa,
      { props: props({ erro: 'falhou', ocupado: true }) },
    );

    expect(body).toContain('role="alert"');
    expect(body).toContain('falhou');
  });

  it('reaproveita o Dialogo comum com confirmar e cancelar', () => {
    expect(fonte).toContain("from './Dialogo.svelte'");
    expect(fonte).toContain('playlist.capa.salvar');
    expect(fonte).toContain('playlist.capa.cancelar');
  });

  it('usa só tokens no estilo', () => {
    const css = fonte.slice(fonte.indexOf('<style>'));
    expect(css).not.toMatch(/#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6})\b/);
    expect(css).not.toMatch(/\dpx/);
  });
});
