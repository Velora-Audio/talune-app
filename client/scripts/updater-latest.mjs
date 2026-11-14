import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, join } from 'node:path';

const REPO = 'Velora-Audio/talune-app';

function arg(nome) {
  const i = process.argv.indexOf(`--${nome}`);
  return i === -1 ? null : (process.argv[i + 1] ?? null);
}

function artefato(diretorio, plataforma) {
  const arquivos = existsSync(diretorio) ? readdirSync(diretorio) : [];
  const sufixo = plataforma === 'windows-x86_64' ? '-setup.nsis.zip' : '.app.tar.gz';
  const nome = arquivos.find((arquivo) => arquivo.endsWith(sufixo));
  if (!nome) throw new Error(`artefato do updater ausente em ${diretorio} (*${sufixo})`);
  const assinatura = `${nome}.sig`;
  if (!arquivos.includes(assinatura)) throw new Error(`assinatura ausente: ${assinatura}`);
  return { nome, assinatura };
}

const tag = arg('tag');
const plataforma = arg('platform');
const diretorio = arg('bundle-dir');
const versao = arg('version');
const notas = arg('notes') ?? '';
const entrada = arg('in');
const saida = arg('out');

if (!tag || !plataforma || !diretorio || !versao || !saida) {
  throw new Error('uso: --tag --platform --bundle-dir --version [--notes] [--in] --out');
}
if (plataforma !== 'windows-x86_64' && !plataforma.startsWith('darwin-')) {
  throw new Error(`plataforma fora do updater: ${plataforma}`);
}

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

writeFileSync(saida, `${JSON.stringify(base, null, 2)}\n`);
process.stdout.write(`latest.json com ${plataforma} -> ${nome}\n`);
