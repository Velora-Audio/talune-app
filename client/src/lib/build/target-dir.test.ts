import { join, resolve } from 'node:path';
import { describe, expect, it } from 'vitest';
import { resolveTargetDir } from '../../../scripts/target-dir.mjs';

const MANIFESTO = join('raiz', 'src-tauri');

function metadados(diretorio: string) {
  return JSON.stringify({ target_directory: diretorio });
}

describe('resolveTargetDir', () => {
  it('usa o target_directory do cargo metadata quando disponível', () => {
    const saida = resolveTargetDir(MANIFESTO, {
      run: () => metadados('/tmp/cargo-target'),
    });

    expect(saida).toBe(resolve('/tmp/cargo-target'));
  });

  it('prefere o metadata ao env, como o cargo faz', () => {
    const saida = resolveTargetDir(MANIFESTO, {
      env: { CARGO_TARGET_DIR: '/tmp/do-env' },
      run: () => metadados('/tmp/do-metadata'),
    });

    expect(saida).toBe(resolve('/tmp/do-metadata'));
  });

  it('cai para CARGO_TARGET_DIR quando o metadata falha', () => {
    const saida = resolveTargetDir(MANIFESTO, {
      env: { CARGO_TARGET_DIR: '/tmp/do-env' },
      run: () => {
        throw new Error('sem cargo');
      },
    });

    expect(saida).toBe(resolve('/tmp/do-env'));
  });

  it('cai para o target padrão do manifesto sem metadata nem env', () => {
    const saida = resolveTargetDir(MANIFESTO, {
      env: {},
      run: () => {
        throw new Error('sem cargo');
      },
    });

    expect(saida).toBe(resolve(join(MANIFESTO, 'target')));
  });

  it('ignora metadata sem target_directory e usa o env', () => {
    const saida = resolveTargetDir(MANIFESTO, {
      env: { CARGO_TARGET_DIR: '/tmp/do-env' },
      run: () => JSON.stringify({}),
    });

    expect(saida).toBe(resolve('/tmp/do-env'));
  });
});
