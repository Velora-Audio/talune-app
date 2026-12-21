export function rolarAreaParaOTopo(area: HTMLElement, alvo: HTMLElement): void {
  area.scrollTop += alvo.getBoundingClientRect().top - area.getBoundingClientRect().top;
}
