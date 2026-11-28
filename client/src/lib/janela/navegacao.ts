export const EVENTO_IR_PARA = 'talune:ir-para';

export function pedirNavegacao(rota: string): void {
  window.dispatchEvent(new CustomEvent<string>(EVENTO_IR_PARA, { detail: rota }));
}
