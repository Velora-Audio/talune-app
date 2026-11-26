export async function ativarModoNavegador(): Promise<boolean> {
  if (typeof window === 'undefined') return false;

  if (import.meta.env.DEV) {
    if ('__TAURI_INTERNALS__' in window) return false;

    const [{ mockIPC }, { responderComando }] = await Promise.all([
      import('@tauri-apps/api/mocks'),
      import('./respostas'),
    ]);

    mockIPC(responderComando, { shouldMockEvents: true });
    return true;
  }

  return false;
}
