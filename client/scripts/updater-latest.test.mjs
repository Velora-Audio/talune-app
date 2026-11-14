import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { artefato, ePlataformaValida, montarEntrada } from './updater-latest.mjs';

let pasta = '';

beforeEach(() => {
  pasta = mkdtempSync(join(tmpdir(), 'updater-latest-'));
  writeFileSync(join(pasta, 'Talune_1.2.0_x64-setup.nsis.zip'), 'nsis');
  writeFileSync(join(pasta, 'Talune_1.2.0_x64-setup.nsis.zip.sig'), 'sig-nsis');
  writeFileSync(join(pasta, 'Talune_1.2.0_x64.msi.zip'), 'msi');
  writeFileSync(join(pasta, 'Talune_1.2.0_x64.msi.zip.sig'), 'sig-msi');
  writeFileSync(join(pasta, 'Talune.app.tar.gz'), 'mac');
  writeFileSync(join(pasta, 'Talune.app.tar.gz.sig'), 'sig-mac');
});

afterEach(() => {
  rmSync(pasta, { recursive: true, force: true });
});

describe('updater-latest', () => {
  it('aceita as cinco chaves de plataforma', () => {
    for (const plataforma of [
      'windows-x86_64',
      'windows-x86_64-nsis',
      'windows-x86_64-msi',
      'darwin-aarch64',
      'darwin-x86_64',
    ]) {
      expect(ePlataformaValida(plataforma)).toBe(true);
    }
    expect(ePlataformaValida('linux-x86_64')).toBe(false);
  });

  it('acha o zip do NSIS para a genérica e a específica', () => {
    expect(artefato(pasta, 'windows-x86_64').nome).toBe('Talune_1.2.0_x64-setup.nsis.zip');
    expect(artefato(pasta, 'windows-x86_64-nsis').nome).toBe('Talune_1.2.0_x64-setup.nsis.zip');
  });

  it('acha o zip do MSI', () => {
    expect(artefato(pasta, 'windows-x86_64-msi').nome).toBe('Talune_1.2.0_x64.msi.zip');
  });

  it('acha o tarball do macOS nas duas chaves', () => {
    expect(artefato(pasta, 'darwin-aarch64').nome).toBe('Talune.app.tar.gz');
    expect(artefato(pasta, 'darwin-x86_64').nome).toBe('Talune.app.tar.gz');
  });

  it('rejeita assinatura ausente', () => {
    rmSync(join(pasta, 'Talune_1.2.0_x64.msi.zip.sig'));
    expect(() => artefato(pasta, 'windows-x86_64-msi')).toThrow('assinatura ausente');
  });

  it('encadeia NSIS, genérica e MSI no mesmo fragmento', () => {
    const comum = { tag: 'v1.2.0', versao: '1.2.0', notas: 'novidades' };
    const parcial = join(pasta, 'parcial.json');
    const soNsis = montarEntrada({ ...comum, plataforma: 'windows-x86_64-nsis', diretorio: pasta });
    writeFileSync(parcial, JSON.stringify(soNsis));
    const comGenerica = montarEntrada({
      ...comum,
      plataforma: 'windows-x86_64',
      diretorio: pasta,
      entrada: parcial,
    });
    writeFileSync(parcial, JSON.stringify(comGenerica));
    const fragmento = montarEntrada({
      ...comum,
      plataforma: 'windows-x86_64-msi',
      diretorio: pasta,
      entrada: parcial,
    });

    expect(Object.keys(fragmento.platforms).sort()).toEqual([
      'windows-x86_64',
      'windows-x86_64-msi',
      'windows-x86_64-nsis',
    ]);
    expect(fragmento.platforms['windows-x86_64'].url).toBe(
      fragmento.platforms['windows-x86_64-nsis'].url,
    );
    expect(fragmento.platforms['windows-x86_64-msi'].signature).toBe('sig-msi');
  });
});
