import { readFileSync, readdirSync, statSync } from 'node:fs';
import { extname, join, resolve } from 'node:path';
import stylelint from 'stylelint';
import { blocosDeEstilo, violacoesDeCss } from './css-contrato.mjs';

const raiz = resolve(import.meta.dirname, '..');
const alvos = process.argv.slice(2).map((g) => resolve(raiz, g));

function caminhar(diretorio, coleta = []) {
  for (const entrada of readdirSync(diretorio)) {
    const caminho = join(diretorio, entrada);
    if (statSync(caminho).isDirectory()) {
      caminhar(caminho, coleta);
    } else if (extname(caminho) === '.svelte') {
      coleta.push(caminho);
    }
  }
  return coleta;
}

const arquivos = alvos.length > 0 ? alvos : caminhar(join(raiz, 'src'));
let falhas = 0;

for (const arquivo of arquivos) {
  const fonte = readFileSync(arquivo, 'utf8');
  const blocos = blocosDeEstilo(fonte);
  for (const [indice, css] of blocos.entries()) {
    const rotulo = blocos.length > 1 ? `${arquivo}#style${indice + 1}` : arquivo;
    const saida = await stylelint.lint({
      code: css,
      codeFilename: `${arquivo}.style${indice}.css`,
      configFile: join(raiz, 'stylelint.config.js'),
    });
    for (const aviso of saida.results[0]?.warnings ?? []) {
      falhas += 1;
      console.error(`${rotulo}:${aviso.line}:${aviso.column} ${aviso.text}`);
    }
    for (const { linha, mensagem } of violacoesDeCss(css, rotulo)) {
      falhas += 1;
      console.error(`${rotulo}:${linha} talune-css: ${mensagem}`);
    }
  }
}

if (falhas > 0) {
  console.error(`\n${falhas} problema(s) de CSS em componentes.`);
  process.exitCode = 1;
} else {
  console.log(`CSS de componentes ok (${arquivos.length} .svelte).`);
}
