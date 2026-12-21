import type { Attachment } from 'svelte/attachments';
import { recargaDeCapas } from './recargaDeCapas.svelte';

export const MARCA_DE_FALHA = 'data-capa-falhou';

export function falhaDeCapa(_origem: string | null): Attachment<HTMLImageElement> {
  return (imagem) => {
    imagem.removeAttribute(MARCA_DE_FALHA);
    const aoFalhar = () => {
      imagem.setAttribute(MARCA_DE_FALHA, '');
      recargaDeCapas.pedir();
    };
    imagem.addEventListener('error', aoFalhar);
    return () => imagem.removeEventListener('error', aoFalhar);
  };
}
