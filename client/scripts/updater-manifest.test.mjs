import { describe, expect, it } from 'vitest';
import { montarManifesto } from './updater-manifest.mjs';

function fragmento(version, platforms, notes = 'notas') {
  return { version, notes, pub_date: '2026-11-14T00:00:00.000Z', platforms };
}

describe('updater-manifest', () => {
  it('falha sem nenhum fragmento', () => {
    expect(() => montarManifesto([])).toThrow('nenhum fragmento');
    expect(() => montarManifesto([null, null])).toThrow('nenhum fragmento');
  });

  it('monta só com o fragmento do Windows', () => {
    const manifesto = montarManifesto([
      fragmento('1.2.0', {
        'windows-x86_64': { signature: 'sig-nsis', url: 'https://x/setup.exe' },
      }),
      null,
    ]);

    expect(manifesto.version).toBe('1.2.0');
    expect(Object.keys(manifesto.platforms)).toEqual(['windows-x86_64']);
  });

  it('monta só com o fragmento do macOS', () => {
    const manifesto = montarManifesto([
      null,
      fragmento('1.2.0', {
        'darwin-aarch64': { signature: 'sig-mac', url: 'https://x/app.tar.gz' },
      }),
    ]);

    expect(manifesto.version).toBe('1.2.0');
    expect(Object.keys(manifesto.platforms)).toEqual(['darwin-aarch64']);
  });

  it('funde Windows e macOS sem perder plataforma', () => {
    const manifesto = montarManifesto([
      fragmento('1.2.0', {
        'windows-x86_64': { signature: 'sig-nsis', url: 'https://x/setup.exe' },
        'windows-x86_64-nsis': { signature: 'sig-nsis', url: 'https://x/setup.exe' },
        'windows-x86_64-msi': { signature: 'sig-msi', url: 'https://x/app.msi' },
      }),
      fragmento('1.2.0', {
        'darwin-aarch64': { signature: 'sig-mac', url: 'https://x/app.tar.gz' },
        'darwin-x86_64': { signature: 'sig-mac', url: 'https://x/app.tar.gz' },
      }),
    ]);

    expect(Object.keys(manifesto.platforms).sort()).toEqual([
      'darwin-aarch64',
      'darwin-x86_64',
      'windows-x86_64',
      'windows-x86_64-msi',
      'windows-x86_64-nsis',
    ]);
    expect(manifesto.platforms['darwin-x86_64'].url).toBe('https://x/app.tar.gz');
  });

  it('falha com versão divergente entre fragmentos', () => {
    expect(() =>
      montarManifesto([
        fragmento('1.2.0', { 'windows-x86_64': { signature: 'a', url: 'https://x/a' } }),
        fragmento('1.2.1', { 'darwin-aarch64': { signature: 'b', url: 'https://x/b' } }),
      ]),
    ).toThrow('versão divergente');
  });
});
