import { readFileSync, readdirSync, statSync } from 'node:fs';
import { extname, join, resolve } from 'node:path';
import stylelint from 'stylelint';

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
const NL = String.fromCharCode(10);

for (const arquivo of arquivos) {
  const fonte = readFileSync(arquivo, 'utf8');
  const blocos = [...fonte.matchAll(/<style>([\s\S]*?)<\/style>/g)].map((m) => m[1]);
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
    const linhas = css.split(NL);
    const comEscape = new Set();
    linhas.forEach((linha, i) => {
      if (linha.includes('token-pendente:')) comEscape.add(i + 1);
    });
    const semClamp = css.replace(/clamp\((?:[^()]*|\([^()]*\))*\)/g, 'clamp()');
    const extras = [
      [/oklch\(/g, 'oklch() autoral proibido: cor nova so entra pelo talune-design'],
      [/(?<![\w-])\d+(\.\d+)?px\b/g, 'px proibido: use token'],
      [/(?<![\w-])\d+(\.\d+)?em\b/g, 'em proibido: use token'],
      [/\brem\b/g, 'rem fora de clamp() proibido: use token'],
    ];
    for (const [padrao, mensagem] of extras) {
      padrao.lastIndex = 0;
      let m;
      while ((m = padrao.exec(semClamp)) !== null) {
        const linha = semClamp.slice(0, m.index).split(NL).length;
        if (comEscape.has(linha)) continue;
        falhas += 1;
        console.error(`${rotulo}:${linha} talune-css: ${mensagem}`);
        if (m[0].length === 0) padrao.lastIndex += 1;
      }
      padrao.lastIndex = 0;
    }
  }
}

if (falhas > 0) {
  console.error(`\n${falhas} problema(s) de CSS em componentes.`);
  process.exitCode = 1;
} else {
  console.log(`CSS de componentes ok (${arquivos.length} .svelte).`);
}
