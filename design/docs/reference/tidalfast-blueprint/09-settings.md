# 09 — Settings do tidalfast canônico

Abas: `General`, `Playback`, `Downloads`, `Account`, `About`. Coluna 816 centralizada, filtro global por título/descrição. Fonte UI: `src/ui/settings.rs`; defaults: `src/settings.rs:579-677`; chaves JSON = nomes snake_case dos campos.

## General → Appearance — `src/ui/settings.rs:838-986`

| Rótulo | Controle | Valores | Default | Efeito | Fonte |
|---|---|---|---|---|---|
| Theme | ComboBox | Dark, Light, System | `theme`: Dark | `Action::SetTheme`; segue desktop em System (Linux) | `settings.rs:77-84,597`; `ui/settings.rs:924-962` |
| Player background | Picker 2 swatches 72×48 | Color, Blur | `player_background`: Blur | Fundo do now-playing view | `settings.rs:125-145,601`; `ui/settings.rs:964-986`; `ui/player_background.rs:1-22` |
| Language | ComboBox | System + locales (`LOCALES`) | `language`: System | `Action::SetLanguage`; texto sem tradução fica em inglês | `settings.rs:167-206,598`; `ui/settings.rs:987-994,2301-2339` |
| Colour from album art | Switch (só macOS) | on/off | `accent_from_art`: true | Tinge só notch player | `settings.rs:600`; `ui/settings.rs:997-1017` |
| Interface zoom | Botões +/−, rótulo % | 0.5–2.5 passo 0.1 | `zoom`: 1.0 | `set_zoom_factor` imediato; `keep_zoom` por frame | `settings.rs:648`; `ui/settings.rs:1018-1047`; `app.rs:3680` |
| Use Tidalfast's title bar | Switch (Linux/Win com controles) | on/off | `custom_titlebar`: false | `Action::SetCustomTitlebar`; recria janela sem moldura nativa | `settings.rs:649`; `ui/settings.rs:1048-1062` |
| Animated covers | Switch | on/off | `animated_covers`: false | Toca capas animadas mudas; off chama `stop_all` | `settings.rs:616`; `ui/settings.rs:1063-1084` |
| Audio metadata | Switch | on/off | `audio_metadata`: false | Colunas BPM/key nas listas | `settings.rs:604`; `ui/settings.rs:1087-1105` |
| Hide Uploads tab | Switch | on/off | `hide_uploads_tab`: false | Some aba Uploads do Home | `settings.rs:605`; `ui/settings.rs:1106-1124` |
| Show collection in sidebar | Switch | on/off | `collection_in_sidebar`: false | Coleção como linhas da sidebar em vez de flyout | `settings.rs:606`; `ui/settings.rs:1125-1143` |

## General → Window and tray — `src/ui/settings.rs:1147-1244`

| Rótulo | Controle | Valores | Default | Efeito | Fonte |
|---|---|---|---|---|---|
| Keep music playing when the window closes | Switch | on/off | `keep_playing_in_background`: false | Fecha esconde no tray; Quit via menu/Ctrl+Q | `settings.rs:435`; `ui/settings.rs:1192-1203` |
| MacBook notch widget | Switch (só macOS) | on/off | `mac_notch_widget`: false | Widget Now Playing no notch | `settings.rs:445`; `ui/settings.rs:1230-1243` |
| Launch at login | Switch (se `autostart::supported`) | on/off | `launch_at_login`: false | `autostart::sync` no boot | `settings.rs:438`; `ui/settings.rs:1204-1216` |
| Start minimized | Switch (se suportado) | on/off | `start_minimized`: false | Janela abre minimizada no login | `settings.rs:439`; `ui/settings.rs:1217-1229` |

## General → Plugins (TidaLuna) — `src/ui/settings.rs:1246-1283`

| Rótulo | Controle | Valores | Default | Efeito | Fonte |
|---|---|---|---|---|---|
| Enable TidaLuna plugins | Switch + botão Manage | on/off | `plugins.luna_enabled` (ver `plugins::PluginSettings`) | Off descarrega e mantém instalados | `ui/settings.rs:1258-1282` |

## General → Advanced (colapsada; abre com filtro) + Proxy — `src/ui/settings.rs:1295-1482`

| Rótulo | Controle | Valores | Default | Efeito | Fonte |
|---|---|---|---|---|---|
| Middle-click autoscroll | Switch (só Linux) | on/off | `middle_click_autoscroll`: false | Arrastar com botão do meio rola lista | `settings.rs:617`; `ui/settings.rs:1341-1354` |
| TIDAL client (ID, secret, Browser PKCE Max) | 3 TextEdit (secret com password) | texto livre | `tidal_client_id/secret/pkce`: `""` | Vale no próximo sign-in; built-in quando vazio | `settings.rs:406-413`; `ui/settings.rs:1355-1396` |
| Proxy Mode | 4 soft_buttons | Off, System, HTTP, SOCKS5 | `proxy_mode`: System | Off ignora env; System usa env+OS; Manual exige host+porta; Apply valida | `settings.rs:221-252,671`; `ui/settings.rs:1418-1440` |
| Proxy host/port/user/pass | Form manual | host 1–253 chars, porta 1–65535 | `""` | `proxy_config()`; senha no credential store, nunca no JSON | `settings.rs:542-557,858-877`; `ui/settings.rs:1442-1459` |
| Apply settings / status | Pill + nota | — | — | Aplica ou mostra `Using the system proxy.` / `Not using a proxy.` | `ui/settings.rs:1460-1482` |

## Playback → Audio quality — `src/ui/settings.rs:446-546`

| Rótulo | Controle | Valores | Default | Efeito | Fonte |
|---|---|---|---|---|---|
| Streaming quality | 4 radio rows | Low (AAC 96k), High (AAC 320k), Lossless (16/44.1), Max (até 24/192) | `tidal_quality`: LOSSLESS | `Action::RestartEngine`; Max exige login Max | `settings.rs:416,624`; `ui/settings.rs:449-506` |
| Adaptive streaming | Switch | on/off | `adaptive_streaming`: true | Cai qualidade no gargalo, volta ao recuperar; downloads mantêm | `settings.rs:423`; `ui/settings.rs:507-526` |
| Bit-perfect (exclusive mode) | Switch + `audio_output::details` | on/off | `bit_perfect`: false | Exclusivo por faixa; desliga EQ/normalização/crossfade; volume vira hardware | `settings.rs:347,595`; `ui/settings.rs:527-545`; `ui/audio_output.rs:143-250` |
| Sample rate conversion (dentro de details, sem bit-perfect) | 4 soft_buttons | Same as TIDAL, Standard, High, Best | `resampler_quality`: System (+flag `chosen`) | System converte no OS; demais convertem interno; migração high→System | `settings.rs:298-318,519-525`; `ui/audio_output.rs:167-228` |
| Release the device when paused (só bit-perfect) | Switch | on/off | `release_device_when_paused`: true | Libera device pausado p/ outros apps | `settings.rs:517`; `ui/audio_output.rs:229-249` |

## Playback → Video quality — `src/ui/settings.rs:548-576`

| Rótulo | Controle | Valores | Default | Efeito | Fonte |
|---|---|---|---|---|---|
| Video quality | Radio rows | Auto + níveis `VideoQuality::ALL` | `video_quality`: default engine | Auto = melhor que cabe na janela | `settings.rs:528`; `ui/settings.rs:556-575` |

## Playback → Playback on this computer — `src/ui/settings.rs:600-817`

| Rótulo | Controle | Valores | Default | Efeito | Fonte |
|---|---|---|---|---|---|
| Status | Linha + Reconnect/Try again | Ready, Connecting, Unavailable, Not signed in | — | `Action::RestartEngine` | `ui/settings.rs:578-599,675-692` |
| Normalize volume | Switch | on/off | `normalisation`: false | ReplayGain; suja flag playback→exige Apply | `settings.rs:326`; `ui/settings.rs:693-705` |
| Crossfade | Slider 0–max passo 0.5 + caixa (`Off`/`N.N s`) | 0–MAX_CROSSFADE_MS | `crossfade_ms`: 0 | Desabilitado com bit-perfect; 0 = gapless | `settings.rs:351`; `ui/settings.rs:706-739` |
| Output device | ComboBox assíncrono | System default + nomes | `audio_device`: None | `Action::OutputDeviceChanged`; lista em thread | `settings.rs:328`; `ui/settings.rs:740-742,2069-2112` |
| Report plays to TIDAL | Switch | on/off | `report_plays`: true | Envia play log p/ histórico/recomendações | `settings.rs:458`; `ui/settings.rs:743-752` |
| Autoplay | Switch | on/off | `autoplay`: true | Continua similar ao fim da fila | `settings.rs:326`; `ui/settings.rs:753-759` |
| Gapless playback | Switch | on/off | `gapless`: true | Sem silêncio entre faixas | `settings.rs:327`; `ui/settings.rs:760-764` |
| Output buffer (só Windows) | 3 soft_buttons | 50, 100, 200 ms | `audio_buffer_ms`: `sink::DEFAULT_BUFFER_MS` | Mais buffer = menos cliques; menos = resposta | `settings.rs:333,589`; `ui/settings.rs:782-798` |
| Allow explicit content | Switch | on/off | `allow_explicit`: true | Off esmaece E e pula na fila | `settings.rs:363`; `ui/settings.rs:765-776` |
| Allow AI content | Switch | on/off | `allow_ai`: false | Off esmaece AI e pula na fila | `settings.rs:368`; `ui/settings.rs:777-781` |
| Apply and restart playback | Pill + nota / `Playback settings applied.` | — | — | Aplica dirty de normalização/crossfade/device/autoplay/gapless/buffer/cache | `ui/settings.rs:799-816` |

## Playback → Blocked — `src/ui/settings.rs:820-836`

| Rótulo | Controle | Valores | Default | Efeito | Fonte |
|---|---|---|---|---|---|
| Blocked | Botão View | — | — | `Action::ShowBlocked` | `ui/settings.rs:826-835` |

## Playback → Equalizer — `src/ui/settings.rs:1484-1531` + `src/ui/equalizer.rs`

| Rótulo | Controle | Valores | Default | Efeito | Fonte |
|---|---|---|---|---|---|
| Equalizer on/off | Switch | on/off | `eq_on`: false | `Action::ToggleEq`; bypass com bit-perfect | `settings.rs:487,650`; `ui/settings.rs:1514-1526` |
| View | 2 soft_buttons | Graphic, Parametric | `eq_mode`: Graphic | Troca sliders↔bandas | `settings.rs:493`; `ui/equalizer.rs:93-110` |
| Graph 760×190 | Arrastar handle; duplo-clique zera/adiciona; wheel = Q | gráfico ±RANGE_DB, paramétrico até ±PARAMETRIC | — | `SetEqBand/SetEqBands` | `ui/equalizer.rs:154-386` |
| Preamp | Slider ±12 dB passo 0.1 + Automatic | −12…0…+12 | `eq_preamp_db`: 0.0; `eq_auto_preamp`: false | Auto = −pico máximo | `settings.rs:489,499`; `ui/equalizer.rs:398-452`; `eq.rs:38-59` |
| Headphone crossfeed | 4 soft_buttons | Off, Light (650Hz/9.5dB), Medium (700/6), Strong (700/4.5) | `eq_crossfeed`: Off | Mistura graves L/R | `settings.rs:501`; `ui/equalizer.rs:455-488`; `eq.rs:168-204` |
| Graphic bands | 10 sliders verticais | 60,170,310,600,1K,3K,6K,12K,14K,16K Hz ±12dB | `eq_bands_db`: `[0.0;10]` | Presets Winamp (18 + 8 cena = 26) via chips | `eq.rs:39-41,732-841`; `ui/equalizer.rs:490-514` |
| Parametric bands | Grid tipo/freq/ganho/Q + Add band (máx 20) | Peak/LowShelf/HighShelf/LowPass/HighPass/Notch/BandPass/AllPass; 10–22000 Hz; ±24 dB; Q 0.1–24 | `eq_bands`: `[]` | 6 presets paramétricos; import APO/AutoEQ | `eq.rs:49-54,68-119,860-895`; `ui/equalizer.rs:516-633` |
| Your presets | Field + Save/Rename/Delete + chips | nome livre | `eq_presets`: `[]` | Snapshot por nome | `settings.rs:504`; `ui/equalizer.rs:635-717` |
| Equalizer APO / AutoEQ profiles | Textarea + Import/Copy as APO | texto perfil | `eq_ui.import_text` (volátil) | Import/Export APO; AutoEQ baixa índice do GitHub 1× | `ui/equalizer.rs:719-833` |
| Remember for each output device | Switch | on/off | `eq_per_device`: false | Troca de device restaura snapshot (`eq_device_profiles`) | `settings.rs:506-510`; `ui/equalizer.rs:129-147` |
| Balance / Mono | `WIP` — sem linha em Settings | −1…1 / on-off | `balance`: 0.0; `mono`: false | Aplicam mesmo com EQ off | `settings.rs:530-531,665-666` |

## Downloads → Downloads — `src/ui/settings.rs:1533-1678`

| Rótulo | Controle | Valores | Default | Efeito | Fonte |
|---|---|---|---|---|---|
| Offline mode | Switch (primeira linha) | on/off | `offline_mode`: false | Só downloads; zero requests TIDAL | `settings.rs:443`; `ui/settings.rs:1573-1582` |
| Download quality | ComboBox | Same as streaming, Low, High, Lossless, Max | `download_quality`: `""` (=streaming) | Qualidade fixa p/ downloads | `settings.rs:338,592`; `ui/settings.rs:1583-1616` |
| Download over metered connections | Switch | on/off | `download_metered`: false | Off espera rede não-medida | `settings.rs:340`; `ui/settings.rs:1617-1631` |
| Downloads at once | ComboBox | 1–6 | `download_concurrency`: 2 (clamp 1–6) | Paralelismo | `settings.rs:342,712-715`; `ui/settings.rs:1632-1656` |
| Remove all downloads | SoftButton Trash | — | — | `Action::RemoveAllDownloads` | `ui/settings.rs:1657-1677` |

## Downloads → Storage — `src/ui/settings.rs:1680-1828`

| Rótulo | Controle | Valores | Default | Efeito | Fonte |
|---|---|---|---|---|---|
| Artwork cache | Clear artwork + tamanho medido em thread | — | path `dirs.art_cache_dir()` | Apaga capas; mostra bytes ou placeholder | `ui/settings.rs:1719-1733,2114-2240` |
| Audio cache | Switch + 512MB/1GB/4GB + tamanho | on/off; 512, 1024, 4096 MB | `audio_cache`: true; `audio_cache_mb`: 1024 | Lido no start do playback→dirty | `settings.rs:334-335`; `ui/settings.rs:1734-1779` |
| Play history | Clear history + path | — | `dirs.history_file()` | Apaga histórico local; nunca enviado | `ui/settings.rs:1780-1792` |
| Downloaded | Linha clicável → abre Downloaded | — | `dirs.offline_dir()` | `Action::Open(Page::Downloaded)` | `ui/settings.rs:1793-1805` |

## Account — `src/ui/settings.rs:402-444`

| Rótulo | Controle | Valores | Default | Efeito | Fonte |
|---|---|---|---|---|---|
| Conta (avatar 56, nome, plano) | Linha + pill Sign out | HIFI→HiFi, HIFI_PLUS→HiFi Plus, PREMIUM, FREE (+aviso sem assinatura) | — | `Action::SignOut` | `ui/settings.rs:410-443` |

## About → About — `src/ui/settings.rs:1830-1911`

| Rótulo | Controle | Valores | Default | Efeito | Fonte |
|---|---|---|---|---|---|
| Versão `Tidalfast x.y.z` + logo 40 | Texto + créditos | créditos Cisco OpenH264 + Spotifast | — | Informativo | `ui/settings.rs:1851-1871,2341-2347` |
| Check for updates / Checking… | SoftButton Refresh | — | — | `Action::CheckForUpdates` | `ui/settings.rs:1875-1885` |
| What's new / Keyboard shortcuts / Source code / Licenses | 4 soft_buttons | — | — | Diálogos `WhatsNew`/`Shortcuts`; abre repo/licença | `ui/settings.rs:1886-1909` |

## About → Updates — `src/ui/settings.rs:1913-2004`; motor `src/updates.rs`

| Rótulo | Controle | Valores | Default | Efeito | Fonte |
|---|---|---|---|---|---|
| Automatic update checks | Switch | on/off | `check_for_updates`: true | Checa 1×/dia; sem dado pessoal | `settings.rs:452`; `ui/settings.rs:1948-1959` |
| Download updates automatically | Switch | on/off | `download_updates_automatically`: false | Baixa em fundo; restart manual | `settings.rs:459`; `ui/settings.rs:1960-1971` |
| Update channel | 3 soft_buttons | Stable, Beta, Dev | `update_channel`: Stable | Stable sem pré-release; Beta/Dev recebem `x.y.z-*`; desconhecido→Stable | `settings.rs:86-123,461`; `ui/settings.rs:1972-2003`; `updates.rs:470-477` |

## Sistema / tray / media keys / link handler (sem aba própria; comportamento + flags)

| Rótulo | Controle | Valores | Default | Efeito | Fonte |
|---|---|---|---|---|---|
| Sistema (janela/tray/login) | Linhas Window and tray acima | — | — | Ver tabela Window and tray | `ui/settings.rs:1147-1244` |
| Tray menu | Menu nativo, sem toggle | Show or hide, Play/Pause, Next, Previous, Quit | sempre ativo (Linux; `AppOptions.tray`) | `TRAY_SHOW/PLAY_PAUSE/NEXT/PREVIOUS/QUIT` | `app.rs:838-910,1017-1020` |
| Media keys (MPRIS desktop) | Sem toggle; `AppOptions.media_controls` | Play/Pause/Play/Pause/Stop/Next/Previous/Seek/Position/Volume/Loop/Shuffle | ativo salvo demo/teste | Mapeia p/ `TogglePlay/Next/Previous/SeekBy/VolumeBy/SetRepeat/SetShuffle` | `app.rs:993-1015,4209-4232`; `entrypoint.rs:594-618` |
| Taskbar Windows | ThumbBar 3 botões | Previous, PlayPause, Next | ativo com `media_controls` | `ThumbCommand`→actions; some fechando p/ tray | `thumbbar.rs:29-53,88-114`; `entrypoint.rs:790-811` |
| Link handler tidal:// | Sem toggle em Settings (`WIP`) | `tidal:track/album/artist/playlist/mix/upload` + search; `tidaluna://` p/ plugins (≤2048, sem espaço) | — | CLI `LINK`, 2ª instância entrega à 1ª, macOS Apple Events, AppImage registra launcher+links | `link.rs:9-102,151-299`; `entrypoint.rs:438-454,481-495,589-592`; `settings.rs:618` |
| Conta (credenciais) | Linhas Advanced + Account | client id/secret + PKCE Max; Sign out | `""` | Troca de client vale no próximo sign-in | `ui/settings.rs:1355-1396,436-443` |
| Overlay dedicado | `não observado` — sem linha "Overlay" em Settings | — | — | Candidatos: `Player background` (Blur/Color) e Luna `DomOverlay`/theme floats; scrim é fixo do paint | `ui/player_background.rs:1-22,439-456`; `ui/theme_layout.rs:124-152` |
| Visualizador | = Player background + now-playing view | Blur (6°/s, boost 5×1.5s, coast 30°/1.5s, scrub 180°, escala 1.18→1.26, crossfade 0.65s, 30fps, saturate 1.3) / Color (tinta vívida + scrim) | Blur | `paint()` pede frame só se visível+mudando; respeita reduced-motion | `settings.rs:601`; `ui/player_background.rs:33-59,275-368` |
