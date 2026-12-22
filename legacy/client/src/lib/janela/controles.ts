import { getCurrentWindow } from '@tauri-apps/api/window';
export async function minimizar(): Promise<void> {
  try { await getCurrentWindow().minimize(); } catch { return; }
}
export async function alternarMaximizar(): Promise<void> {
  try { await getCurrentWindow().toggleMaximize(); } catch { return; }
}
export async function fechar(): Promise<void> {
  try { await getCurrentWindow().close(); } catch { return; }
}
export async function observarMaximizada(aoMudar: (maximizada: boolean) => void): Promise<() => void> {
  const janela = getCurrentWindow();
  const aplicar = (): void => { void janela.isMaximized().then(aoMudar).catch(() => undefined); };
  aplicar();
  return janela.onResized(aplicar);
}
