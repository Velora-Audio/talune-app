# 11 — Tokens visuais e componentes do tidalfast canônico

Fonte tema: `src/theme.rs`; widgets: `src/ui/widgets.rs`; motion: `src/motion.rs`; fundo: `src/ui/player_background.rs`.

## 11.1 Cores (`Palette`, `src/theme.rs:9-267`)

Dark (`Palette::dark`, `theme.rs:196-220`): `window #000000`, `panel #0a0a0c`, `surface #18181b`, `hover #202024`, `active #2a2a2e`, `outline #26262b`, `text #ffffff`, `secondary #8c8c8c`, `dim #79777f`, `accent #33ffee`, `accent_hover #7dfff4`, `on_accent #000000`, `danger #ff6b7a`, `warning #ffd432`, `overlay #18181b`, `shadow black a160`.

Light (`theme.rs:224-247`): `window #f5f5f7`, `panel #ffffff`, `surface #ededf0`, `hover #e2e2e6`, `active #d5d5da`, `outline #dbdbe0`, `text #0a0a0b`, `secondary #55555c`, `dim #6e6e76`, `accent #00786e`, `accent_hover #006259`, `on_accent #ffffff`, `danger #d02f45`, `warning #8a6600`, `overlay #ffffff`, `shadow black a50`.

Derivados fixos (Dark TIDAL; Light usa surface/outline): `chip rgba(40,40,40,.75)` (`theme.rs:94-100`); `nav_hover #141414` (`103-109`); `nav_selected white a38` (`112-118`); `tertiary white a77` (`123-129`); `hairline white a20` (`132-138`); `menu_bg #2d2d2d` (`145-150`); `menu_hover white a38` (`153-159`); `menu_secondary #afafb6` (`176-182`); `search_popup #171717` (`187-193`); `primary_fill text (hover −14%)`, `on_primary window` (`79-90`). Bordas menu: none Dark / 1px outline Light (`167-173`). `tint_from_art`: alvo L 0.30 dark / 0.72 light (`250-267`). `themed/own_surfaces`: temas raiz `--wave-*` mantêm superfícies TIDAL (`28-38`).

## 11.2 Tipografia (`theme.rs:300-330,424-433,619-653`)

Face: Hanken Grotesk variável (4 pesos), escala 1.03, `wght` Regular 500 / Medium 600 / SemiBold 700 / Bold 800 (`hanken_weight`). Fallback: Inter p/ grego/cirílico, NotoEmoji, faces do SO por script. `TextStyle`: Small 11.5, Body 14, Button 14, Heading 22, Mono 13. Uso: título Settings 28 headline; seção `semibold 16`; tabs `semibold 14`; linha setting `regular 13–14`; menu `semibold 12`; badge E `bold 10`; gráfico EQ `regular 10.5–11.5`; chip `medium 13`; pill `semibold 13`. Dígitos Hanken tabulares. RTL via `bidi` com elipse na ponta de leitura.

## 11.3 Espaçamento e layout (`theme.rs:434-457`; `widgets.rs:15-25,5262-5359`)

`item_spacing 8×6`, `button_padding 12×6`, `interact 40×28`, `menu_margin 6`, `window_margin 16`. Coluna settings 816 (`ui/settings.rs:216`). Card settings: margem-x 16, pad-y 16, borda 1 `setting_card_line`, raio 16, gap 48 após seção; título seção indent 16 + gap 17 (`ui/settings.rs:179-213`). Track: `CARD_WIDTH 204`, `CARD_ART 204`, `CARD_GAP 16`, `CARD_MIN_WIDTH 170`, `CARD_TEXT_HEIGHT 52`, `PAGE_PADDING 24`. Scroll: barra 8, flutuante 6, alça mín 28, margens 3/2, opacidades 0/0.55/0.85, `foreground_color`.

## 11.4 Raios, tamanhos, sombras

Raios: `RADIUS 8`, `RADIUS_SMALL 4` (`theme.rs:270-271`); menu 12, settings card 16, pill settings 14, slider pill 14, badge E 4, swatch fundo 10 (anel 13), card capa variável, menu row 9, `window_corner radius+2`. Tamanhos: `ROW_HEIGHT 56`, `COMPACT_ROW_HEIGHT 48`, `PLAYER_BAR_HEIGHT 88`, `SIDE_PANEL_MIN_WIDTH 280` (fila e letras dividem borda), `TOP_BAR_HEIGHT 56`, inset macOS 28 (`theme.rs:272-298`); menu item 42, largura menu 192–312, inset 4; combo settings 200–260; switch `42×26` knob 18 (`widgets.rs:5222-5260`); picker fundo `PICKER_WIDTH` 166, swatch 72×48 (`player_background.rs:528-534`); cover avatar 56, logo About 40; EQ graph 760×190, slider 30×118; spinner 16–20; toast máx 3 (`app.rs:34`). Sombras: janela `[0,6]/24/black160`, popup `[0,4]/16`, menu `[0,4]/20/black77`, update `[0,10]/40`, cover dark `[0,10]/28/black120`.

## 11.5 Estados

Hover: tint/icon 0.15–0.2 s (`motion::tidal::ICON/HOVER`); player icon escala 1.1; pill pressionada 0.97; card play 0.9 (`theme.rs:817-900, motion.rs:123-155`). Linha menu: fill instantâneo (`transition all 0s`); settings row hover `surface×0.6` raio 12. Desabilitado: opacidade 0.5 (`widgets.rs:1209`). Foco: anel + auto-scroll (`theme.rs:797-809`). Seleção nav: `nav_selected`; menu check `accent` à direita. Loading: `spinner` 1.2 rev/s arco 250° (`theme.rs:1279-1297`); skeleton shimmer 30fps; `circle_spinner` no play. Toasts 3 máx. `ANIMATION_TIME 0.15`; transições `tidal::{TAB,PILL,KNOB,HEADER 0.1–0.2, NOW_PLAYING 0.4, SIDEBAR 0.3, PANEL 0.5+0.05, DIALOG 0.2, TOAST 0.5, CONTENT 0.4, LYRICS_LINE, REVEAL 0.08}` (`motion.rs:15,123-192`). Budget: `Normal` 33 ms, `Saver` ×2, `Background` nada; `ambient_frame_every` p/ drifts (`theme.rs:1250-1277`; `power.rs:16-35`). Reduced-motion: congela spin/drift (`player_background.rs:285`; `theme_motion.rs:189-216`).

## 11.6 Widgets custom (`theme.rs` + `ui/widgets.rs`)

| Widget | Anatomia | Fonte |
|---|---|---|
| `icon_button` / `player_icon_button` | frameless, `size+12` hit, tint hover, anel foco, tooltip | `theme.rs:818-888` |
| `circle_button` | disco sobre parent (não captura; clique passa), fill fade, shrink 0.9, Enter/Space ativa | `theme.rs:942-1001` |
| `pill_button` | pílula primária fill texto / outline dim→text, shrink 0.97 | `theme.rs:1037-1104` |
| `soft_button` (+`dismiss` vira X) | pílula surface→hover, ícone 15 opcional, ativa inverte | `theme.rs:1107-1211` |
| `spinner`, `circle_spinner` | arco 250° / disco com spinner | `theme.rs:1005-1033,1279-1297` |
| `text`, `link`, `section_title`, `subtle` | 1 linha truncada; link sublinha hover + hand | `theme.rs:1300-1375` |
| `switch` | 42×26 knob 18, label acessível | `widgets.rs:5222-5260` |
| `setting_row[_sized]`, `setting_card` | texto esq + controle 260 dir; quebra abaixo se <140; separador hairline | `widgets.rs:5262-5359` |
| `search_field`, `tidal_combo_style`, `combo_chevron`, `chips` | pill busca; combo estilizado; chips seleção | `widgets.rs:5097-5217,5372-5410,4839` |
| `quality_choice` | radio custom: círculo + nome 14/600 + detalhe 12/500, h 42 | `ui/settings.rs:2245-2296` |
| `cover`, `playing_cover` | crop center, placeholder surface + ícone dim, hold 2 s troca | `widgets.rs:27-39,344-408` |
| `menu_frame/row/icon_row/submenu/separator`, `playlist_picker` | card #2d2d2d r12 inset 4; linha 42; filtro + ↑↓Enter | `widgets.rs:961-1179` |
| `track_row` | 48 (compact 48/54 opt), nº/capa/álbum/add-by/add/heart/duração/more por largura | `widgets.rs:1286-1446` |
| `drag_ghost`, `explicit_badge E`, `upload_badge`, `quality_pill` | chip cursor op.9; quadrado E 16 r4; seta upload; selo qualidade | `widgets.rs:2173-2258` |
| `player_background::picker` | 2 swatches + legenda; anel 2px + gap no ativo | `player_background.rs:540-605` |
| `empty_state`, `size_label`, `skeleton` | estado vazio ícone+título+corpo; bytes ou placeholder | `widgets.rs:4626` |

## 11.7 Ícones (`theme.rs:655-780`)

Lucide (`lucide "…"`) + próprios em `assets/icons/` (prefixo `tidalfast-icon-`). Transporte: Play/Pause (+Filled), SkipBack/Forward (+Filled), Repeat/Repeat1, Shuffle, Volume/Volume1/Volume2/VolumeX, Speaker. Navegação: ArrowLeft/Right/Up, Chevron*, House, Search, Library, Compass, Radio, Music, Disc, ListMusic/Plus/Video, QueueLines, Videos. Ações: Plus/Minus, Check, X, Pencil, Trash, Copy, Download/Upload, Share, ExternalLink, Pin/PinOff, Heart/HeartFilled, Bookmark, Bell, Settings, Ellipsis, Info, Refresh, Expand/Shrink, PictureInPicture, LyricsSync, MessageSquareQuote, Mic, AudioLines, Sparkles, Star, Tag, Trophy, TrendingUp, Calendar, Clock, User/Users, Globe, Link, Lock/LockOpen/LogOut, Code, Zap, Ban, CircleAlert/Check/X/Play/Plus, Loader, LayoutGrid/List, Grid, Gamepad, Car, Cast, Monitor/Laptop/Tablet/Smartphone/Watch/Tv, Headphones, Collection, FolderPlus, ListEnd, Square/SquareE/SquarePlay, WifiOff, Moon, Sun. Tamanhos: menu 16, linha 15–16, player 20–32 (×1.1 hover), capa 42% (12–64), badge 16.

## 11.8 Fundo do player e scrim (`ui/player_background.rs`)

Blur: textura 256 `LyricsBackdrop`, quadrado `1.6 vmax × escala`, rotação 6°/s, boost 5× decay quadrático 1.5 s, coast +30° ease-out 1.5 s, scrub 180°/faixa, escala 1.18↔1.26 (1.2 s), crossfade 0.65 s, 30 fps só visível+mudando, saturate 1.3, base `#121214`. Color: tinta `vivid` (maior canal→190) + crossfade. Scrim: radial 120%×100% em (50%,38%) + linear 6 paradas, malha 13×13. Respeita `reduced motion` e janela minimizada/oculta.
