# Changelog

## Fase P — login + tocar (2026-12-11)

- Sessão TIDAL: grant no cofre do SO (`talune`), refresh single-flight via `Tokens`, `--login` por código de dispositivo e `--play <track_id> [s]` tocando pelo engine+ALSA/PipeWire.
- Home real quando há sessão (`TidalApi::home` → trilhos), com dados falsos como fallback sem sessão/erro.
- Não verificado ao vivo: login e reprodução reais exigem autorização do autor no navegador (device code). Sem sessão, `--play` responde `sem sessão: rode talune --login primeiro` (exit 1, provado).

## Fase F — fundação (2026-12-11)

- Crates `talune-model`, `talune-platform`, `talune-tidal`, `talune-engine`, `audio-out`, `talune-library` portados do molde TidalGPUI com rename.
- GPU: `DRI_PRIME=1` antes da janela; i18n pt-BR ligado na shell; runtime tokio estático.
- Gate: `scripts/check.sh` verde, 612 testes.

## Fase V — paridade visual (2026-12-11)

- Shell GPUI+GPUI-KIT com dados falsos: sidebar 240px, topbar 56px, Home com trilhos e lista de músicas, player bar 88px com pill LOSSLESS.
- Tokens traduzidos 1:1 de `talune-app/client/src/styles/tokens.css`; fonte Geist embutida.
- Provado: janela no Wayland com `Selected GPU: Intel Iris Xe (Vulkan)`.
