# Plano: itens 1 a 10 + fila (2026-11-09/10)

Fronteira Feed × Explorar (decisão do dono): Feed mostra só o que o usuário
já segue; Explorar é descoberta e nunca repete o Feed. Nenhum dos dois é
removido. Subagentes: só OpenCode, modelo `opencode/go/deepseek-v4.1-flash`.

## Itens originais

- [x] 1. Janela e foto do artista — respondido; bug de Retina corrigido
  (`lib.rs:94`, teto em pontos). Foto desce 1280→…→750 e fica no cache.
- [x] 2. Login em `localhost:1420` — não dá (segredo não cruza para o
  navegador); modo fixture no navegador implementado
  (`src/lib/ipc/navegador/`, spec `2026-11-09-modo-navegador-dev.md`).
- [x] 3. Capas fora de 1:1 — respondido: playlist 3:2, vídeo 16:9, mix
  livre; contrato hoje só tem molde quadrado (pendência).
- [x] 4. Hero "Continuar ouvindo" — agora lê `library.recents` via comando
  `library_recents`, cai no item do TIDAL sem histórico
  (spec `2026-11-09-hero-ultimo-ouvido.md`).
- [x] 5. Accent color do macOS — implementado (NSColor →
  `--tl-accent-sistema` → `--tl-accent-efetivo`, contraste ≥ 3:1,
  fallback = accent atual). Troca ao vivo só no próximo foco (sem
  observador); Windows ficou fora (registrado na spec).
- [x] 5b. Accent fallback: modo automático/Multicolor detectado
  (`AppleAccentColor` ausente) → publica nada, fica o teal. Windows via
  `UISettings` (não compilado aqui, `cfg(windows)`).
- [x] 6. Explorar — hub reescrito (comando `catalog_explore` no shell,
  pílulas por seção, Novos/Principais/Vídeos). Sem bump: pills de
gênero/humor/década e HiRes precisam de contrato novo (pendência
registrada na spec `2026-11-10-explorar-hub-de-descoberta.md`).
- [x] 7. Feed — pronto (wire 1.22, `collection.feed`; grupos por mês,
  selo de não visto). Sem cursor na origem (cliente pede 50); sem
  método de marcar como visto; faixa isolada não evidenciada.
- [x] 8. Mixes e rádios — 5a (wire 1.21, `collection.mixes`) e 5b
  (página `/library/mixes` no cliente) prontas. Rádios: a fonte não
  tem; hub ainda rotula "Mixes e rádios" (nome final com o dono).
- [x] 9. "Ver mais opções" — removido; página-hub `/library` no lugar.
- [x] 10. Coleção — hub + Adições recentes + Playlists com capa em seção
  própria (spec `2026-11-09-colecao-hub-e-playlists-na-barra.md`).

## Pós-itens (pedidos avulsos)

- [x] Hero sempre com capa (bloco + glifo do tipo sem imagem); player
  todo filled; `/view-all` via `catalogMore` (mix_list vai direto para
  `/library/mixes`); headings visíveis removidos (h1 invisível mantido).

- [x] Explorar direto: sem h1/sub visíveis, sem h2/sub por seção;
  "ver tudo" virou link `<a>` (sublinhado só no hover); setas andam
  exatamente um cartão (medido no DOM).
- [x] Specs biblioteca (refs → Talune): 5 specs em talune-core/docs/specs
  (auto-sync, vídeos salvos, fila offline, cache-first, pede-wire-1.23)
  + marcas em library.md. Achados: auto-sync bloqueado (banco único
  por máquina, sem user id no root); save de mix contradiz sync.
- [x] Headings: Explorar volta com h2/sub (era bug ter tirado tudo);
  Feed e demais páginas sem título/sub visíveis (h1 invisível).
  (agente caiu no fim; finalizei: CHANGELOG fundido + 1263 testes)
- [x] Volume: aplica durante o gesto (throttle 75 ms); popup só com o
  trilho; clique no ícone com popup aberto = mudo. (Meta/Muse;
  Luciana falhou 2x com "Claude turn failed")
- [x] Coleção funciona (Meta/Muse, lendo specs): Feed tinha rota — era
  dado do engine real (msg amigável p/ unsupported_method); loading
  eterno era retry em loop no $effect; vazio era falta de sync →
  primeiro sync automático ao abrir a Coleção + botão "Atualizar".
  (1293 testes)
- [x] Hero capa do mix (molde local p/ item do histórico) + popup de
  volume (fecha ao sair, sem %, CSS opacity/transform). (1302 testes)
- [x] Coleção visual+ação (Luciana): fotos de artista e capas (molde
  local, estática), tabela de Músicas como playlists, ♥ salva de
  verdade (`library_save/remove` no shell) + ♥ na pill, sorts por tipo
  como a ref, sem "Ver todas as coleções", "Tocados recentes" na
  sidebar, Atualizar secundário, banco-primeiro sem esvaziar. (1367)
  Gaps: coluna Álbum e data por faixa (SQLite tem, contrato não
  devolve); ♥ inicial sem `saved`.
- [x] Filtro da busca (Meta/Muse): selo Tudo era `<span>` morto — virou
  botão que alterna escopo e refaz a busca; limit 20/sort/filters seguem
  pendência de contrato. Volume instantâneo: `aoSoltar` descarrega o
  pendente (`confirmarVolume`); throttle 75 ms mantido (IPC round-trip).
  (1414 testes)
- [x] Biblioteca sem capa (Meta/Muse, core+cliente): core normaliza
  traço→barra no mapeamento (`cover_image_id`, vale p/ query,
  recentAlbums e busca library); cliente dá capa ao Histórico da fila.
  Gaps: sync descarta capa-URL; validar em runtime. (1405 testes)
- [x] Capas da sidebar (Meta/Muse): `imageId` da biblioteca vem com
  traço cru e o esquema só aceita barra — `urlDaCapa` normaliza
  (espelha o contrato); recents abaixo da Coleção/acima das Playlists;
  glifo sob a capa na falha. (1404 testes)
- [x] Recentes hidratam no play: toque no `started` (ordena sem contar;
  `play_count`/history/scrobble seguem 30s) + evento; sidebar assina e
  refaz sozinha. Tradeoff: pular faixas deixa origem no topo com conta
  baixa (documentado). (cliente 1421 + core verde)
- [x] Trilho do volume: polegar dentro da via (mesma caixa do fill);
  0/50/100 conferem nos dois eixos. (Meta/Muse, 1397 testes)
- [x] Fila aside de volta (coluna + overflow clip + scrollTop escopado,
  sem scrollIntoView) + popup do player acima da fila (tokens de
  camada). (1383 testes)
- [x] Fila sem glitch (overlay fixo, sem mover coluna) + Explorar sem
  "nesta página" + Home só pessoal (`for_you` sem `pages/home`, no
  core). (cliente 1302 + core 741, tudo verde)
- [x] Sync 404 (`users//favorites`): id vinha "" do root; agora core
  resolve `uid` do token (`with_session_api`), vazio = `unauthorized`
  sem rede + validação do trecho da URL. (core 449 testes ok)
- [ ] Pendências do lote: commits deste lote; Feed em runtime (página
  existe, gates verdes — confirmar o que "não funciona" contra o
  engine real); Antigravity (indisponível na tentativa); auto-sync +
  botão rebaixado (só recomendado); accent nos 4 tiers?; rótulo
  "Mixes e rádios".
- [x] Coleção em carrosséis: 5 trilhos sem título visível
  (aria-label + "Ver tudo em …"), ver-mais → `/library/:grupo/tudo`,
  ordem de adicionado, Mixes linkado. (Meta/Muse)
- [ ] Sincronizar biblioteca: ref android OpenTune instalada
  (labs, Apache-2.0) + spec labs/docs/biblioteca-refs.md. Veredito:
  nenhuma ref tem botão como caminho primário; recomendação = auto-sync
  no login/abertura + botão rebaixado a "Atualizar" (NÃO implementado).
- [ ] Windows: ícones herdam accent (implementado, sem build Windows).

## Revisão das 14 specs (2026-11-10, 14 haikus em paralelo)

- [x] v1.21 (mixes): conforme. Menor: capability anunciada sempre.
- [x] v1.20 (history/recentAlbums): conforme, sem conflito com 1.22.
- [x] search-scope: core pronto; cliente só envia query+scope (limit 20
  fixo); genre morto; sem paginação/seed.
- [x] library-query: aderente; spec desatualizada (downloaded, previous
  ≤3s, dispatch "planejado").
- [x] recents-by-origin: implementado; schema é v8, não v6; pausa conta
  nos 30 s; hero cai no TIDAL se origem for mix/rádio/busca.
- [x] historico-faixas: implementado + restore pausado no boot; spec
  desatualizada (pede recentTracks, superada pela 1.20).
- [x] guest-feeds: implementado; divergência: vibe UPLOADS do v1 seria
  anunciada mas a home recusa; UI não consome `feeds` (abas fixas).
- [x] album-review-credits: core+protocolo prontos; CLIENTE NÃO CONSOME
  → falta tela de sobre/créditos no Detail.
- [x] artist-enrichment: core pronto (inclui save/remove, spec
  desatualizada); cliente sem botão seguir/saved; similares/vídeos
  genéricos.
- [x] colecao-mixes: conforme; falta gating por capability no menu;
  cabeçalho da spec diz wire 1.20.
- [x] media-content: imagens ok; falta pausa da capa animada fora de
  tela, molde 16:9 (vídeos sem miniatura), rota de perfil, titleColor.
- [x] queue-shuffle-scope: core NÃO implementado (protocolo aceita e
  ignora scope; CLI tem versão local); cliente limita lista em 100.
- [x] home-personalized: implementado com divergências (for_you para no
  1º 2xx mesmo vazio; dedupe por seção; 24 seções, não 12); rádios
  aparecem como mix e podem não abrir.
- [x] progressive-buffer: não implementado, confirmado; §2 desatualizada
  (AAC, Streaming default no engine do cliente).
- Docs defasados: project-map (minor 11), ADR 0003 (1.21/0.19.0, hoje
  1.22/0.20.0), CHANGELOG do protocolo ([Unreleased] contraditório
  sobre scope).

## Extras que entraram no caminho

- [x] Play usa sempre o ícone fill (`bxf bx-play`).
- [x] Fila 6a (cliente): DnD + Alt+setas via `queue_set`, sem borda, sem
  duração, sem números, atual no topo com histórico acima, limpar-e-fechar,
  fila acima da barra do rodapé, setas iguais às do nav.
- [x] 6b/6c (wire 1.20): `library.history` + `library.recentAlbums`;
  cliente consome os dois; Adições recentes virou grade única de capas.
