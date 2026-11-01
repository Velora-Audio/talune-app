# 10 — Atalhos e input do tidalfast canônico

Nomes: `Cmd` no macOS, `Ctrl` fora. Fonte primária `src/ui/keys.rs:18-267`; lista = diálogo Shortcuts `shortcuts()`.

## 10.1 Teclado global

| Atalho | Ação | Bloqueado quando | Fonte |
|---|---|---|---|
| Space | Play/pause | campo de texto com foco (vira espaço digitado) | `keys.rs:83,281-300` |
| Ctrl+← / Ctrl+→ | Previous / Next | campo de texto com foco | `keys.rs:86-87` |
| Ctrl+↑ / Ctrl+↓ | Volume ±5 | campo de texto com foco | `keys.rs:88-89` |
| Shift+← / Shift+→ | Seek ∓10 s | digitando (`typing`) | `keys.rs:102-103` |
| M | Mute | digitando | `keys.rs:104` |
| S | Toggle shuffle | digitando | `keys.rs:105` |
| R | Cycle repeat | digitando | `keys.rs:106` |
| Q | Show queue | digitando | `keys.rs:107` |
| L | Show lyrics | digitando | `keys.rs:108` |
| B | Like/unlike da faixa atual | digitando ou sem faixa | `keys.rs:112-117` |
| / ou Ctrl+F | Focus search | — (macOS também mostra `Cmd+F or /`) | `keys.rs:53,109,217-225` |
| Ctrl+B | Show/hide sidebar | — | `keys.rs:15,54` |
| Alt+← / Alt+→ | Back / Forward | campo de texto com foco | `keys.rs:84-85` |
| Ctrl+H (macOS: Ctrl+Shift+H) | Home | — | `keys.rs:62-70` |
| Ctrl+L | Tracks (LikedSongs) | — | `keys.rs:71` |
| Ctrl+Shift+A | Ir ao artista atual | — (vira no-op sem faixa) | `keys.rs:33-37,120-136` |
| Ctrl+Shift+B | Ir ao álbum atual | — | `keys.rs:38-42,120-136` |
| Ctrl+, | Settings | — | `keys.rs:55` |
| Ctrl+/ ou ? | Diálogo Shortcuts | — | `keys.rs:72-76,92-101` |
| Ctrl+W | Close window | — | `keys.rs:59` |
| Ctrl+Q | Quit | — (macOS: Cmd+Shift+Q é do SO/Log Out) | `keys.rs:16,56,33-52` |
| Ctrl+Shift+Q (não-macOS) | Toggle queue panel | — | `keys.rs:47-51` |
| Cmd+U (só macOS) | Toggle queue panel | — | `keys.rs:45` |
| Esc | Fecha diálogo → sai lyrics fullscreen → fecha now-playing → limpa seleção → cancela drag | — (cascata) | `keys.rs:152-160`; `widgets.rs:2164-2171`; `collection.rs:2624` |

## 10.2 Zoom (texto em Settings; sem atalho próprio em `keys.rs`)

| Atalho | Ação | Fonte |
|---|---|---|
| Ctrl+Plus / Ctrl+Minus; Cmd+Plus / Cmd+Minus no macOS | Zoom ±0.1 (0.5–2.5) em qualquer lugar | `ui/settings.rs:868-882` (label); aplicado via `set_zoom_factor`, `keep_zoom` |
| Ctrl+0 / Cmd+0 | Reset zoom | `ui/settings.rs:868-882` (label `WIP`: handler dedicado `não observado` em `keys.rs`; zoom persistido em `settings.zoom`) |

## 10.3 Lista de faixas (contexto tabela)

| Atalho/evento | Ação | Condição | Fonte |
|---|---|---|---|
| Ctrl+A | Select all | sem texto/dialog; só linhas com URI | `collection.rs:2704-2768` |
| Plataforma Cut/Copy/Paste (Ctrl+X/C/V) | Cut copia+remove da playlist editável; Copy copia links; Paste adiciona links | playlist editável p/ Cut/Paste; diálogo aberto ou popup inibem | `collection.rs:2730-2800` |
| Delete (macOS: +Backspace) | Remove da playlist | playlist editável + seleção + sem popup | `collection.rs:2754-2784` |
| Shift+↑ / Shift+↓ | Estende/encolhe seleção | sem popup aberto | `collection.rs:2813-2818`; `keys.rs:196-198` |
| ↑ / ↓ | Navega linhas (ordem visual) | foco em linha; segue após scroll | `collection.rs:2805-2819` |
| Enter / Space em linha focada | Ativa a linha | Space fora de linha = play/pause global | `collection.rs:6042`; `keys.rs:398-434` |
| Esc com seleção | Limpa seleção | — | `collection.rs:2624` |

## 10.4 Mouse

| Gesto | Ação | Escopo | Fonte |
|---|---|---|---|
| Botão Extra1 / Extra2 | Back / Forward | global | `keys.rs:139-151` |
| Middle-click + mover | Autoscroll da lista | só Linux e com switch ligado; off default (conflita com paste) | `settings.rs:389-391`; `ui/settings.rs:1341-1354` |
| Arrastar janela compacta | Move via top 30pt ou capa | modo compacto | `ui/compact.rs:193-202` |
| Click/drag na barra de progresso | Seek; scrub gira fundo Blur 180°/faixa | player bar, compacta, now-playing | `ui/compact.rs:530-553`; `ui/player_background.rs:174-182` |
| Duplo-clique no gráfico EQ | Zera banda (graphic) / adiciona banda (parametric) | card Equalizer | `ui/equalizer.rs:210-231` |
| Arrastar handle do gráfico EQ | Freq (x) + ganho (y) | card Equalizer | `ui/equalizer.rs:232-260` |
| Wheel sobre banda paramétrica | Q (×1.1 por 40px scroll) | hover + banda selecionada | `ui/equalizer.rs:262-281` |
| Wheel/trackpad horizontal | Scroll listas/carrosséis; carrega mais perto do fim (<900px) | views com scroll | `ui/activity.rs:1054-1059`; `ui/widgets.rs:602-612` |

## 10.5 Drag & drop

| Origem → destino | Payload | Efeito | Fonte |
|---|---|---|---|
| Card capa/título (home, artista, busca, biblioteca) → playlist/sidebar | `DragContext{uri,title,image}` via Primary-drag | Adiciona à playlist; chip fantasma segue cursor | `ui/widgets.rs:2145-2230`; `ui/home.rs:675`; `ui/artist.rs:1085` |
| Linha de faixa → playlist/posição | `DragTrack` | Reordena ou adiciona | `ui/widgets.rs:2173-2185`; `ui/queue.rs:121-128` |
| Linha sidebar → sidebar | `DragEntry` | move/pin playlist/pasta | `ui/sidebar.rs:238-300`; `ui/widgets.rs:2179-2181` |
| Arquivo OS → janela | `dropped_files` (dev-script/teste) | Uploads/releases (`WIP`: handler de import por drop `não observado` fora de testes) | `dev_script.rs:118` |
| Esc durante drag | Cancela: `clear_payload` | qualquer drag ativo | `ui/widgets.rs:2164-2171` |

## 10.6 Clipboard

| Origem | Conteúdo | Fonte |
|---|---|---|
| Copy songs (menu/Ctrl+C) | Links `tidal:track:<id>`, um por linha | `app.rs:24066-24117` |
| Copy link (menus card/faixa/upload) | URL/URI canônica | `ui/menus.rs:462`; `uploads.rs:712,1059` |
| Paste em playlist editável | `PasteSongs{playlist_id,text}`; resolve por URI, pendentes em `pending_pastes` | `app.rs:10462-10524`; `collection.rs:2798-2800` |
| Sem link de música | Toast `The clipboard has no TIDAL song links` | `app.rs:10483,24195-24209` |
| Plugin | `clipboard.readText` = último texto copiado aqui; write exige gesto do usuário | `plugins/luna_host.rs:199-201,519-525`; `luna/runtime.rs:1385-1395` |

## 10.7 Contextos e foco

| Regra | Detalhe | Fonte |
|---|---|---|
| Campo de texto com foco | Space, Ctrl/Cmd+setas, Alt+setas viram edição; mostra caret, não dispara player/nav | `keys.rs:79-90,281-300,307-394` |
| Digitando (qualquer foco de input) | Letras únicas (M/S/R/Q/L/B) e Shift+setas suspensos | `keys.rs:22,91-110` |
| Linha focada (não-texto) | Space = play/pause; Enter = ativa controle; setas player/nav voltam | `keys.rs:398-434` |
| Diálogo aberto | Lista ignora Cut/Copy/Paste/Delete | `collection.rs:2713`; `dialogs` via `app.dialog` |
| Popup/menu aberto | Delete e navegação de linhas suspensos | `collection.rs:2727-2729,2809` |
| Filtro playlist aberto | ↑/↓/Enter navegam resultados, não a página | `ui/widgets.rs:1082-1106` |
| Anel de foco | `focus_ring`: stroke `selection` + expand 2, `scroll_to_me` ao ganhar foco | `theme.rs:797-809` |
| Destaque por teclado | `keyboard_driven`: último input key vs click decide highlight | `ui/widgets.rs:1361-1380` |
| Tooltip | `tooltip_delay` 0.4 s | `theme.rs:454` |
