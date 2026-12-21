import type { Attachment } from 'svelte/attachments';

export const controlarClipe: Attachment<HTMLVideoElement> = (video) => {
  let naTela = false;

  const atualizar = () => {
    if (naTela && document.visibilityState === 'visible') {
      void video.play().catch(() => {});
    } else {
      video.pause();
    }
  };

  const observador = new IntersectionObserver((entradas) => {
    naTela = entradas.some((entrada) => entrada.isIntersecting);
    atualizar();
  });

  observador.observe(video);
  document.addEventListener('visibilitychange', atualizar);

  return () => {
    observador.disconnect();
    document.removeEventListener('visibilitychange', atualizar);
    video.pause();
    video.removeAttribute('src');
    video.load();
  };
};
