import { createHash } from 'node:crypto';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..', '..');
const designDir = resolve(root, process.env.TALUNE_DESIGN_DIR ?? '../talune-design');

interface TokenLock {
  source: string;
  artifacts: Record<string, string>;
}

const lock = JSON.parse(readFileSync(join(here, 'tokens.lock'), 'utf8')) as TokenLock;

function digest(path: string): string {
  return createHash('sha256').update(readFileSync(path)).digest('hex');
}

describe('design tokens', () => {
  for (const [name, hash] of Object.entries(lock.artifacts)) {
    it(`${name} matches the local lock`, () => {
      expect(digest(join(here, name))).toBe(hash);
    });

    it(`${name} matches the design source when present`, () => {
      const upstream = join(designDir, 'generated', name);

      if (!existsSync(upstream)) {
        return;
      }

      expect(digest(upstream)).toBe(hash);
    });
  }
});
