export function observarAlturaReprodutor(elemento: HTMLElement): () => void {
  const casca = elemento.closest('.casca') as HTMLElement | null;
  const medir = (): void => {
    casca?.style.setProperty('--reprodutor-altura', `${elemento.offsetHeight}px`);
  };

  medir();
  const observador = new ResizeObserver(medir);
  observador.observe(elemento);
  return () => observador.disconnect();
}
