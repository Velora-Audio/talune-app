import { readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, extname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

const here = dirname(fileURLToPath(import.meta.url));
const sourceRoot = resolve(here, '..');

const fragments = [
  ['device', 'code'],
  ['access', 'token'],
  ['refresh', 'token'],
  ['signed', 'url'],
  ['client', 'secret'],
];

const forbidden = [...fragments.map((parts) => parts.join('_')), ['{@', 'html}'].join('')];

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
});
