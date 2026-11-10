import { readFileSync } from "node:fs";
import { render } from "svelte/server";
import { describe, expect, it } from "vitest";
import Trilho from "./Trilho.svelte";

const fonte = readFileSync(new URL("./Trilho.svelte", import.meta.url), "utf8");
const css = fonte.slice(fonte.indexOf("<style>"));
const volume = readFileSync(
  new URL("./Volume.svelte", import.meta.url),
  "utf8",
);
const progresso = readFileSync(
  new URL("./Progresso.svelte", import.meta.url),
  "utf8",
);

describe("Trilho", () => {
  it("expõe o contrato de slider semântico", () => {
    expect(fonte).toContain('role="slider"');
    expect(fonte).toContain("aria-valuemin={0}");
    expect(fonte).toContain("aria-valuemax={valorMaximo}");
    expect(fonte).toContain("aria-valuenow={valorAgora}");
    expect(fonte).toContain("aria-valuetext={valorTexto}");
    expect(fonte).toContain("aria-label={rotulo}");
    expect(fonte).toContain("tabindex={desabilitado ? -1 : 0}");
    expect(fonte).toContain("data-focus-key={foco}");
  });

  it("desabilita por atributo e esmaece com token", () => {
    expect(fonte).toContain(
      "aria-disabled={desabilitado ? 'true' : undefined}",
    );
    expect(css).toContain("&[aria-disabled='true']");
    expect(css).toContain("opacity: var(--tl-opacity-disabled)");
  });

  it("arrasta com captura de ponteiro e separa arrastar de soltar", () => {
    expect(fonte).toContain("setPointerCapture(evento.pointerId)");
    expect(fonte).toContain("hasPointerCapture(evento.pointerId)");
    expect(fonte).toContain("releasePointerCapture(evento.pointerId)");
    expect(fonte).toContain("aoArrastar(fracaoDoEvento(evento, elemento))");
    expect(fonte).toContain("aoSoltar?.(fracaoDoEvento(evento, elemento))");
  });

  it("converte o clique pela largura da via via helper puro", () => {
    expect(fonte).toContain(
      "fracaoDeClienteX(caixa.width, evento.clientX - caixa.left)",
    );
    expect(fonte).toContain("(via ?? elemento).getBoundingClientRect()");
    expect(fonte).toContain("elemento.focus({ preventScroll: true })");
  });

  it("trata a roda com listener não passivo e passo configurável", () => {
    expect(fonte).toContain(
      "addEventListener('wheel', roda, { passive: false })",
    );
    expect(fonte).toContain("ehGestoVertical(evento.deltaX, evento.deltaY)");
    expect(fonte).toContain("deltaRodaPx(evento.deltaY, evento.deltaMode)");
    const roda = fonte.slice(fonte.indexOf("const roda ="));
    expect(roda.indexOf("ehGestoVertical(")).toBeLessThan(
      roda.indexOf("evento.preventDefault()"),
    );
    expect(fonte).toContain("passoRoda = PASSO_TRILHO_RODA");
    expect(fonte).toContain("aoRoda === undefined");
  });

  it("trata teclado configurável e cancela com Escape", () => {
    expect(fonte).toContain("passoTecla = PASSO_TRILHO_TECLA");
    expect(fonte).toContain("passoPagina = PASSO_TRILHO_PAGINA");
    expect(fonte).toContain("aoTecla === undefined");
    expect(fonte).toContain("evento.key === 'Escape'");
    expect(fonte).toContain("aoCancelar();");
  });

  it("só anima o polegar com movimento permitido", () => {
    expect(css).toContain("@media (prefers-reduced-motion: no-preference)");
    expect(css).toContain("transition: opacity var(--tl-motion-fast)");
  });

  it("revela o polegar no hover, no foco e durante o arraste", () => {
    expect(css).toContain(".trilho:hover .polegar");
    expect(css).toContain(".trilho:focus-visible .polegar");
    expect(css).toContain(".trilho[data-arrastando] .polegar");
    expect(css).toContain("opacity: 1");
  });

  it("desenha trilho fino, fill e polegar só com token", () => {
    expect(css).toContain("block-size: var(--tl-space-xs)");
    expect(css).toContain("background: var(--tl-color-surface-overlay)");
    expect(css).toContain(
      "background: var(--trilho-cor, var(--tl-accent-efetivo))",
    );
    expect(css).toContain("inline-size: var(--tl-space-md)");
    expect(css).toContain(
      "box-shadow: 0 0 0 var(--tl-space-xs) color-mix(in oklab, var(--trilho-cor, var(--tl-accent-efetivo)) 18%, transparent)",
    );
  });

  it("alvo de toque com 24px sem mudar o visual", () => {
    expect(css).toContain("padding-block: var(--tl-space-md)");
    expect(css).toContain("margin-block: calc(var(--tl-space-md) * -1)");
  });

  it("não declara tamanho nem cor literal no CSS do componente", () => {
    expect(css).not.toMatch(/(?<![\w-])\d+(\.\d+)?px/);
    expect(css).not.toMatch(/(?<![\w-])\d+(\.\d+)?rem/);
    expect(css).not.toContain("oklch(");
  });
});

describe("orientação do Trilho", () => {
  it("horizontal é o padrão sem marcar orientação", () => {
    expect(fonte).toContain("orientacao = 'horizontal'");
    expect(fonte).toContain("orientacao?: 'horizontal' | 'vertical'");
  });

  it("vertical expõe orientação e delega ao helper de altura", () => {
    expect(fonte).toContain(
      "aria-orientation={orientacao === 'vertical' ? 'vertical' : undefined}",
    );
    expect(fonte).toContain(
      "data-orientacao={orientacao === 'vertical' ? 'vertical' : undefined}",
    );
    expect(fonte).toContain(
      "fracaoDeClienteY(caixa.height, evento.clientY - caixa.top)",
    );
    expect(css).toContain(".trilho[data-orientacao='vertical']");
  });

  it("vertical usa só token para altura, largura, via, preenchimento e polegar", () => {
    expect(css).toContain("block-size: calc(var(--tl-space-4xl) * 2)");
    expect(css).toContain("inline-size: var(--tl-space-lg)");
    expect(css).toContain("inline-size: var(--tl-space-xs);");
    expect(css).toContain("block-size: 100%;");
    expect(css).toContain("inset-inline-start: 50%;");
  });
});

function regra(seletor: string): string {
  const inicio = css.indexOf(`\n  ${seletor} {`);
  expect(inicio).toBeGreaterThan(-1);
  return css.slice(inicio, css.indexOf("}", inicio));
}

function declaracao(seletor: string, propriedade: string): string {
  const achado = regra(seletor).match(
    new RegExp(`\\s${propriedade}:\\s*([^;]+);`),
  );
  expect(achado).not.toBeNull();
  return achado![1]!;
}

function avaliar(
  expressao: string,
  fracao: number,
  comprimento: number,
): number {
  const texto = expressao
    .replace(/var\(--trilho-fracao\)/g, String(fracao))
    .replace(/calc\(/g, "(")
    .replace(/100%/g, String(comprimento));
  expect(texto).toMatch(/^[\d\s.+\-*/()]+$/);
  return Function(`return ${texto}`)() as number;
}

const COMPRIMENTO_VIA = 104;
const FRACOES = [0, 0.5, 1];

function renderizar(orientacao: "horizontal" | "vertical"): string {
  return render(Trilho, {
    props: {
      fracao: 0.5,
      rotulo: "Nível do volume",
      valorTexto: "Volume 50%",
      valorAgora: 50,
      valorMaximo: 100,
      foco: "teste",
      orientacao,
      aoArrastar: () => {},
    },
  }).body;
}

describe("geometria do Trilho", () => {
  it.each(["horizontal", "vertical"] as const)(
    "%s: polegar e preenchimento vivem na mesma caixa da via",
    (orientacao) => {
      expect(renderizar(orientacao)).toMatch(
        /<span class="via[^"]*"[^>]*>\s*<span class="preenchimento[^"]*"><\/span>\s*<span class="polegar[^"]*"[^>]*><\/span>\s*<\/span>/,
      );
    },
  );

  it("a via é a caixa de referência e não recorta o polegar", () => {
    const via = regra(".via");
    expect(via).toContain("position: relative");
    expect(via).not.toContain("overflow");
  });

  it("o clique é medido na via, sem o padding do alvo de toque", () => {
    expect(fonte).toContain("bind:this={via}");
    expect(fonte).toContain("(via ?? elemento).getBoundingClientRect()");
  });

  it.each(FRACOES)(
    "horizontal: o centro do polegar coincide com a ponta do preenchimento em %s",
    (fracao) => {
      const ponta = avaliar(
        declaracao(".preenchimento", "inline-size"),
        fracao,
        COMPRIMENTO_VIA,
      );
      const centro = avaliar(
        declaracao(".polegar", "inset-inline-start"),
        fracao,
        COMPRIMENTO_VIA,
      );
      expect(declaracao(".polegar", "transform")).toBe(
        "translate(-50%, -50%)",
      );
      expect(centro).toBeCloseTo(ponta, 6);
      expect(ponta).toBeCloseTo(fracao * COMPRIMENTO_VIA, 6);
    },
  );

  it.each(FRACOES)(
    "vertical: o centro do polegar coincide com a ponta do preenchimento em %s",
    (fracao) => {
      const ponta = avaliar(
        declaracao(".trilho[data-orientacao='vertical'] .preenchimento", "block-size"),
        fracao,
        COMPRIMENTO_VIA,
      );
      const topoDoCentro = avaliar(
        declaracao(".trilho[data-orientacao='vertical'] .polegar", "inset-block-start"),
        fracao,
        COMPRIMENTO_VIA,
      );
      expect(COMPRIMENTO_VIA - topoDoCentro).toBeCloseTo(ponta, 6);
      expect(ponta).toBeCloseTo(fracao * COMPRIMENTO_VIA, 6);
    },
  );
});

describe("sliders do tocador", () => {
  it("Volume troca o range nativo pelo Trilho e mantém o alerta de erro", () => {
    expect(volume).not.toContain('type="range"');
    expect(volume).toContain("import Trilho from './Trilho.svelte'");
    expect(volume).toContain("aoArrastar={aoDefinir}");
    expect(volume).toContain("nivelPorTecla(fracao, tecla, bloqueado)");
    expect(volume).toContain("nivelPorRoda(fracao, deltaY, bloqueado)");
    expect(volume).toContain('id="volume-erro"');
    expect(volume).toContain('role="alert"');
    expect(volume).toContain('foco="tocador-volume"');
  });

  it("Progresso liga arrastar, soltar e cancelar ao Tocador", () => {
    expect(progresso).not.toContain('type="range"');
    expect(progresso).toContain("import Trilho from './Trilho.svelte'");
    expect(progresso).toContain("aoArrastar={aoPedir}");
    expect(progresso).toContain("aoSoltar={aoConfirmar}");
    expect(progresso).toContain("aoCancelar={aoCancelar}");
    expect(progresso).toContain('foco="tocador-progresso"');
    expect(progresso).toContain("formatarTempoMs");
  });
});
