import { readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, extname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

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
});
