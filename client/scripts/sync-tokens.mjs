import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const design = resolve(root, process.env.TALUNE_DESIGN_DIR ?? '../talune-design');
const source = join(design, 'generated');
const target = join(root, 'src', 'styles');
const artifacts = ['tokens.css', 'fonts.css'];

function digest(path) {
  return createHash('sha256').update(readFileSync(path)).digest('hex');
}

mkdirSync(target, { recursive: true });

const entries = {};

for (const name of artifacts) {
  const from = join(source, name);

  if (!existsSync(from)) {
    throw new Error(`missing design artifact: ${from}`);
  }

  copyFileSync(from, join(target, name));
  entries[name] = digest(from);
}

const lock = {
  source: 'talune-design/generated',
  artifacts: entries,
};

writeFileSync(join(target, 'tokens.lock'), `${JSON.stringify(lock, null, 2)}\n`);

process.stdout.write(`tokens sincronizados de ${source}\n`);
