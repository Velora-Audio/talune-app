import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { resolveTargetDir } from './target-dir.mjs';

if (process.platform !== 'win32') {
  process.stdout.write('taluned-win é Windows-only; sidecar não é gerado neste alvo.\n');
  process.exit(0);
}

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const engine = join(root, 'engine');
const outDir = join(root, 'src-tauri', 'binaries');

function targetTriple() {
  const fromEnv = process.env.TAURI_ENV_TARGET_TRIPLE;

  if (fromEnv) {
    return fromEnv;
  }

  try {
    const out = execFileSync('rustc', ['-vV'], { encoding: 'utf8' });
    const host = out.split('\n').find((line) => line.startsWith('host: '));

    if (host) {
      return host.slice('host: '.length).trim();
    }
  } catch {
    return 'x86_64-pc-windows-gnu';
  }

  return 'x86_64-pc-windows-gnu';
}

const triple = targetTriple();
const ext = triple.includes('windows') ? '.exe' : '';
const targetDir = resolveTargetDir(engine);
const built = join(targetDir, 'release', `taluned-win${ext}`);

execFileSync('cargo', ['build', '--release', '--manifest-path', join(engine, 'Cargo.toml')], {
  cwd: engine,
  env: process.env,
  stdio: 'inherit',
});

if (!existsSync(built)) {
  throw new Error(`sidecar ausente apos build: ${built}`);
}

mkdirSync(outDir, { recursive: true });

const dest = join(outDir, `taluned-win-${triple}${ext}`);
copyFileSync(built, dest);

process.stdout.write(`sidecar copiado para ${dest}\n`);
