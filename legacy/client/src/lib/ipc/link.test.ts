import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { LINK_EVENT, READY_EVENT } from './types';

const app = readFileSync(new URL('../../App.svelte', import.meta.url), 'utf8');
const comandos = readFileSync(new URL('./commands.ts', import.meta.url), 'utf8');
const detalhe = readFileSync(new URL('../../routes/Detail.svelte', import.meta.url), 'utf8');
const rust = readFileSync(new URL('../../../src-tauri/src/lib.rs', import.meta.url), 'utf8');

describe('deep link tidal://', () => {
  it('usa os mesmos nomes de evento no frontend e no Rust', () => {
    expect(LINK_EVENT).toBe('talune://link');
    expect(READY_EVENT).toBe('talune://pronto');
    expect(rust).toContain(`const EVENTO_LINK: &str = "${LINK_EVENT}"`);
    expect(rust).toContain(`const EVENTO_PRONTO: &str = "${READY_EVENT}"`);
  });

  it('assina o link antes de avisar que está pronto', () => {
    expect(comandos).toContain('listen<string>(LINK_EVENT');
    expect(comandos).toContain('emit(READY_EVENT)');
    expect(app.indexOf('onLink(')).toBeGreaterThan(-1);
    expect(app.indexOf('return avisarPronto()')).toBeGreaterThan(app.indexOf('parar = desinscrever'));
  });

  it('só navega para rotas de detalhe e usa o caminho do menu', () => {
    expect(app).toContain("if (rota.startsWith('/detail/')) pedirNavegacao(rota);");
  });

  it('o detalhe mostra o tipo recebido pela query', () => {
    expect(detalhe).toContain("get('tipo')");
    expect(detalhe).toContain('detalhe.tipo-recebido');
  });
});
