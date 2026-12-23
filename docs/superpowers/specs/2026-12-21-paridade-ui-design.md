# Spec — paridade UI Talune-GPUI com TidalGPUI + Svelte (RUN 2026-12-21-paridade-ui)

Base: `feat/2026-12-21-paridade-ui` @ cd2cb01. Refs: `/home/gusmunix/Developer/TidalGPUI/source` (GPUI),
`/home/gusmunix/Developer/Velora Audio/talune-client` + `/home/gusmunix/Developer/Talune-GPUI/legacy` (Svelte).

## Requirements (author's words verbatim, stable IDs)
- P01: "arrumar a pesquisa, como a do tidalgpui, e talune svelte"
- P02: "criar a tela de explorar (como do tidalgpui)"
- P03: "arrumar a contagem da colecao no sidebar"
- P04: "criar a tela de adições recentes; feed no mesmo layout do tidalgpui (lista e etc)"
- P05: "Icones da barra de reproducao (pill) devem ter mesmo tamanho (shuffle, nex, play/pause, back)"
- P06: "Na barra padrao nao consigo chegar no draggle do volume e arrastar, na de pill nao consigo arrastar direito. (o mesmo para reproduçao em ambos)"
- P07: "Nao está muito transparente a reproducao que ta tocando, ela deve ser a definida como qualidade de reproducao e ao clicar no icone deve mostrar (como tidalgpui faz)"
- P08: "Icone do Talune deve sumir e ficar apenas o icone de crescer ao hover (como o svelte faz). (no sidebar)"
- P09: "Página de artista também com layout diferente do svelte (album também, mostra um titulo 'ÁLBUM' onde nao tem no svelte e demais coisinhas)"
- P10: "Página do artista com o sobre o artista em posicao errada. Foto tambem (deve ser equivalente no css o center:center)"
- P11: "Discografia deve ser um trilho com ver mais seperados nos mesmos criterios do tidalgpui"
- P12: "Playlists tem aquela indicação 'ÁLBUM' (nonsense)"
- P13: "Playlists no sidebar devem ter apenas uma linha (sem quebra) entao adicionar ..."
- P14: "Queue na player bar abrir como <aside> acima da barra (nao encolhendo a barra), no espaço de conteudo acima da barra"
- P15: "Abas na home como 'Para você (default); Seleção dos Editores, Uploads; nao tao funcionando. (tidalgpui tem)"
- P16: "Acho que o shuffle ao clicar em coleção > músicas só toca as 100 listadas e nao a lista completa com like na biblioteca"
- P17: "tela fullscreen [...] capa grande com fundo da mesma em blur [...] controles permanecem [...] mesmo layout do TidalFast [...] capa animada na max resolução no max de fps que o video tem"
- P18: "analisa como o tidalfast implementa as lycrics e onde (na player bar e tela cheia), sincronização, tamanho das fontes e sinc. MusicXMatch e etc..."
- P19: "Analisa como implementar um last.fm direito (o talune svelte nunca conseguiu e o tidalfast nao tem)"

## Decisions (recon questions → ruling; cost if wrong in ledger)
- D1: top-hit de faixa abre o álbum (GPUI), não toca direto.
- D2: Explorar completo num lote só (pílulas + links + subpáginas de gênero/humor/década).
- D3: "Adições recentes" = álbuns adicionados à biblioteca (`favorite_albums` DATE DESC); grupos do feed por semana (GPUI).
- D4: aba Uploads mostra o feed real; setting "ocultar Uploads" fica para depois.
- D5: contagem com reload-no-login + milhar pt-BR; sem trocar a fonte para totais remotos agora.
- D6: hover-swap do logo só na sidebar recolhida, igual em todas as plataformas (sem exceção macOS agora).
- D7: `truncate()` em playlist + título/subtipo do recente; nav/pastas fora deste run.
- D8: glifo 24px nos 5 de transporte + volume/queue da pill e no `transport_row`; heart/dots ficam em 20px.
- D9: seek com preview + commit no soltar; volume da barra fica no popup vertical (agora alcançável, drag capturado).
- D10: selo de qualidade abre modal mostra+escolhe; sem faixa tocando = slot vazio.
- D11: queue como aside absoluto com reserva à direita (página estreita, nada coberto).
- D12: álbum ganha meta/rodapé/colunas do Svelte; mantém botões Créditos/Vídeos (álbum) e Seguir (artista).
- D13: bio (Sobre) vai para o fim da página; `Cover` do GPUI já é center:center (só documentar no código).
- D14: discografia com os 3 filtros v1 (Albums/Singles&EPs/Coletâneas); sem playlists do artista agora.
- D15: eyebrow some inclusive no álbum (não só na playlist).
- D16: lista completa na vista E na fila; só `faixas` (grids de álbuns/artistas seguem em 100; janelar a vista é follow-up).
- D17: fullscreen = layout TidalFast (capa `min(altura*0.667, largura-210)`, sem cantos, fundo blur 28px + scrims, transporte removido da view, miniatura da barra some); animada sempre 1280 + fps nativo só em NowPlaying; trava de RAM por bytes (256 MB, corta do fim); barra transparente por cima.
- D18: (a) botão na barra+pill abre painel lateral 560px; fullscreen = aba "Letras" no now-playing (sem OS-fullscreen);
  (b) LRCLIB junto com cache 30d (chave sha1, negativo cacheado, 429/5xx sem cache + retry);
  (c) v1 com `position_secs` cru + wake na borda (`until_next_line`); `output_delay` fica refinamento.
  Manter `instrumental`/`provider`/`rtl` do modelo (TidalFast não tem — não regredir).
- D19: last.fm em crate próprio `crates/lastfm` (sig MD5, regras `dur>=30s && pos>=min(dur/2,240s)`, batch 50,
  fila offline cap 200 com retry); api_key/secret COLADOS pelo usuário em Settings (secret só no keyring,
  sem chave embutida no repo — decisão: nada de segredo no fonte); auth web com poll 5s/300s; toggle + estado
  em Ajustes; metadados de faixa podem logar, key/secret nunca (passar nos testes `secret_*` por construção).

## Out of scope
- Deletar `staging`/reorganizar repos (decisão pendente do usuário). Migrar crates transitórios para os canônicos. Virtualização da lista de faixas. Setting "ocultar Uploads". Exceção macOS do hover. "Ver tudo" de LiveAlbums/AppearsOn/Playlists/Videos.

## Acceptance
`cargo fmt --all -- --check` + `cargo clippy --workspace --all-targets -- -D warnings` + `cargo test --workspace` verdes (via `nix develop --command`), todos no branch de integração. Rede TIDAL real não verificável headless: cada report diz o que ficou coberto só por fixture.

## Backlog implementado (RUN 2026-12-21-paridade-ui, pós-P30)
- D20: tema nativo homebrew (SEM crate nova: conector exige gpui-kit 0.13 + rust 1.100). Snapshot dark/accent do SO (portal/zbus, kdeglobals, UISettings, NSColor), opt-in `accent_system=false`, segue dark de marca (só accent acompanha); Mica/vibrancy continuam no GPUI; `set_background_appearance` em runtime no toggle.
- D21: integra `gpui-tray =0.3.0` (Apache-2.0, pin estrito, THIRD-PARTY.md), condicionado a spike de compilação contra o gpui-pre 0.3.14 vendorizado; fork só se o spike quebrar. Minimizar no MVP, `fechar_para_bandeja=false` default, cria sempre + warn se sem host no GNOME; autostart/instance ligados junto.
- D22: settings por conta no DB (bootstrap global fica no JSON); capas fixas em ARQUIVO + índice `cover_cache` no DB (BLOB descartado); última reprodução com posição/fila, retoma sem autoplay; mp4 indexado se B entrar; orçamento único dividido 1/3–2/3.
