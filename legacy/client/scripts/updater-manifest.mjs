import { existsSync, readFileSync, writeFileSync } from 'node:fs';

function arg(nome) {
  const i = process.argv.indexOf(`--${nome}`);
  return i === -1 ? null : (process.argv[i + 1] ?? null);
}

function argTodos(nome) {
  const saidas = [];
  for (let i = 0; i < process.argv.length; i += 1) {
    if (process.argv[i] === `--${nome}` && process.argv[i + 1]) saidas.push(process.argv[i + 1]);
  }
  return saidas;
}

export function lerFragmento(caminho) {
  if (!existsSync(caminho)) return null;
  const bruto = JSON.parse(readFileSync(caminho, 'utf8'));
  if (typeof bruto !== 'object' || bruto === null || typeof bruto.platforms !== 'object' || bruto.platforms === null) {
    throw new Error(`fragmento inválido: ${caminho}`);
  }
  return bruto;
}

export function montarManifesto(fragmentos) {
  const presentes = fragmentos.filter((fragmento) => fragmento !== null);
  if (presentes.length === 0) throw new Error('nenhum fragmento de plataforma encontrado');
  const versoes = new Set(presentes.map((fragmento) => fragmento.version));
  if (versoes.size > 1) {
    throw new Error(`versão divergente entre fragmentos: ${[...versoes].join(', ')}`);
  }
  const platforms = {};
  for (const fragmento of presentes) Object.assign(platforms, fragmento.platforms);
  if (Object.keys(platforms).length === 0) throw new Error('nenhuma plataforma nos fragmentos');
  return {
    version: presentes[0].version,
    notes: presentes[0].notes ?? '',
    pub_date: new Date().toISOString(),
    platforms,
  };
}

export function montarManifestoDeArquivos(caminhos) {
  return montarManifesto(caminhos.map(lerFragmento));
}

const arquivos = argTodos('fragment');
const saida = arg('out');
const executadoDireto = (process.argv[1] ?? '').replaceAll('\\', '/').endsWith('scripts/updater-manifest.mjs');
if (executadoDireto) {
  if (arquivos.length === 0 || !saida) {
    throw new Error('uso: --fragment <arquivo> [--fragment <arquivo>] --out latest.json');
  }
  const manifesto = montarManifestoDeArquivos(arquivos);
  writeFileSync(saida, `${JSON.stringify(manifesto, null, 2)}\n`);
  process.stdout.write(
    `latest.json com ${Object.keys(manifesto.platforms).join(', ')} (versão ${manifesto.version})\n`,
  );
}
