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

  it('só navega para rotas de detalhe e de busca vindas do link', () => {
    expect(app).toContain("rota.startsWith('/detail/')");
    expect(app).toContain("rota.startsWith('/search')");
    expect(app).toContain('pedirNavegacao(rota)');
  });

  it('o shell mapeia o browse do tidal para detalhe ou busca', () => {
    const links = readFileSync(
      new URL('../../../src-tauri/src/links.rs', import.meta.url),
      'utf8',
    );

    expect(links).toContain('tidal.com');
    expect(links).toContain("Some(\"browse\")");
    expect(links).toContain('"/detail/');
    expect(links).toContain('"/search?q=');
  });

  it('o detalhe mostra o tipo recebido pela query', () => {
    expect(detalhe).toContain("get('tipo')");
    expect(detalhe).toContain('detalhe.tipo-recebido');
  });
});
