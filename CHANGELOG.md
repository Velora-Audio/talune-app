# Changelog

## Não lançado

## v0.2.1 (2026-12-27)

- Linux: com a transparência ligada, a player bar não some mais ao passar sobre os títulos dos trilhos da Home (o blur era desenhado por cima do conteúdo da barra: a lista de backdrops não era ordenada na cena).
- Linux: cada blur do frame usa seus próprios parâmetros na GPU (lotes diferentes não se sobrescrevem mais).
- Nix: o pacote do flake passa a ser atualizado automaticamente a cada release.

## v0.2.0 (2026-12-27)

Primeira release com builds para **Linux, Windows e macOS**.

### Windows
- Build volta a compilar (`#[cfg]` sobre expressão no vendor `gpui-pre` quebrava o rustc estável; áudio, dispositivos e autostart eram só Linux).
- Saída de áudio WASAPI com listagem e escolha do dispositivo; se o escolhido some, volta ao padrão do sistema.
- Instância única: abrir de novo traz o Talune já aberto para a frente (mutex nomeado + named pipe só do usuário, com prazo).
- Iniciar com o sistema (`HKCU\...\Run`), ícone no `.exe` e sem janela de console no build release.

### Outros
- Artista: vitrine com 10 populares (2×5, sem buraco) e Aleatório nas 50 top tracks.
- Bandeja (Plasma): menu omite transporte desabilitado (virava linha vazia) e atualiza ao vivo.
- Bandeja: fechar e minimizar escondem a janela (novo toggle em Ajustes → Sistema); só o Sair encerra.

## v0.1.0 (2026-12-27)

Primeira release do cliente GPUI (Linux x86_64): login TIDAL por device code,
home/explorar/busca reais, player completo (fila, letras, Last.fm, fullscreen),
capas reais + animadas com cache, bandeja do sistema, settings persistentes e
pacote Nix (`.desktop`, ícone, wrapper de libs).

## Paridade UI P01–P19 + clippy verde (2026-12-22, RUN 2026-12-21-paridade-ui)

- Busca paridade TidalGPUI/Svelte: vídeos/uploads, did-you-mean, faixas em lista, top-hit abre o álbum, tudo via i18n pt/en/es (P01, F1).
- Home com abas Para você/Editores/Uploads funcionais (P15); Explorar completo com pílulas, links e subpáginas (P02).
- Adições recentes = álbuns adicionados; feed em lista agrupada por semana (P04).
- Sidebar: contagem com reload no login + milhar, hover-swap do logo na recolhida, playlists em 1 linha (P03/P08/P13).
- Artista/álbum: sem eyebrow, meta + rodapé, colunas só p/ não-álbum, bio no fim, discografia em 3 trilhos com ver-tudo por overflow (P09–P12).
- Player: ícones 24px, queue como aside acima da barra, sliders com preview+commit, selo de qualidade real + popover mostra+escolhe (P05–P07, P14).
- Shuffle da coleção toca a lista completa (P16); fullscreen TidalFast com animada 1280 + fps nativo (P17).
- Letras: LRCLIB + cache 30d, painel lateral, aba no now-playing, follow com mola (P18). Last.fm: crate própria, auth web, scrobble + fila offline, chave do usuário (P19).
- Clippy: 30 lints pré-existentes do toolchain 1.98 zerados (P00/P00b). Gate: fmt + clippy `-D warnings` + suite verdes.
- Não verificado ao vivo: janelas/telas novas não passaram por smoke visual (sem display headless); rede TIDAL/LRCLIB/last.fm cobertas só por fixture/TestServer.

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
