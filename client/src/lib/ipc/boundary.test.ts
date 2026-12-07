import { readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, extname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn() }));

import {
  catalogExplore,
  catalogHome,
  coverAnimatedGet,
  coverAnimatedSet,
} from './commands';

const here = dirname(fileURLToPath(import.meta.url));
const sourceRoot = resolve(here, '..', '..');

const fragments = [
  ['device', 'code'],
  ['access', 'token'],
  ['refresh', 'token'],
  ['signed', 'url'],
  ['client', 'secret'],
  ['code', 'verifier'],
  ['ema', 'il'],
];

const camelFragments = [
  ['device', 'Code'],
  ['access', 'Token'],
  ['refresh', 'Token'],
  ['signed', 'Url'],
  ['client', 'Secret'],
  ['code', 'Verifier'],
];

const forbidden = [
  ...fragments.map((parts) => parts.join('_')),
  ...camelFragments.map((parts) => parts.join('')),
  ['{@', 'html}'].join(''),
];

function walk(directory: string): string[] {
  return readdirSync(directory).flatMap((entry) => {
    const path = join(directory, entry);

    return statSync(path).isDirectory() ? walk(path) : [path];
  });
}

const sources = walk(sourceRoot).filter(
  (path) => ['.ts', '.svelte'].includes(extname(path)) && !path.endsWith('.test.ts'),
);

describe('webview secret boundary', () => {
  it('finds the ui sources', () => {
    expect(sources.length).toBeGreaterThan(0);
  });

  it.each(forbidden)('does not contain %s', (needle) => {
    for (const path of sources) {
      expect(readFileSync(path, 'utf8')).not.toContain(needle);
    }
  });

  it('não abre rede pelo WebView', () => {
    const commands = readFileSync(join(sourceRoot, 'lib', 'ipc', 'commands.ts'), 'utf8');

    expect(commands).not.toContain('fetch(');
    expect(commands).not.toContain('XMLHttpRequest');
    expect(commands).not.toContain('WebSocket');
  });

  it('DTO de catalog.home não carrega segredo nem URL assinada', () => {
    const types = readFileSync(join(sourceRoot, 'lib', 'ipc', 'types.ts'), 'utf8');
    const inicio = types.indexOf('export interface CatalogHomePage');
    const fim = types.indexOf('export interface CatalogHomeParams');
    const dto = types.slice(inicio, fim);

    expect(inicio).toBeGreaterThanOrEqual(0);
    expect(dto).toContain('images: CatalogImageTemplate | null');

    for (const needle of forbidden.slice(0, -1)) {
      expect(dto).not.toContain(needle);
    }
  });
});

describe('wrapper de catalog.explore', () => {
  beforeEach(() => {
    invoke.mockReset();
    invoke.mockResolvedValue({ sections: [], audience: 'guest', country: 'BR', locale: 'pt-BR', images: null });
  });

  it('sem parâmetros envia só nulos e deixa o core decidir', async () => {
    await catalogExplore();

    expect(invoke).toHaveBeenCalledTimes(1);
    expect(invoke).toHaveBeenCalledWith('catalog_explore', {
      limit: null,
      country: null,
      locale: null,
    });
  });

  it('repassa limite e região do navegador como campos do comando', async () => {
    await catalogExplore({ limit: 20, country: 'BR', locale: 'pt-BR' });

    expect(invoke).toHaveBeenCalledWith('catalog_explore', {
      limit: 20,
      country: 'BR',
      locale: 'pt-BR',
    });
  });

  it('devolve a página tipada do core sem remontar campo', async () => {
    const pagina = await catalogExplore({ limit: 20 });

    expect(pagina).toEqual({
      sections: [],
      audience: 'guest',
      country: 'BR',
      locale: 'pt-BR',
      images: null,
    });
  });
});

describe('capas: fronteira de URL e de CSP', () => {
  const types = readFileSync(join(sourceRoot, 'lib', 'ipc', 'types.ts'), 'utf8');
  const csp: string = JSON.parse(
    readFileSync(join(sourceRoot, '..', 'src-tauri', 'tauri.conf.json'), 'utf8'),
  ).app.security.csp;

  function diretiva(nome: string): string[] {
    const encontrada = csp
      .split(';')
      .map((parte) => parte.trim())
      .find((parte) => parte.startsWith(`${nome} `));
    return (encontrada ?? '').split(/\s+/).slice(1);
  }

  it('o DTO de item de catálogo carrega só ids de capa, nunca URL', () => {
    const inicio = types.indexOf('export interface CatalogDetailItem');
    const fim = types.indexOf('export interface CatalogDetailSection');
    const dto = types.slice(inicio, fim);

    expect(dto).toContain('imageId: string | null');
    expect(dto).toContain('videoCoverId?: string | null');
    expect(dto).not.toMatch(/\burl\b/i);
    expect(dto).not.toContain('http');
  });

  it('a UI não conhece host de imagem ou de vídeo do TIDAL', () => {
    for (const path of sources) {
      const texto = readFileSync(path, 'utf8');
      expect(texto, path).not.toContain('resources.tidal.com');
      expect(texto, path).not.toContain('images.tidal.com');
    }
  });

  it('img-src ganha só o esquema local, sem host do TIDAL, https, wildcard ou blob', () => {
    const local = ['talune-cover://localhost', 'http://talune-cover.localhost'];

    expect(diretiva('img-src')).toEqual(["'self'", 'data:', ...local]);
    expect(diretiva('media-src')).toEqual([...local, 'data:']);
  });

  it('a CSP não abre host externo, wildcard, blob nem https em lugar nenhum', () => {
    expect(csp).not.toContain('tidal');
    expect(csp).not.toContain('https:');
    expect(csp).not.toContain('blob:');
    expect(csp).not.toContain('*');
    expect(diretiva('script-src')).toEqual(["'self'"]);
    expect(diretiva('connect-src')).toEqual(['ipc:', 'http://ipc.localhost']);
  });

  it('o shell registra o esquema com o mesmo nome que a UI usa', () => {
    const capas = readFileSync(join(sourceRoot, 'lib', 'ipc', 'capas.ts'), 'utf8');
    const shell = readFileSync(join(sourceRoot, '..', 'src-tauri', 'src', 'capas.rs'), 'utf8');

    expect(capas).toContain("ESQUEMA_DE_CAPAS = 'talune-cover'");
    expect(shell).toContain('pub const ESQUEMA: &str = "talune-cover"');
  });
});

describe('wrappers das preferências de capa', () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it('lê e grava o interruptor como intenção 1:1', async () => {
    invoke.mockResolvedValue({ animated: false });

    await coverAnimatedGet();
    await coverAnimatedSet(false);

    expect(invoke).toHaveBeenNthCalledWith(1, 'cover_animated_get');
    expect(invoke).toHaveBeenNthCalledWith(2, 'cover_animated_set', { animated: false });
  });

  it('devolve o DTO do core sem remontar campo', async () => {
    invoke.mockResolvedValue({ animated: true });

    expect(await coverAnimatedSet(true)).toEqual({ animated: true });
  });
});

describe('wrapper de catalog.home', () => {
  beforeEach(() => {
    invoke.mockReset();
    invoke.mockResolvedValue({ sections: [], audience: 'guest', country: 'BR', locale: 'pt-BR', images: null });
  });

  it('sem parâmetros envia só nulos e deixa o core decidir', async () => {
    await catalogHome();

    expect(invoke).toHaveBeenCalledTimes(1);
    expect(invoke).toHaveBeenCalledWith('catalog_home', {
      feed: null,
      limit: null,
      country: null,
      locale: null,
    });
  });

  it('repassa o feed escolhido como campo do comando', async () => {
    await catalogHome({ feed: 'editorial' });

    expect(invoke).toHaveBeenCalledWith('catalog_home', {
      feed: 'editorial',
      limit: null,
      country: null,
      locale: null,
    });
  });

  it('repassa limite e região do navegador como campos do comando', async () => {
    await catalogHome({ feed: 'for_you', limit: 20, country: 'BR', locale: 'pt-BR' });

    expect(invoke).toHaveBeenCalledWith('catalog_home', {
      feed: 'for_you',
      limit: 20,
      country: 'BR',
      locale: 'pt-BR',
    });
  });

  it('devolve a página tipada do core sem remontar campo', async () => {
    const pagina = await catalogHome({ limit: 20 });

    expect(pagina).toEqual({
      sections: [],
      audience: 'guest',
      country: 'BR',
      locale: 'pt-BR',
      images: null,
    });
  });
});
