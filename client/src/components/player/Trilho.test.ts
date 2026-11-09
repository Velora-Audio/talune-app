import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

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

  it("converte o clique pela largura via helper puro", () => {
    expect(fonte).toContain(
      "fracaoDeClienteX(caixa.width, evento.clientX - caixa.left)",
    );
    expect(fonte).toContain("elemento.getBoundingClientRect()");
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
      "background: var(--trilho-cor, var(--tl-color-accent))",
    );
    expect(css).toContain("inline-size: var(--tl-space-md)");
    expect(css).toContain(
      "box-shadow: 0 0 0 var(--tl-space-xs) color-mix(in oklab, var(--trilho-cor, var(--tl-color-accent)) 18%, transparent)",
    );
    expect(css).toContain("calc(var(--trilho-fracao) * 100%)");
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
    expect(css).toContain("block-size: calc(var(--trilho-fracao) * 100%);");
    expect(css).toContain(
      "inset-block-start: calc((1 - var(--trilho-fracao)) * 100%);",
    );
    expect(css).toContain("inset-inline-start: 50%;");
  });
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
