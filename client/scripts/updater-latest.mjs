import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, join } from 'node:path';

const REPO = 'Velora-Audio/talune-app';

const PLATAFORMAS = {
  'windows-x86_64': { sufixo: '-setup.nsis.zip', pasta: 'nsis' },
  'windows-x86_64-nsis': { sufixo: '-setup.nsis.zip', pasta: 'nsis' },
  'windows-x86_64-msi': { sufixo: '.msi.zip', pasta: 'msi' },
  'darwin-aarch64': { sufixo: '.app.tar.gz', pasta: 'macos' },
  'darwin-x86_64': { sufixo: '.app.tar.gz', pasta: 'macos' },
};

export function plataformasValidas() {
  return Object.keys(PLATAFORMAS);
}

export function ePlataformaValida(plataforma) {
  return Object.hasOwn(PLATAFORMAS, plataforma);
}

function arg(nome) {
  const i = process.argv.indexOf(`--${nome}`);
  return i === -1 ? null : (process.argv[i + 1] ?? null);
}

export function artefato(diretorio, plataforma) {
  const regra = PLATAFORMAS[plataforma];
  if (!regra) throw new Error(`plataforma fora do updater: ${plataforma}`);
  const arquivos = existsSync(diretorio) ? readdirSync(diretorio) : [];
  const nome = arquivos.find((arquivo) => arquivo.endsWith(regra.sufixo));
  if (!nome) throw new Error(`artefato do updater ausente em ${diretorio} (*${regra.sufixo})`);
  const assinatura = `${nome}.sig`;
  if (!arquivos.includes(assinatura)) throw new Error(`assinatura ausente: ${assinatura}`);
  return { nome, assinatura, pasta: regra.pasta };
}

export function montarEntrada({ tag, plataforma, diretorio, versao, notas, entrada }) {
  const { nome, assinatura } = artefato(diretorio, plataforma);
  const signature = readFileSync(join(diretorio, assinatura), 'utf8').trim();
  if (signature === '') throw new Error(`assinatura vazia: ${assinatura}`);

  let base = { version: versao, notes: notas, platforms: {} };
  if (entrada && existsSync(entrada)) {
    base = JSON.parse(readFileSync(entrada, 'utf8'));
    if (typeof base.platforms !== 'object' || base.platforms === null) base.platforms = {};
  }

  base.version = versao;
  base.notes = notas;
  base.pub_date = new Date().toISOString();
  base.platforms[plataforma] = {
    signature,
    url: `https://github.com/${REPO}/releases/download/${tag}/${basename(nome)}`,
  };
  return base;
}

const tag = arg('tag');
const plataforma = arg('platform');
const diretorio = arg('bundle-dir');
const versao = arg('version');
const notas = arg('notes') ?? '';
const entrada = arg('in');
const saida = arg('out');

const executadoDireto = (process.argv[1] ?? '').replaceAll('\\', '/').endsWith('scripts/updater-latest.mjs');
if (executadoDireto) {
  if (!tag || !plataforma || !diretorio || !versao || !saida) {
    throw new Error('uso: --tag --platform --bundle-dir --version [--notes] [--in] --out');
  }
  if (!ePlataformaValida(plataforma)) {
    throw new Error(`plataforma fora do updater: ${plataforma}`);
  }
  const base = montarEntrada({ tag, plataforma, diretorio, versao, notas, entrada });
  writeFileSync(saida, `${JSON.stringify(base, null, 2)}\n`);
  process.stdout.write(`fragmento com ${plataforma} -> ${base.platforms[plataforma].url}\n`);
}
