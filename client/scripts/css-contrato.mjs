// Contrato de CSS de componente: fonte única das regras talune-css
// consumida pelo linter (lint-svelte-css.mjs) e pelo teste
// (src/styles/css-contrato.test.ts), que passa a correr no gate `npm run test`.
//
// Referências: talune-css §4.3 (valores proibidos) e §11 (movimento);
// modern-css (oklch, sem author de cor, movimento opt-in grande).

const REM = `rem \\(fora de clamp\\)`;

export const PADROES = [
  { nome: 'oklch', padrao: /oklch\(/g, mensagem: 'oklch() autoral proibido: cor nova só entra pelo talune-design' },
  { nome: 'hex', padrao: /#(?:[0-9a-fA-F]{3,4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})\b/g, mensagem: 'hex autoral proibido: cor nova só entra pelo talune-design' },
  { nome: 'rgb', padrao: /\brgba?\(/g, mensagem: 'rgb()/rgba() autoral proibido: cor nova só entra pelo talune-design' },
  { nome: 'hsl', padrao: /\bhsla?\(/g, mensagem: 'hsl()/hsla() autoral proibido: cor nova só entra pelo talune-design' },
  { nome: 'important', padrao: /!\s*important\b/g, mensagem: '!important proibido: resolva a cascata com posse (um fundo, um pintor)' },
  { nome: 'duracao', padrao: /(?<![\w-])\d+(?:\.\d+)?(?:ms|s)\b/g, mensagem: 'duração fora de token proibida: use --tl-motion-*' },
  { nome: 'px', padrao: /(?<![\w-])\d+(?:\.\d+)?px\b/g, mensagem: 'px proibido: use token' },
  { nome: 'em', padrao: /(?<![\w-])\d+(?:\.\d+)?em\b/g, mensagem: 'em proibido: use token' },
  { nome: 'rem', padrao: /(?<![\w-])\d+(?:\.\d+)?rem\b/g, mensagem: `rem proibido: use token (${REM})` },
];

const NL = String.fromCharCode(10);

function semComentarios(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, (comentario) => comentario.replace(/[^\n]/g, ''));
}

function semClamp(css) {
  return css.replace(/clamp\((?:[^()]|\([^()]*\))*\)/g, 'clamp()');
}

/** Numera as linhas marcadas com `token-pendente:` para o linter pular. */
function escoposDeEscapamento(css) {
  const escapados = new Set();
  css.split(NL).forEach((linha, indice) => {
    if (linha.includes('token-pendente:')) escapados.add(indice + 1);
  });
  return escapados;
}

/**
 * Devolve as violações do contrato na ordem em que aparecem:
 * `{ rotulo, linha, nome, mensagem }`.
 */
export function violacoesDeCss(css, rotulo = 'css') {
  const pura = semComentarios(css);
  const suave = semClamp(pura);
  const escapados = escoposDeEscapamento(css);
  const achados = [];

  for (const { nome, padrao, mensagem } of PADROES) {
    padrao.lastIndex = 0;
    let casamento;
    while ((casamento = padrao.exec(suave)) !== null) {
      const linha = suave.slice(0, casamento.index).split(NL).length;
      if (escapados.has(linha)) continue;
      achados.push({ rotulo, linha, nome, mensagem });
      if (casamento[0].length === 0) padrao.lastIndex += 1;
    }
    padrao.lastIndex = 0;
  }
  return achados;
}

/** Separador de blocos `<style>` de um arquivo `.svelte`. */
export function blocosDeEstilo(fonte) {
  return [...fonte.matchAll(/<style>([\s\S]*?)<\/style>/g)].map((m) => m[1]);
}
