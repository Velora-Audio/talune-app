# Varredura Tauri+Svelte × GPUI — 2026-12-11 (agentes ember-1.1)

6 frentes + síntese, todos os corpos abertos. Fontes: `talune-app/client/src`
(.svelte/.css/.ts), `talune-client/.../configuracoes`, `TidalGPUI/source`,
`tidalfast/src`, `Talune-GPUI/crates/app/src`.

## Achado nº 1 — bug das imagens (causa raiz provada)

Toda capa real é montada `c.url(340,340)` (`fake.rs`: 10 pontos), mas o CDN
TIDAL só serve tamanhos válidos — 320 para capa quadrada. Prova ao vivo
(curl): 3 UUIDs reais retornam `320x320=200` e `340x340=403` (XML de erro).
Agravantes: `http.rs` repassa status+corpo sem checar (o XML 403 vira
"bytes de imagem"), falhas de carga caem silenciosas no `fake::home()`
(`image: None`), e player/fila/now-playing/linhas nem chamam `img()`.
Sem sessão, `None` é por design (login pendente).

Fix: helper `cover_url(&Image)=url(320,320)` (+ promo 550x400), recusar
!2xx e content-type fora da allowlist, expor erro de carga da Home,
portar `image_cache.rs` + `GatedClient`, `img()` em todas as superfícies
e corrigir o ícone `volume2` (inexistente → `bx-volume-full`).

## Plano ranqueado (síntese)

1. Imagens (acima). 2. Erro de carga da Home visível com retry.
3. Tokens restantes (motion/elevation/z/opacity/mono) + `Botao` clicável.
4. Titlebar custom só no modo custom (Windows). 5. Busca completa
(escopo/filtros/top-hit/recentes/sugestões 2 chars). 6. Sidebar
(contagens, coleção só logada, auto-collapse <900px). 7. PlayerBar
(variantes, clock interpolado, seek/volume com throttle, qualidade real).
8. Router (views faltantes, pilha voltar, estado por view).
9. Home/Explore/Feed com dados reais (abas, limites, convite guest).
10. Detail em 3 ramos (álbum/artista/playlist). 11. Biblioteca/Mixes/
Uploads/Vídeo/Fila/Histórico/Atividade/Perfil/Créditos reais.
12. Settings em 7 seções buscáveis (+ corrigir `close_keeps_playing`
default e idioma estático). 13. Auth ramo logado+Sair, copiar código,
countdown. 14. i18n espanhol + `rate_limited` sem PT hardcoded.
15. Comum restante + atalhos + guards de fila.

## Reuso

Portar de TidalGPUI: `image_cache.rs` inteiro, `http.rs` GatedClient +
hot/cold cache, padrões `cards.rs` (`cover_url`, `cover_image`,
larguras ajustadas, `ContextPlay`), padrões `player_bar.rs`
(seek commit-on-release, volume live, qualidade actual, blur) e o doc
`egui-para-gpui`. De TidalFast: só conceitos (recusar !2xx, `.part`
atômico, single-flight) — não portar `ArtLoader`/`CoverScaler`/`fonts.rs`.
