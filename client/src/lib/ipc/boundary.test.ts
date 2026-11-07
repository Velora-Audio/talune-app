import { readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, extname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn() }));

import { catalogHome } from './commands';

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
