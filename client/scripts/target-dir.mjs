import { execFileSync } from 'node:child_process';
import { join, resolve } from 'node:path';

function padrao(cargo, manifesto) {
  return cargo(['metadata', '--format-version', '1', '--no-deps', '--manifest-path', join(manifesto, 'Cargo.toml')]);
}

export function resolveTargetDir(manifesto, opcoes = {}) {
  const env = opcoes.env ?? process.env;
  const cargo =
    opcoes.run ??
    ((args) => execFileSync('cargo', args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }));

  try {
    const diretorio = JSON.parse(padrao(cargo, manifesto)).target_directory;
    if (typeof diretorio === 'string' && diretorio.length > 0) {
      return resolve(diretorio);
    }
  } catch {
  }

  const doEnv = env.CARGO_TARGET_DIR;
  if (typeof doEnv === 'string' && doEnv.length > 0) {
    return resolve(doEnv);
  }
  return resolve(join(manifesto, 'target'));
}
