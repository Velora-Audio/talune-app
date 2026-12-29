pub mod lyrics_follow;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui_kit::Focusable;
use gpui_kit::base::ElementExt;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Icon, Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AppContext, Axis, BorrowAppContext, Bounds, ClickEvent, ClipboardItem, Context, DragMoveEvent,
    Entity, FocusHandle, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    MouseUpEvent, ObjectFit, ParentElement, Pixels, Point, Render, StatefulInteractiveElement,
    Styled, StyledImage, Task, Window, div, img, linear_color_stop, linear_gradient, px, relative,
};
use talune_tidal::api::TidalApi;
use talune_tidal::pages::HomeFeed;

use crate::clip_source::ClipSource as _;
use crate::fake;
use crate::i18n;
use crate::theme::tokens::{color, size, space};

/// Ação de segmented control: recebe a shell, o contexto e o índice.
type AcaoIndice = Arc<dyn Fn(&mut Shell, &mut Context<Shell>, usize) + Send + Sync + 'static>;

#[derive(Clone, PartialEq, Eq)]
#[allow(dead_code)] // Mixes/Activity seguem como rotas internas sem item na sidebar (como no bkp)
enum View {
    Home,
    Explore,
    Feed,
    Collection,
    Search,
    Settings,
    NowPlaying,
    Auth,
    Mixes,
    Uploads,
    Videos,
    Activity,
    Profile,
    Credits,
    ArtistTopTracks {
        artist_id: u64,
        artist_title: String,
        image: Option<String>,
    },
    All(String),
    /// Uma página de módulos do TIDAL (gênero, humor, década): o título e
    /// o caminho para `page_shelves`, vindos de um `PageLink` ou do `more`.
    ShelfPage {
        title: String,
        path: String,
    },
    Detail {
        title: String,
        subtitle: String,
        image: Option<String>,
        tipo: fake::CardTipo,
    },
    /// A tela do clipe (vídeo do artista): o id resolvido pela fonte e o
    /// título exibido. Entrar pausa o motor; sair (ou erro) o restaura.
    Clip {
        video_id: String,
        titulo: String,
    },
}

/// A aba ativa da Home: Para você, Seleções dos Editores ou Uploads.
/// Cada aba lê o seu feed v2 (`static`, `editorial`, `uploads`).
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum HomeTab {
    #[default]
    ForYou,
    StaffPicks,
    Uploads,
}

/// Contagens da coleção para a sidebar (espelha `ContagensColecao` do bkp).
#[derive(Clone)]
struct Contagens {
    tracks: String,
    albums: String,
    artists: String,
    playlists: String,
    history: String,
}

/// Formata uma contagem com `.` como separador de milhar (pt-BR).
fn formatar_contagem(valor: u64, locale: crate::settings::Locale) -> String {
    let separador = match locale {
        crate::settings::Locale::PtBr => '.',
        crate::settings::Locale::En | crate::settings::Locale::Es => ',',
    };
    let digitos = valor.to_string();
    let bytes = digitos.as_bytes();
    let mut resultado = String::with_capacity(digitos.len() + digitos.len() / 3);
    for (i, digito) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i).is_multiple_of(3) {
            resultado.push(separador);
        }
        resultado.push(*digito as char);
    }
    resultado
}

fn contagens_de_stats(
    stats: &talune_library_core::Stats,
    locale: crate::settings::Locale,
) -> Contagens {
    Contagens {
        tracks: formatar_contagem(stats.tracks, locale),
        albums: formatar_contagem(stats.albums, locale),
        artists: formatar_contagem(stats.artists, locale),
        playlists: formatar_contagem(stats.playlists, locale),
        history: formatar_contagem(stats.history, locale),
    }
}

fn carregar_contagens(locale: crate::settings::Locale) -> Option<Contagens> {
    let grant = crate::session::load_grant()?;
    let library = talune_library_core::Library::open_for_user(&grant.user_id.to_string()).ok()?;
    let stats = library.stats().ok()?;
    Some(contagens_de_stats(&stats, locale))
}

/// Na sidebar recolhida com hover no header, o logo dá lugar ao
/// chevron de expandir.
fn mostrar_expandir(recolhida: bool, hover: bool) -> bool {
    recolhida && hover
}

/// A miniatura da barra/pill aparece em toda vista, menos no
/// now-playing fullscreen — lá a capa grande já ocupa a tela, então
/// só ela some (a barra continua com título, transporte e seek).
fn cover_shown(view: &View) -> bool {
    !matches!(view, View::NowPlaying)
}

/// O now-playing mostra letras à frente: a aba Lyrics aberta.
fn now_showing_lyrics(view: &View, tab: Option<NowPlayingTab>) -> bool {
    matches!(view, View::NowPlaying) && tab == Some(NowPlayingTab::Lyrics)
}

/// Se a resposta da letra vale: foi pedida para `id` e a faixa atual
/// ainda é `id`. A resposta de uma faixa trocada some, não sobrescreve.
fn resposta_letra_valida(pedida: Option<u64>, atual: Option<u64>, id: u64) -> bool {
    pedida == Some(id) && atual == Some(id)
}

/// O par novo de (painel aberto, seguindo) ao alternar o painel a
/// partir de `aberto`: abrir liga o seguir; fechar só fecha.
fn alternar_painel_letras(aberto: bool) -> (bool, bool) {
    (!aberto, true)
}

/// Um passo do bombear do seguir por frame: desligado, nada aplica;
/// ligado, desliza `atual` até o `alvo` da linha ativa (o centro dela no
/// descanso de um quarto da vista, via `target_offset`) e `imediato`
/// pula de uma vez (abertura do painel/aba, troca de faixa). O `dt`
/// grande do tick rende em subpassos curtos (`MAX_STEP`).
fn passo_seguir_letra(
    seguindo: bool,
    mola: &mut lyrics_follow::Spring,
    atual: f32,
    alvo: f32,
    dt: f32,
    imediato: bool,
) -> Option<f32> {
    if !seguindo {
        return None;
    }
    if imediato {
        return mola.follow(atual, alvo, dt, true);
    }
    let mut atual = atual;
    let mut aplicado = None;
    let mut resto = dt.max(0.0);
    if resto <= 0.0 {
        resto = lyrics_follow::MAX_STEP;
    }
    for _ in 0..40 {
        if resto <= 0.0 {
            break;
        }
        let passo = resto.min(lyrics_follow::MAX_STEP);
        match mola.follow(atual, alvo, passo, false) {
            Some(proximo) => {
                atual = proximo;
                aplicado = Some(proximo);
            }
            None => break,
        }
        resto -= passo;
    }
    aplicado
}

/// O detalhe legível de um erro do pedido de letras.
fn mensagem_erro_letra(
    strings: &i18n::RailStrings,
    error: &talune_tidal::error::ApiError,
) -> String {
    match error {
        talune_tidal::error::ApiError::RateLimited(_) => strings.lyrics_busy.to_string(),
        talune_tidal::error::ApiError::Network(detalhe) => detalhe.clone(),
        _ => error.to_string(),
    }
}

/// O texto da linha para a vista: a linha sincronizada e vazia é a
/// pausa instrumental, que rende como ♪.
fn linha_letra_texto(sincronizada: bool, texto: &str) -> &str {
    if sincronizada && texto.trim().is_empty() {
        "♪"
    } else {
        texto
    }
}

/// Se a aba de letras aparece: carregando, erro ou letra — a
/// instrumental mostra o estado vazio dela em vez de sumir.
fn aba_letras_visivel(lyrics: Option<&talune_model::Lyrics>, loading: bool, failed: bool) -> bool {
    loading || failed || lyrics.is_some()
}

/// A aba ativa do now-playing em tela cheia (TidalFast): `None` é só
/// a capa centrada; com aba, capa à esquerda e coluna à direita.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NowPlayingTab {
    Similar,
    Credits,
    Lyrics,
}

/// A semente da rádio de um card: a faixa ou o artista corrente.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NpRadio {
    Track(u64),
    Artist(u64),
}

/// Um retângulo do placement, em pixels lógicos a partir do topo
/// esquerdo da área (a área já desconta fila aberta e titlebar).
#[derive(Clone, Copy, Debug, PartialEq)]
struct NpRect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

/// Onde a capa e a coluna da aba vão (TidalFast `place`): `None` sem
/// capa (área estreita com aba) ou sem coluna (só a capa).
#[derive(Clone, Copy, Debug, PartialEq)]
struct NpPlacement {
    cover: Option<NpRect>,
    content: Option<NpRect>,
}

/// Com aba, a capa abaixo disto some e a coluna ocupa sozinha.
const NP_NO_COVER_BELOW: f32 = 160.0;
/// A fileira das pills no topo: 15 de margem, 30 de altura.
const NP_HEADER_H: f32 = 45.0;
/// O cinza do texto secundário da vista (`#b4b4b8` do TIDAL).
const NP_GREY: u32 = 0xB4B4B8FF;
/// O ciano dos artistas seguidos (o jeito do TIDAL).
const NP_CYAN: u32 = 0x33FFEEFF;
/// O giro do fundo: 360°/min tocando; a costa da pausa soma 30° em 1,5 s.
const NP_SPIN_DPS: f32 = 6.0;
const NP_COAST_DEGREES: f32 = 30.0;
const NP_COAST_SECS: f32 = 1.5;
/// O crossfade da tira nova sobre a velha, em segundos.
const NP_FADE_SECS: f32 = 0.65;
/// A escala do quadrado pausado e tocando (1,2 s entre elas).
const NP_SCALE_PAUSED: f32 = 1.18;
const NP_SCALE_PLAYING: f32 = 1.26;
const NP_SCALE_SECS: f32 = 1.2;
/// O lado do quadrado do fundo, em vmax (40 do TIDAL × upscale 4).
const NP_SIDE_VMAX: f32 = 1.6;

/// A costa do giro depois da pausa: de `from`, começando em `started`.
#[derive(Clone, Copy, Debug)]
struct NpCoast {
    from: f32,
    started: std::time::Instant,
}

/// Ease-out cúbico: `1 - (1 - t)^3` (a costa, a escala, o fade).
fn np_ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// O layout medido do TIDAL numa área de `largura` por `altura` (a
/// área inclui a faixa da barra, sobre a qual a capa centraliza; o pé
/// da coluna é `fundo_conteudo`, acima da barra): sozinha, a capa é o
/// menor entre dois terços da altura útil e a largura menos o respiro
/// lateral; com aba, metade da largura menos 320 (ou 63,2% da altura
/// útil), e a coluna vai de 42,25% + 171 até a margem de 12,15%.
fn now_playing_place(
    largura: f32,
    altura: f32,
    chrome: f32,
    fundo_conteudo: f32,
    com_aba: bool,
) -> NpPlacement {
    let altura_util = (altura - chrome).max(0.0);
    let centro_y = chrome + altura_util / 2.0;
    if !com_aba {
        let lado = (altura_util * 0.667).min(largura - 210.0).max(0.0);
        return NpPlacement {
            cover: Some(NpRect {
                x: (largura - lado) / 2.0,
                y: centro_y - lado / 2.0,
                w: lado,
                h: lado,
            }),
            content: None,
        };
    }
    let margem = largura * 0.1215;
    let lado = (largura * 0.5 - 320.0).min(altura_util * 0.632).max(0.0);
    let vao = 128.0 - largura * 0.0188;
    let (cover, esquerda) = if lado < NP_NO_COVER_BELOW {
        (None, 58.0)
    } else {
        let esquerda = largura * 0.4225 + 171.0;
        (
            Some(NpRect {
                x: esquerda - vao - lado,
                y: centro_y - lado / 2.0,
                w: lado,
                h: lado,
            }),
            esquerda,
        )
    };
    let direita = (largura - margem).min(esquerda + 900.0);
    let topo = chrome + NP_HEADER_H + 44.0;
    NpPlacement {
        cover,
        content: Some(NpRect {
            x: esquerda,
            y: topo,
            w: (direita - esquerda).max(0.0),
            h: (fundo_conteudo - topo).max(0.0),
        }),
    }
}

/// Faixa do álbum aberto no Detail (com id, para tocar da linha).
#[derive(Clone)]
struct DetailTrack {
    id: u64,
    title: String,
    artist: String,
    duration_secs: u32,
    artist_ids: Vec<u64>,
    album_id: Option<u64>,
    album_title: Option<String>,
    album_year: Option<u16>,
    album_cover: Option<String>,
    explicito: bool,
    ai: bool,
}

/// A faixa corrente do motor (título/artista/capa para a barra e o
/// now-playing; a posição vem do poll do handle).
#[derive(Clone)]
enum OrigemDestino {
    // Id mantido por simetria com Artist/Playlist; `abrir_origem`
    // resolve o álbum pela faixa corrente (`open_album_da_faixa`).
    #[allow(dead_code)]
    Album(u64),
    Artist(u64),
    Playlist(String),
    Search,
    Library,
}

#[derive(Clone)]
struct CurrentNow {
    id: u64,
    title: String,
    artist: String,
    duration_secs: u32,
    cover: Option<String>,
    album_id: Option<u64>,
    album_title: String,
    artist_ids: Vec<u64>,
}

/// Linha de playlist na sidebar (espelha `ItemPlaylist` do bkp).
#[derive(Clone)]
struct SidebarFolder {
    id: String,
    name: String,
    playlists: Vec<String>,
}

#[derive(Clone)]
enum PromptKind {
    RenamePlaylist(SidebarPlaylist),
    CreatePlaylist,
    CreateFolder {
        mover_playlist: Option<String>,
        parent: Option<String>,
    },
    RenameFolder {
        id: String,
    },
}

#[derive(Clone)]
enum ConfirmKind {
    DeletePlaylist(SidebarPlaylist),
    DeleteFolder(String, String),
}

#[derive(Clone)]
struct SidebarPlaylist {
    uuid: String,
    title: String,
    cover: Option<String>,
}

/// Para onde um recente tocado abre no clique.
#[derive(Clone)]
enum RecentDestino {
    Album(u64),
    Artist(u64),
    Playlist(String),
}

/// Item de "Tocados recentemente" (espelha `ItemRecente` do bkp, já
/// filtrado para os tipos roteáveis e cortado no limite da barra).
#[derive(Clone)]
struct SidebarRecent {
    title: String,
    subtipo: Option<String>,
    cover: Option<String>,
    destino: RecentDestino,
    eh_artista: bool,
}

/// Alvo do menu de botão direito (linha de faixa, playlist da sidebar
/// ou tocado recente).
#[derive(Clone)]
#[allow(dead_code)] // subtitle do Album: cabeçalho futuro do menu
enum MenuAlvo {
    Track(DetailTrack),
    Album {
        id: u64,
        title: String,
        subtitle: String,
        cover: Option<String>,
        artistas: Vec<(u64, String)>,
    },
    Artist {
        id: u64,
        title: String,
        cover: Option<String>,
    },
    Playlist(SidebarPlaylist),
    Recent(SidebarRecent),
    QueueItem {
        track: DetailTrack,
        origem: OrigemFila,
        ocorrencia: usize,
    },
    Folder {
        id: String,
        name: String,
    },
}

/// Carga de contexto dos menus de item (álbum/artista/playlist).
#[derive(Clone)]
enum ContextoMenu {
    Album(u64),
    Artist(u64),
    Playlist(String),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OrigemFila {
    Manual,
    Contexto,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MenuAcao {
    Abrir,
    Reproduzir,
    Embaralhar,
    TocarASeguir,
    AdicionarAFila,
    AdicionarAPlaylist,
    Curtir,
    SalvarDepois,
    Baixar,
    Bloquear,
    Seguir,
    RadioDaFaixa,
    RadioDoArtista,
    Creditos,
    Bio,
    Compartilhar,
    CopiarEmbed,
    IrParaAlbum,
    IrParaArtista(u64),
    RemoverDaFila,
    ReproduzirAgora,
    LimparFila,
    FixarPlaylist,
    EditarPlaylist,
    AlternarPublico,
    PastasPlaylist,
    ExcluirPlaylist,
    RenomearPasta,
    ExcluirPasta,
    NovaPasta,
}

enum MenuEntrada {
    Item(String, MenuAcao),
    // Menus atuais não usam separadores (estilo TidalFast); o overlay
    // guarda o tratamento caso um volte a ser emitido.
    #[allow(dead_code)]
    Separador,
}

struct MenuState {
    x: f32,
    y: f32,
    alvo: MenuAlvo,
    picker: Option<Vec<talune_engine::Track>>,
    prompt: Option<PromptKind>,
    prompt_text: String,
    confirm: Option<ConfirmKind>,
    folder_picker: Option<String>,
}

pub struct Shell {
    view: View,
    fell_back: bool,
    gpu_label: String,
    discrete_label: String,
    locale_name: String,
    strings: i18n::RailStrings,
    settings: crate::settings::Settings,
    dirs: Option<talune_platform::paths::AppDirs>,
    ui_scale: f32,
    rails: Vec<fake::Rail>,
    rails_real: bool,
    home_tab: HomeTab,
    home_editorial: Option<Vec<fake::Rail>>,
    home_uploads: Option<Vec<fake::Rail>>,
    home_tab_failed: Option<String>,
    search_input: Entity<InputState>,
    search_query: String,
    api: Option<Arc<TidalApi>>,
    playing: bool,
    engine: Option<talune_engine::EngineHandle>,
    quality_shared: Option<crate::play::QualityShared>,
    actual_quality: Option<talune_model::AudioQuality>,
    /// Último tier resolvido, persistido no banco da conta
    /// (`meta.last_quality_tier`): fallback do selo no boot/sem stream,
    /// quando `actual_quality` ainda não chegou.
    last_quality: Option<talune_model::AudioQuality>,
    actual_quality_shared: Option<crate::play::ActualQualityShared>,
    quality_popover_open: bool,
    current_track: Option<CurrentNow>,
    current_context: String,
    sidebar_auto: bool,
    selected_track: Option<u64>,
    stream_format: Option<(u32, u32)>,
    track_covers: std::collections::HashMap<u64, String>,
    position_secs: f64,
    seek_preview: Option<f32>,
    volume: f32,
    prev_volume: f32,
    seek_bounds: Option<Bounds<Pixels>>,
    volume_bounds: Option<Bounds<Pixels>>,
    seek_dragging: bool,
    volume_dragging: bool,
    /// Faixa do slider do teto do cache (clique/arrasto no trilho) e se
    /// há um arrasto em curso.
    limite_capas_bounds: Option<Bounds<Pixels>>,
    limite_capas_arrastando: bool,
    seek_hover: bool,
    sidebar_header_hover: bool,
    volume_hover: bool,
    volume_popup_open: bool,
    volume_popup_bounds: Option<Bounds<Pixels>>,
    volume_track_bounds: Option<Bounds<Pixels>>,
    volume_icon_bounds: Option<Bounds<Pixels>>,
    volume_icon_hovered: bool,
    volume_popup_hovered: bool,
    menu_global_estado: std::sync::Arc<std::sync::Mutex<crate::globalmenu::EstadoMenuGlobal>>,
    app_menu_open: bool,
    menu_btn_bounds: Option<Bounds<Pixels>>,
    /// Save pendente da geometria da janela (debounce do observador;
    /// trocar cancela o anterior).
    janela_save: Option<Task<()>>,
    queue_open: bool,
    /// A letra da faixa corrente (TIDAL, com reserva no LRCLIB); `None`
    /// enquanto o TIDAL/LRCLIB não responde ou não tem.
    lyrics: Option<talune_model::Lyrics>,
    /// A faixa para a qual `lyrics` foi pedida (a resposta de outra some).
    lyrics_track: Option<u64>,
    /// O pedido da letra da faixa corrente ainda corre.
    lyrics_loading: bool,
    /// O pedido falhou com este detalhe (a UI oferece tentar de novo).
    lyrics_failed: Option<String>,
    /// O painel lateral de letras está aberto.
    lyrics_panel_open: bool,
    /// O painel/tela cheia acompanha a linha ativa.
    lyrics_following: bool,
    /// A aba ativa do now-playing em tela cheia (`None` é só a capa
    /// centrada, como no TIDAL sem pill selecionada).
    now_tab: Option<NowPlayingTab>,
    /// As faixas sugeridas da aba Similar e a faixa que as pediu.
    now_similar: Vec<talune_model::Track>,
    now_similar_for: Option<u64>,
    now_similar_loading: bool,
    now_similar_failed: Option<String>,
    /// A rádio do artista (colagem do card + play direto), pelo artista.
    now_artist_radio: Vec<talune_model::Track>,
    now_artist_radio_for: Option<u64>,
    /// Os créditos da aba Credits e a faixa que os pediu.
    now_credits: Vec<talune_model::Credit>,
    now_credits_for: Option<u64>,
    now_credits_loading: bool,
    now_credits_failed: Option<String>,
    /// A tira do fundo giratório e a anterior (crossfade), com a capa pedida.
    np_strip: Option<crate::np_backdrop::Strip>,
    np_strip_prev: Option<crate::np_backdrop::Strip>,
    np_strip_for: Option<String>,
    np_fade_started: Option<std::time::Instant>,
    /// O ângulo do giro (graus), a costa da pausa e o último frame.
    np_angle: f32,
    np_coast: Option<NpCoast>,
    np_last_frame: Option<std::time::Instant>,
    np_was_playing: bool,
    /// A escala atual do quadrado e de onde ela vem (1,2 s até o alvo).
    np_scale: f32,
    np_scale_from: f32,
    np_scale_t0: Option<std::time::Instant>,
    np_scale_playing: bool,
    /// O relógio do giro: token da task de 30 Hz e se ela está de pé.
    np_anim_timer: u64,
    np_anim_live: bool,
    _np_anim_task: Option<Task<()>>,
    /// A rolagem do painel/aba de letras.
    lyrics_scroll: gpui_kit::ScrollHandle,
    /// A física do seguir (o `render` a bombeia a cada frame).
    lyrics_spring: lyrics_follow::Spring,
    /// O próximo bombear pula de uma vez (abertura do painel/aba,
    /// troca de faixa); consome-se ao aplicar.
    lyrics_snap: bool,
    /// Quando o seguir bombeou por último (o `dt` do passo).
    lyrics_last_pump: Option<std::time::Instant>,
    detail_tracks: Vec<DetailTrack>,
    feed_data: Option<talune_model::Feed>,
    feed_failed: Option<String>,
    search_v2: Option<talune_model::SearchResultsV2>,
    search_lib_rails: Vec<(&'static str, fake::Rail)>,
    search_failed: Option<String>,
    search_loading: bool,
    explore_shelves: Vec<talune_model::Shelf>,
    explore_failed: Option<String>,
    shelf_page_shelves: Vec<talune_model::Shelf>,
    shelf_page_failed: Option<String>,
    search_scope: &'static str,
    search_filter: &'static str,
    collection_cards: Vec<fake::Card>,
    collection_releases: Vec<Option<String>>,
    collection_tracks: Vec<DetailTrack>,
    collection_loading: bool,
    collection_sort: &'static str,
    detail_loading: bool,
    activity_items: Vec<(String, SidebarRecent)>,
    mixes_rails: Vec<fake::Rail>,
    library_stats: Option<String>,
    contagens: Option<Contagens>,
    /// Espécie da coleção aberta ("recentes"|"artistas"|"albuns"|"faixas"|"").
    collection_kind: &'static str,
    /// Uuid do `videoCover` do álbum no detail aberto (capa animada).
    detail_video_cover: Option<String>,
    /// Uuid do `videoCover` do álbum da faixa atual, resolvido sob
    /// demanda (barra/pill/now-playing mandam nele quando ela existe).
    player_video_cover: Option<String>,
    /// Faixa para a qual `player_video_cover` foi resolvido ou pedido.
    player_cover_track: Option<u64>,
    /// Cache álbum → `videoCover` (o detail e a faixa atual alimentam).
    album_video_covers: std::collections::HashMap<u64, Option<String>>,
    cover_loop: Option<crate::video_cover::CoverPlayer>,
    cover_cancel: Option<Arc<AtomicBool>>,
    cover_timer: u64,
    _cover_task: Option<Task<()>>,
    /// Nível atual da escada de qualidade da capa animada no now-playing
    /// fullscreen (índice em `video_quality::LADDER`).
    cover_tier: usize,
    /// Recarga do stream novo ainda sem pousar: um segundo `StepDown`
    /// com o tocador velho encosta e espera (ver `step_down_tier`).
    cover_reload_pending: bool,
    /// Quando o governador desiste no nível mais baixo: o now-playing
    /// fica na capa fixa até o fim da sessão.
    cover_np_static: bool,
    /// O mostrador do clipe aberto e a política de áudio que guarda o
    /// estado do motor (só vivem com a vista `View::Clip`).
    clipe: Option<Entity<crate::clip_view::ClipView>>,
    clipe_audio: Option<crate::clip_audio::ClipAudioPolicy>,
    /// Abertura de clipe em curso (sonda fora da UI): um pedido por vez.
    clipe_abrindo: bool,
    sidebar_playlists_scroll: gpui_kit::ScrollHandle,
    sidebar_playlists: Vec<SidebarPlaylist>,
    sidebar_recentes: Vec<SidebarRecent>,
    sidebar_folders: Vec<SidebarFolder>,
    collapsed_folders: std::collections::HashSet<String>,
    visibility_cache: std::collections::HashMap<String, bool>,
    context_menu: Option<MenuState>,
    back_stack: Vec<View>,
    forward_stack: Vec<View>,
    detail_album_id: Option<u64>,
    /// O álbum do detail aberto (linha de meta e rodapé do Svelte),
    /// guardado do `api.album()` que os ramos álbum/track já buscam.
    detail_album_meta: Option<talune_model::Album>,
    detail_id: Option<String>,
    detail_followers: Option<u64>,
    detail_disco: Vec<DiscografiaSecao>,
    detail_bio: String,
    detail_similar: Vec<fake::Card>,
    detail_latest_meta: Option<String>,
    detail_notice: Option<String>,
    detail_album_years: std::collections::HashMap<u64, u16>,
    section_tracks: Vec<DetailTrack>,
    share_open: Option<(String, String)>,
    liked_tracks: std::collections::HashSet<u64>,
    user_picture: Option<String>,
    user_nome: String,
    rail_scrolls: std::cell::RefCell<std::collections::HashMap<String, gpui_kit::ScrollHandle>>,
    liked_albums: std::collections::HashSet<u64>,
    liked_artists: std::collections::HashSet<u64>,
    liked_playlists: std::collections::HashSet<String>,
    saved_later: std::collections::HashSet<String>,
    blocked_tracks: std::collections::HashSet<u64>,
    blocked_artists: std::collections::HashSet<u64>,
    downloaded_tracks: std::collections::HashSet<u64>,
    download_store: Option<std::sync::Arc<talune_library_local::DownloadStore>>,
    /// Banco local da conta (escuta gravada + retrato do now-playing).
    library: Option<talune_library_local::LibraryHandle>,
    /// Início (unix ms) da escuta da faixa corrente, para gravar o
    /// play ao trocar de faixa.
    listen_started_ms: Option<i64>,
    /// Quando o retrato da última reprodução foi gravado por último
    /// (o throttle de ~5 s da gravação periódica de posição).
    now_playing_saved_at: Option<std::time::Instant>,
    /// A fila conhecida sem retrato do motor: a última restaurada do
    /// banco ou a recém-carregada por `play_context` (o motor ainda
    /// não emitiu o `QueueChanged` dela).
    restored_queue_ids: Vec<String>,
    restored_queue_index: usize,
    queue_view: Option<talune_engine::QueueView>,
    credits_title: String,
    credits_lines: Vec<String>,
    audio_devices: Vec<(String, String)>,
    auth_code: Option<talune_tidal::auth::DeviceCode>,
    auth_cancel: Option<tokio::sync::watch::Sender<bool>>,
    auth_deadline: Option<std::time::Instant>,
    auth_error: Option<String>,
    auth_busy: bool,
    _auth_task: Option<Task<()>>,
    /// Estado do scrobble last.fm (armação, sessão, backoff da fila).
    lastfm: crate::lastfm_auth::LastFmUi,
    scroll: gpui_kit::ScrollHandle,
    context_menu_scroll: gpui_kit::ScrollHandle,
    queue_scroll: gpui_kit::ScrollHandle,
    last_view_key: String,
    muted: bool,
    shuffle: bool,
    repeat_mode: talune_engine::RepeatMode,
    search_focused: bool,
    search_expanded: bool,
    focus: FocusHandle,
    _home_task: Option<Task<()>>,
    _play_task: Option<Task<()>>,
    /// Assinaturas vivas do tema nativo: redesenha quando o global muda
    /// e relê o snapshot quando o SO troca a aparência da janela.
    _vigia_tema: gpui_kit::Subscription,
    _vigia_aparencia: gpui_kit::Subscription,
    /// Transparência já aplicada via `set_background_appearance`
    /// (a janela nasce com ela; o toggle reaplica no render seguinte).
    fundo_transparencia_aplicado: bool,
}

/// Maiúsculas com respiro (o GPUI não expõe tracking): hair space entre letras.
fn skeleton_block(w: f32, h: f32) -> impl IntoElement {
    div()
        .w(px(w))
        .h(px(h))
        .rounded(px(8.0))
        .bg(gpui_kit::rgba(color::SURFACE_RAISED))
}

fn tracked_caps(text: &str) -> String {
    let upper = text.to_uppercase();
    let mut out = String::with_capacity(upper.len() * 2);
    let mut prev: Option<char> = None;
    for c in upper.chars() {
        if let Some(p) = prev
            && p != ' '
            && c != ' '
        {
            out.push('\u{200a}');
        }
        out.push(c);
        prev = Some(c);
    }
    out
}

/// Resultado do giro last.fm fora da UI: espera (sem credencial ou
/// sessão) ou feito (com as falhas em sequência e o próximo retry).
enum LastFmFeito {
    Espera,
    Feito { falhas: u32, retry_ms: i64 },
}

/// Eyebrow do detail: só artista exibe o selo; álbum/playlist/mix/faixa/vídeo
/// não têm rótulo. O valor é só marcador de presença — o texto exibido vem de
/// `Strings` (i18n) em cada ramo.
fn eyebrow_do_detail(tipo: fake::CardTipo) -> Option<&'static str> {
    match tipo {
        fake::CardTipo::Artist => Some("Artista"),
        fake::CardTipo::Album
        | fake::CardTipo::Playlist
        | fake::CardTipo::Track
        | fake::CardTipo::Video
        | fake::CardTipo::Mix => None,
    }
}

fn iniciais_de(nome: &str) -> String {
    nome.split_whitespace()
        .take(2)
        .filter_map(|w| w.chars().next())
        .collect::<String>()
        .to_uppercase()
}

pub(crate) fn card_of_album(album: &talune_model::Album) -> fake::Card {
    fake::Card {
        id: format!("album-{}", album.id.0),
        title: album.title.clone(),
        subtitle: album
            .artists
            .iter()
            .map(|a| a.name.clone())
            .collect::<Vec<_>>()
            .join(", "),
        image: album.cover.as_ref().map(|img| img.url(640, 640)),
        tipo: fake::CardTipo::Album,
        explicito: album.explicit,
        duration_secs: None,
        artists: fake::card_artists(&album.artists),
    }
}

pub(crate) fn card_of_artist(artist: &talune_model::Artist) -> fake::Card {
    fake::Card {
        id: format!("artist-{}", artist.id.0),
        title: artist.name.clone(),
        subtitle: String::new(),
        image: artist.picture.as_ref().map(|img| img.url(480, 480)),
        tipo: fake::CardTipo::Artist,
        explicito: false,
        duration_secs: None,
        artists: Vec::new(),
    }
}

fn card_of_mix(mix: &talune_model::Mix) -> fake::Card {
    fake::Card {
        id: format!("mix-{}", mix.id.0),
        title: mix.title.clone(),
        subtitle: mix.subtitle.clone().unwrap_or_default(),
        image: mix.image_url.clone(),
        tipo: fake::CardTipo::Mix,
        explicito: false,
        duration_secs: None,
        // O mix não carrega artistas: o subtítulo segue texto puro.
        artists: Vec::new(),
    }
}

fn card_of_track(track: &talune_model::Track) -> fake::Card {
    fake::Card {
        id: format!("track-{}", track.id.0),
        title: track.title.clone(),
        subtitle: track
            .artists
            .first()
            .map(|a| a.name.clone())
            .unwrap_or_default(),
        image: track
            .album
            .as_ref()
            .and_then(|a| a.cover.as_ref())
            .map(|img| img.url(640, 640)),
        tipo: fake::CardTipo::Track,
        explicito: track.explicit,
        duration_secs: Some(track.duration_secs),
        artists: fake::card_artists(&track.artists),
    }
}

fn card_of_playlist(playlist: &talune_model::Playlist) -> fake::Card {
    fake::Card {
        id: format!("playlist-{}", playlist.id.0),
        title: playlist.title.clone(),
        subtitle: playlist.creator_name.clone().unwrap_or_default(),
        image: playlist
            .square_image
            .as_ref()
            .or(playlist.image.as_ref())
            .map(|img| img.url(480, 480)),
        tipo: fake::CardTipo::Playlist,
        explicito: false,
        duration_secs: None,
        artists: Vec::new(),
    }
}

/// As adições recentes da coleção: os favoritos (álbum/EP/single) como
/// cartões, na ordem que o TIDAL mandou.
pub(crate) fn cards_de_adicoes_recentes(
    page: &talune_model::Page<talune_model::Album>,
) -> Vec<fake::Card> {
    page.items.iter().map(card_of_album).collect()
}

/// A data civil de um `occurredAt`: o RFC 3339 completo cai na data
/// local da zona dada, e um `YYYY-MM-DD` puro (dados antigos) vale
/// como está.
fn feed_date_of(date: &str, zone: &jiff::tz::TimeZone) -> Option<jiff::civil::Date> {
    if let Ok(stamp) = date.parse::<jiff::Timestamp>() {
        return Some(stamp.to_zoned_datetime(zone.clone()).date());
    }
    date.parse::<jiff::civil::Date>().ok()
}

/// O grupo de uma data visto de `today` (ambos na zona `zone`): 0 esta
/// semana (segunda–domingo, ISO), 1 a semana anterior, 2 este mês fora
/// delas, 3 mais antigo (ou sem data).
pub(crate) fn feed_group_of(
    date: &str,
    today: jiff::civil::Date,
    zone: jiff::tz::TimeZone,
) -> usize {
    let Some(date) = feed_date_of(date, &zone) else {
        return 3;
    };
    let back = i64::from(today.weekday().to_monday_zero_offset());
    let monday = today
        .checked_sub(jiff::Span::new().days(back))
        .unwrap_or(today);
    if date >= monday {
        return 0;
    }
    let previous = monday
        .checked_sub(jiff::Span::new().days(7))
        .unwrap_or(monday);
    if date >= previous {
        return 1;
    }
    if date.year() == today.year() && date.month() == today.month() {
        2
    } else {
        3
    }
}

/// Uma página de módulos (e não a lista única de um "view all" de
/// `pages/data` ou de um `v2/...`).
fn is_module_page(path: &str) -> bool {
    path.starts_with("pages/")
        && !path.starts_with("pages/data")
        && !path.starts_with("pages/single-module-page")
}

/// Os links de um módulo: título, caminho e o ícone que o TIDAL nomeia.
fn links_da_shelf(shelf: &talune_model::Shelf) -> impl Iterator<Item = (&str, &str, Option<&str>)> {
    shelf.items.iter().filter_map(|card| match &card.item {
        talune_model::ShelfItem::PageLink { title, path, icon } => {
            Some((title.as_str(), path.as_str(), icon.as_deref()))
        }
        _ => None,
    })
}

/// O ícone de um link: pelo nome que o TIDAL manda, senão pelo caminho e
/// título. Os nomes são os `bx-*` empacotados em `assets/icons`.
fn link_icon(title: &str, path: &str, named: Option<&str>) -> &'static str {
    let key = format!("{} {path} {title}", named.unwrap_or_default()).to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| key.contains(word));
    if has(&["clean", "explicit"]) {
        "bx-captions"
    } else if has(&["hires", "hi-res", "master"]) {
        "bx-speaker"
    } else if has(&["video"]) {
        "bx-play"
    } else if has(&["top", "chart"]) {
        "bx-list-music"
    } else if has(&["new"]) {
        "bx-plus"
    } else if has(&["mood"]) {
        "bx-heart"
    } else {
        "bx-globe"
    }
}

/// Trilhos da busca v2 por filtro (`tudo` traz todas as seções, nessa
/// ordem; os demais trazem só a sua). O título vem de `strings` (nunca
/// literal) e cada trilho carrega seu slug para filtrar por chave.
fn search_rails_v2_com_slugs(
    v2: &talune_model::SearchResultsV2,
    filtro: &str,
    strings: &i18n::RailStrings,
) -> Vec<(&'static str, fake::Rail)> {
    let mut rails = Vec::new();
    let mut push = |slug: &'static str, titulo: &str, cards: Vec<fake::Card>| {
        if !cards.is_empty() {
            rails.push((
                slug,
                fake::Rail {
                    title: titulo.into(),
                    cards,
                },
            ));
        }
    };
    match filtro {
        "albuns" => push(
            "albuns",
            strings.albums,
            v2.albums.items.iter().map(card_of_album).collect(),
        ),
        "artistas" => push(
            "artistas",
            strings.artists,
            v2.artists.items.iter().map(card_of_artist).collect(),
        ),
        "faixas" => push(
            "faixas",
            strings.tracks,
            v2.tracks.items.iter().map(card_of_track).collect(),
        ),
        "playlists" => push(
            "playlists",
            strings.playlists,
            v2.playlists.items.iter().map(card_of_playlist).collect(),
        ),
        "videos" => push(
            "videos",
            strings.search_videos,
            v2.videos.items.iter().map(fake::card_of_video).collect(),
        ),
        "uploads" => push(
            "uploads",
            strings.search_uploads,
            v2.uploads.items.iter().map(card_of_track).collect(),
        ),
        _ => {
            push(
                "faixas",
                strings.tracks,
                v2.tracks.items.iter().map(card_of_track).collect(),
            );
            push(
                "albuns",
                strings.albums,
                v2.albums.items.iter().map(card_of_album).collect(),
            );
            push(
                "artistas",
                strings.artists,
                v2.artists.items.iter().map(card_of_artist).collect(),
            );
            push(
                "playlists",
                strings.playlists,
                v2.playlists.items.iter().map(card_of_playlist).collect(),
            );
            push(
                "videos",
                strings.search_videos,
                v2.videos.items.iter().map(fake::card_of_video).collect(),
            );
            push(
                "uploads",
                strings.search_uploads,
                v2.uploads.items.iter().map(card_of_track).collect(),
            );
        }
    }
    rails
}

#[cfg(test)]
fn search_rails_v2(
    v2: &talune_model::SearchResultsV2,
    filtro: &str,
    strings: &i18n::RailStrings,
) -> Vec<fake::Rail> {
    search_rails_v2_com_slugs(v2, filtro, strings)
        .into_iter()
        .map(|(_, rail)| rail)
        .collect()
}

fn sort_id_for(kind: &str, idx: usize) -> &'static str {
    match (kind, idx) {
        ("albuns", 1) => "alphabetical",
        ("albuns", 2) => "artist",
        ("albuns", 3) => "release",
        ("artistas", 1) => "alphabetical",
        ("faixas", 1) => "alphabetical",
        ("faixas", 2) => "artist",
        _ => "added",
    }
}

fn sort_idx_for(kind: &str, sort: &str) -> usize {
    match (kind, sort) {
        ("albuns", "alphabetical") => 1,
        ("albuns", "artist") => 2,
        ("albuns", "release") => 3,
        ("artistas", "alphabetical") => 1,
        ("faixas", "alphabetical") => 1,
        ("faixas", "artist") => 2,
        _ => 0,
    }
}

fn ordenacoes_da_especie<'a>(kind: &str, strings: &'a i18n::RailStrings) -> Vec<&'a str> {
    match kind {
        "albuns" => vec![
            strings.sort_added,
            strings.sort_az,
            strings.sort_artist,
            strings.sort_release,
        ],
        "artistas" => vec![strings.sort_added, strings.sort_az],
        "faixas" => vec![strings.sort_added, strings.sort_az, strings.sort_artist],
        _ => vec![strings.sort_added],
    }
}

/// Os trilhos da aba ativa da Home: Para você usa `para_voce`, as demais
/// o seu feed (`None` ainda não carregou ou falhou → vazio).
fn rails_da_aba<'a>(
    tab: HomeTab,
    para_voce: &'a [fake::Rail],
    editorial: Option<&'a [fake::Rail]>,
    uploads: Option<&'a [fake::Rail]>,
) -> &'a [fake::Rail] {
    match tab {
        HomeTab::ForYou => para_voce,
        HomeTab::StaffPicks => editorial.unwrap_or(&[]),
        HomeTab::Uploads => uploads.unwrap_or(&[]),
    }
}

fn rails_da_biblioteca(
    faixas: Result<talune_model::Page<talune_model::Track>, talune_tidal::error::ApiError>,
    albuns: Result<talune_model::Page<talune_model::Album>, talune_tidal::error::ApiError>,
    artistas: Result<talune_model::Page<talune_model::Artist>, talune_tidal::error::ApiError>,
    playlists: Result<talune_model::Page<talune_model::Playlist>, talune_tidal::error::ApiError>,
    strings: &i18n::RailStrings,
) -> Vec<(&'static str, fake::Rail)> {
    let mut rails = Vec::new();
    if let Ok(page) = faixas {
        let cards: Vec<fake::Card> = page.items.iter().map(card_of_track).collect();
        if !cards.is_empty() {
            rails.push((
                "faixas",
                fake::Rail {
                    title: strings.tracks.into(),
                    cards,
                },
            ));
        }
    }
    if let Ok(page) = albuns {
        let cards: Vec<fake::Card> = page.items.iter().map(card_of_album).collect();
        if !cards.is_empty() {
            rails.push((
                "albuns",
                fake::Rail {
                    title: strings.albums.into(),
                    cards,
                },
            ));
        }
    }
    if let Ok(page) = artistas {
        let cards: Vec<fake::Card> = page.items.iter().map(card_of_artist).collect();
        if !cards.is_empty() {
            rails.push((
                "artistas",
                fake::Rail {
                    title: strings.artists.into(),
                    cards,
                },
            ));
        }
    }
    if let Ok(page) = playlists {
        let cards: Vec<fake::Card> = page.items.iter().map(card_of_playlist).collect();
        if !cards.is_empty() {
            rails.push((
                "playlists",
                fake::Rail {
                    title: strings.playlists.into(),
                    cards,
                },
            ));
        }
    }
    rails
}

enum ColecaoDados {
    Cards(Vec<(fake::Card, Option<String>)>),
    Faixas(Vec<DetailTrack>),
}

/// O álbum da faixa atual para a capa animada: o que a linha já sabe
/// ou, sem ele (a fila do motor zera o álbum), o `album` da própria
/// faixa no TIDAL.
async fn atual_album_id(api: &TidalApi, track_id: u64, conhecido: Option<u64>) -> Option<u64> {
    if let Some(id) = conhecido {
        return Some(id);
    }
    api.track(talune_model::TrackId(track_id))
        .await
        .ok()
        .and_then(|t| t.album.map(|a| a.id.0))
}

/// Agora em unix ms (carimbo das escutas gravadas no banco).
fn agora_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

/// Intervalo da gravação periódica do retrato (posição+fila) no tick
/// de 250 ms: na troca de faixa a gravação é imediata (forçada); entre
/// trocas, no máximo uma a cada ~5 s.
const RETRATO_SAVE_INTERVAL: std::time::Duration = std::time::Duration::from_secs(5);

/// Venceu a hora de regravar o retrato? Sem gravação anterior, sim.
fn deve_persistir_retrato(ultimo: Option<std::time::Instant>, agora: std::time::Instant) -> bool {
    ultimo.is_none_or(|gravado| agora.duration_since(gravado) >= RETRATO_SAVE_INTERVAL)
}

/// O que o restore aplica do retrato: a posição (s) e o início da
/// escuta salvos — este último NÃO é recarimbado, para o tempo já
/// ouvido contar uma vez só ao fechar a escuta restaurada.
fn retrato_posicao_restaurada(
    position_ms: u32,
    listen_started_ms: Option<i64>,
) -> (f64, Option<i64>) {
    (f64::from(position_ms) / 1000.0, listen_started_ms)
}

/// O modo de repetição como texto no retrato do banco.
fn repeat_do_retrato(modo: talune_engine::RepeatMode) -> &'static str {
    match modo {
        talune_engine::RepeatMode::Off => "off",
        talune_engine::RepeatMode::Context => "context",
        talune_engine::RepeatMode::Track => "track",
    }
}

/// O modo de repetição do texto do retrato (desconhecido = desligado).
fn repeat_de_texto(texto: &str) -> talune_engine::RepeatMode {
    match texto {
        "context" => talune_engine::RepeatMode::Context,
        "track" => talune_engine::RepeatMode::Track,
        _ => talune_engine::RepeatMode::Off,
    }
}

/// Marca no `meta` do banco da conta de que o `settings.json` já foi
/// importado (a importação acontece uma vez por conta).
const SETTINGS_IMPORT_MARK: &str = "settings_imported_v1";

/// Importa as settings para o banco da conta uma única vez: conta nova
/// (sem marca e sem linhas) semeia o banco com a semente (o JSON que o
/// app abriu no pré-login) e grava a marca; conta importada devolve as
/// linhas do banco (que vencem o JSON). Devolve as linhas a aplicar
/// sobre as settings correntes.
async fn importar_settings_do_json_uma_vez(
    handle: &talune_library_local::LibraryHandle,
    semente: &crate::settings::Settings,
) -> Result<Vec<(String, String)>, talune_library_local::LibraryError> {
    let linhas = handle.settings_rows().await?;
    if handle.meta(SETTINGS_IMPORT_MARK).await?.is_none() && linhas.is_empty() {
        let semeadas = semente.to_kv_rows();
        handle.set_settings(semeadas.clone()).await?;
        handle.set_meta(SETTINGS_IMPORT_MARK, "1").await?;
        return Ok(semeadas);
    }
    Ok(linhas)
}

/// A fila do retrato: os ids na ordem de tocar (corrente, fila manual,
/// continuação do contexto) e o índice da corrente. Sem retrato do
/// motor (antes do primeiro `QueueChanged`, ou fila restaurada do
/// banco), vale a fila conhecida (fallback).
fn fila_do_retrato(
    visao: Option<&talune_engine::QueueView>,
    corrente: u64,
    fallback_ids: &[String],
    fallback_index: usize,
) -> (Vec<String>, usize) {
    let Some(visao) = visao else {
        return (fallback_ids.to_vec(), fallback_index);
    };
    let mut ids: Vec<String> = Vec::new();
    if let Some(atual) = &visao.current {
        ids.push(atual.id.to_string());
    }
    ids.extend(visao.queued.iter().map(|t| t.id.to_string()));
    ids.extend(visao.next_up.iter().map(|t| t.id.to_string()));
    let corrente = corrente.to_string();
    if !ids.contains(&corrente) {
        ids.insert(0, corrente.clone());
    }
    let index = ids.iter().position(|id| *id == corrente).unwrap_or(0);
    (ids, index)
}

/// O álbum que uma linha do detail conhece para `track_id` (a fila do
/// motor remonta a faixa atual sem álbum; a origem da barra se perde
/// quando ninguém repõe daqui).
fn album_da_faixa(rows: &[DetailTrack], track_id: u64) -> Option<(u64, String, Option<String>)> {
    rows.iter().find(|t| t.id == track_id).and_then(|t| {
        t.album_id.map(|id| {
            (
                id,
                t.album_title.clone().unwrap_or_default(),
                t.album_cover.clone(),
            )
        })
    })
}

/// `(id, nome)` dos artistas da faixa atual, para gravar escuta e
/// retrato do now-playing no banco.
fn pares_artistas(atual: &CurrentNow) -> Vec<(String, String)> {
    if atual.artist_ids.is_empty() {
        return if atual.artist.is_empty() {
            Vec::new()
        } else {
            vec![(String::new(), atual.artist.clone())]
        };
    }
    let nomes: Vec<&str> = atual.artist.split(", ").collect();
    atual
        .artist_ids
        .iter()
        .enumerate()
        .map(|(i, id)| {
            (
                id.to_string(),
                nomes.get(i).copied().unwrap_or_default().to_string(),
            )
        })
        .collect()
}

fn rows_of(tracks: &[talune_model::Track]) -> Vec<DetailTrack> {
    tracks
        .iter()
        .map(|t| DetailTrack {
            id: t.id.0,
            title: t.title.clone(),
            artist: t
                .artists
                .first()
                .map(|a| a.name.clone())
                .unwrap_or_default(),
            duration_secs: t.duration_secs,
            artist_ids: t.artists.iter().map(|a| a.id.0).collect(),
            album_id: t.album.as_ref().map(|a| a.id.0),
            album_title: t.album.as_ref().map(|a| a.title.clone()),
            album_year: None,
            album_cover: t
                .album
                .as_ref()
                .and_then(|a| a.cover.as_ref())
                .map(|img| img.url(640, 640)),
            explicito: t.explicit,
            ai: t.ai,
        })
        .collect()
}

/// A faixa onde o "Continuar" do hero começa: a faixa atual quando a
/// coleção do cartão é a que já está na fila (e a atual está nela);
/// senão a primeira do cartão; `None` sem faixas.
pub fn continue_target(
    card_id: &str,
    queue_context: Option<&str>,
    current_track: Option<u64>,
    card_tracks: &[u64],
) -> Option<u64> {
    let primeira = card_tracks.first().copied()?;
    match (queue_context, current_track) {
        (Some(fila), Some(atual)) if fila == card_id && card_tracks.contains(&atual) => Some(atual),
        _ => Some(primeira),
    }
}

/// As faixas da coleção prontas para mostrar e tocar: aplica o filtro
/// de explícitas e a ordenação da espécie "faixas" sobre a lista cheia.
fn faixas_da_colecao(
    faixas: &[DetailTrack],
    filtrar_explicitas: bool,
    ordem: &str,
) -> Vec<DetailTrack> {
    let mut itens: Vec<DetailTrack> = faixas
        .iter()
        .filter(|t| !filtrar_explicitas || !t.explicito)
        .cloned()
        .collect();
    match ordem {
        "alphabetical" => itens.sort_by_key(|a| a.title.to_lowercase()),
        "artist" => itens.sort_by_key(|a| a.artist.to_lowercase()),
        _ => {}
    }
    itens
}

/// "12 de maio de 2026" (ou o padrão do locale) a partir do ISO do TIDAL,
/// como `formatarDataLancamento` da 1422.
fn formatar_data_lancamento(iso: &str, strings: &i18n::RailStrings) -> Option<String> {
    let mut partes = iso.split('-');
    let ano: u32 = partes.next()?.parse().ok()?;
    let mes: usize = partes.next()?.parse().ok()?;
    let dia: u32 = partes.next()?.parse().ok()?;
    let nome = strings.months.get(mes.checked_sub(1)?)?;
    Some(
        strings
            .date_long
            .replace("{d}", &dia.to_string())
            .replace("{m}", nome)
            .replace("{y}", &ano.to_string()),
    )
}

/// As partes da linha de detalhes do álbum (`CabecalhoAlbum.svelte`,
/// `detalhes`): ano · "N faixas" · duração (`fmt_mmss`). Sem ano quando
/// o TIDAL não mandou `release_date`; o rodapé (`rodape-album`) usa as
/// mesmas partes sem o ano.
fn partes_album(
    album: &talune_model::Album,
    strings: &i18n::RailStrings,
    com_ano: bool,
) -> Vec<String> {
    let mut partes = Vec::new();
    if com_ano
        && let Some(ano) = album
            .release_date
            .as_deref()
            .map(str::trim)
            .filter(|d| d.len() >= 4)
            .and_then(|d| d.get(..4))
            .filter(|a| a.chars().all(|c| c.is_ascii_digit()))
    {
        partes.push(ano.to_string());
    }
    if album.number_of_tracks > 0 {
        let rotulo = if album.number_of_tracks == 1 {
            strings.tracks_one
        } else {
            strings.tracks_many
        };
        partes.push(format!("{} {rotulo}", album.number_of_tracks));
    }
    if album.duration_secs > 0 {
        partes.push(fmt_mmss(f64::from(album.duration_secs)));
    }
    partes
}

/// A linha de detalhes do cabeçalho do álbum (`CabecalhoAlbum.svelte`,
/// `detalhes`): ano · "N faixas" · duração (`fmt_mmss`). Sem ano quando
/// o TIDAL não mandou `release_date`.
fn meta_album(album: &talune_model::Album, strings: &i18n::RailStrings) -> String {
    partes_album(album, strings, true).join(" · ")
}

/// O ícone Master do cabeçalho do álbum (`IconeMaster.svelte`, que só
/// mostra com tier `hi_res`/`hi_res_192`): aqui vale o selo do herói
/// (`quality_badge_of`) em MAX, com as tags e a qualidade do álbum.
fn selo_master_do_album(album: &talune_model::Album) -> bool {
    talune_model::quality_badge_of(&album.quality_tags, album.quality)
        == Some(talune_model::AudioQuality::HiResLossless)
}

/// Os tocados recentes viram linhas da barra como no bkp: só
/// álbum/artista/playlist, sem repetir o mesmo item, teto de 5.
fn detailtrack_of_engine(t: &talune_engine::Track) -> DetailTrack {
    DetailTrack {
        id: t.id,
        title: t.title.clone(),
        artist: t.artist.clone(),
        duration_secs: t.duration_secs,
        artist_ids: t.artist_ids.clone(),
        album_id: None,
        album_title: None,
        album_year: None,
        album_cover: None,
        explicito: false,
        ai: false,
    }
}

fn alvo_do_card(card: &fake::Card) -> Option<MenuAlvo> {
    match card.tipo {
        fake::CardTipo::Album => {
            let id = card.id.strip_prefix("album-")?.parse().ok()?;
            Some(MenuAlvo::Album {
                id,
                title: card.title.clone(),
                subtitle: card.subtitle.clone(),
                cover: card.image.clone(),
                artistas: Vec::new(),
            })
        }
        fake::CardTipo::Artist => {
            let id = card.id.strip_prefix("artist-")?.parse().ok()?;
            Some(MenuAlvo::Artist {
                id,
                title: card.title.clone(),
                cover: card.image.clone(),
            })
        }
        fake::CardTipo::Playlist => {
            let uuid = card.id.strip_prefix("playlist-")?.to_string();
            Some(MenuAlvo::Playlist(SidebarPlaylist {
                uuid,
                title: card.title.clone(),
                cover: card.image.clone(),
            }))
        }
        fake::CardTipo::Track => {
            let id = card.id.strip_prefix("track-")?.parse().ok()?;
            Some(MenuAlvo::Track(DetailTrack {
                id,
                title: card.title.clone(),
                artist: card.subtitle.clone(),
                duration_secs: card.duration_secs.unwrap_or(0),
                artist_ids: Vec::new(),
                album_id: None,
                album_title: None,
                album_year: None,
                album_cover: card.image.clone(),
                explicito: card.explicito,
                ai: false,
            }))
        }
        _ => None,
    }
}

fn engine_track_of(t: &DetailTrack) -> talune_engine::Track {
    talune_engine::Track {
        id: t.id,
        title: t.title.clone(),
        artist: t.artist.clone(),
        duration_secs: t.duration_secs,
        isrc: None,
        artist_ids: t.artist_ids.clone(),
    }
}

fn montar_atividade(itens: Vec<talune_model::RecentItem>) -> Vec<(String, SidebarRecent)> {
    let mut vistos: Vec<String> = Vec::new();
    let mut saida = Vec::new();
    for item in itens {
        let (recente, tocada_em) = match item {
            talune_model::RecentItem::Album(album, quando) => (
                SidebarRecent {
                    title: album.title.clone(),
                    subtipo: {
                        let nomes: Vec<String> =
                            album.artists.iter().map(|a| a.name.clone()).collect();
                        let texto = nomes.join(", ");
                        if texto.is_empty() { None } else { Some(texto) }
                    },
                    cover: album.cover.as_ref().map(|img| img.url(640, 640)),
                    destino: RecentDestino::Album(album.id.0),
                    eh_artista: false,
                },
                quando,
            ),
            talune_model::RecentItem::Artist(artist, quando) => (
                SidebarRecent {
                    title: artist.name.clone(),
                    subtipo: None,
                    cover: artist.picture.as_ref().map(|img| img.url(480, 480)),
                    destino: RecentDestino::Artist(artist.id.0),
                    eh_artista: true,
                },
                quando,
            ),
            talune_model::RecentItem::Playlist(playlist, quando) => (
                SidebarRecent {
                    title: playlist.title.clone(),
                    subtipo: playlist
                        .creator_name
                        .clone()
                        .filter(|x| !x.trim().is_empty()),
                    cover: playlist
                        .square_image
                        .as_ref()
                        .or(playlist.image.as_ref())
                        .map(|img| img.url(480, 480)),
                    destino: RecentDestino::Playlist(playlist.id.0.clone()),
                    eh_artista: false,
                },
                quando,
            ),
            talune_model::RecentItem::Track(_, _) => continue,
        };
        let chave = match &recente.destino {
            RecentDestino::Album(id) => format!("album:{id}"),
            RecentDestino::Artist(id) => format!("artist:{id}"),
            RecentDestino::Playlist(uuid) => format!("playlist:{uuid}"),
        };
        if vistos.contains(&chave) {
            continue;
        }
        vistos.push(chave);
        let data = tocada_em
            .split('T')
            .next()
            .unwrap_or(&tocada_em)
            .to_string();
        saida.push((data, recente));
        if saida.len() >= 30 {
            break;
        }
    }
    saida
}

fn montar_recentes(itens: Vec<talune_model::RecentItem>) -> Vec<SidebarRecent> {
    let mut vistos: Vec<String> = Vec::new();
    let mut saida = Vec::new();
    for item in itens {
        let recente = match item {
            talune_model::RecentItem::Album(album, _) => {
                let chave = format!("album:{}", album.id.0);
                if vistos.contains(&chave) {
                    continue;
                }
                vistos.push(chave);
                let nomes: Vec<String> = album.artists.iter().map(|a| a.name.clone()).collect();
                let subtipo = nomes.join(", ");
                SidebarRecent {
                    title: album.title.clone(),
                    subtipo: if subtipo.is_empty() {
                        None
                    } else {
                        Some(subtipo)
                    },
                    cover: album.cover.as_ref().map(|img| img.url(640, 640)),
                    destino: RecentDestino::Album(album.id.0),
                    eh_artista: false,
                }
            }
            talune_model::RecentItem::Artist(artist, _) => {
                let chave = format!("artist:{}", artist.id.0);
                if vistos.contains(&chave) {
                    continue;
                }
                vistos.push(chave);
                SidebarRecent {
                    title: artist.name.clone(),
                    subtipo: None,
                    cover: artist.picture.as_ref().map(|img| img.url(480, 480)),
                    destino: RecentDestino::Artist(artist.id.0),
                    eh_artista: true,
                }
            }
            talune_model::RecentItem::Playlist(playlist, _) => {
                let chave = format!("playlist:{}", playlist.id.0);
                if vistos.contains(&chave) {
                    continue;
                }
                vistos.push(chave);
                SidebarRecent {
                    title: playlist.title.clone(),
                    subtipo: playlist
                        .creator_name
                        .clone()
                        .filter(|s| !s.trim().is_empty()),
                    cover: playlist
                        .square_image
                        .as_ref()
                        .or(playlist.image.as_ref())
                        .map(|img| img.url(480, 480)),
                    destino: RecentDestino::Playlist(playlist.id.0.clone()),
                    eh_artista: false,
                }
            }
            talune_model::RecentItem::Track(_, _) => continue,
        };
        saida.push(recente);
        if saida.len() >= 5 {
            break;
        }
    }
    saida
}

fn fmt_mmss(secs: f64) -> String {
    let total = secs.max(0.0) as u64;
    format!("{}:{:02}", total / 60, total % 60)
}

/// Carga do arrasto da barra de progresso: ativa o `on_drag_move` da faixa.
#[derive(Clone, Copy)]
struct SeekDrag;

/// Carga do arrasto do volume: ativa o `on_drag_move` do trilho.
#[derive(Clone, Copy)]
struct VolumeDrag;

/// Carga do arrasto do slider do teto do cache: ativa o `on_drag_move`
/// do trilho (mesmo molde do volume, só muda o destino do passo).
#[derive(Clone, Copy)]
struct LimiteCapasDrag;

/// Fantasma invisível do arrasto dos sliders (o `on_drag` exige uma vista).
struct SliderDragGhost;

impl Render for SliderDragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Decide se o popover de volume fica aberto: basta um dos sinais
/// (mouse no ícone, no popover ou arrasto em curso). Pura para cobrir
/// a tabela-verdade em teste — o vão entre ícone e popover passa pelos
/// dois `on_hover` em sequência, e sem o OU o popover fecharia no meio
/// do caminho.
pub fn volume_popup_should_stay_open(
    icon_hovered: bool,
    popup_hovered: bool,
    dragging: bool,
) -> bool {
    icon_hovered || popup_hovered || dragging
}

/// Fração do cursor sobre a faixa: na horizontal lê x, na vertical lê y
/// invertido (topo cheio). Fora da faixa fixa nos extremos; tamanho
/// zerado devolve 0.0 em vez de NaN.
fn fraction_at(bounds: Bounds<Pixels>, position: Point<Pixels>, axis: Axis) -> f32 {
    match axis {
        Axis::Horizontal => {
            if bounds.size.width.as_f32() <= 0.0 {
                return 0.0;
            }
            ((position.x - bounds.origin.x) / bounds.size.width).clamp(0.0, 1.0)
        }
        Axis::Vertical => {
            if bounds.size.height.as_f32() <= 0.0 {
                return 0.0;
            }
            (1.0 - (position.y - bounds.origin.y) / bounds.size.height).clamp(0.0, 1.0)
        }
    }
}

impl Shell {
    /// Fração exibida na barra: o preview do arrasto vence a posição do motor.
    fn fracao_posicao(&self, duracao: f64) -> f32 {
        if let Some(previa) = self.seek_preview {
            return previa;
        }
        if duracao > 0.0 {
            (self.position_secs / duracao).clamp(0.0, 1.0) as f32
        } else {
            0.0
        }
    }

    /// Começa o preview da posição sem enviar nada ao motor.
    fn preview_seek(&mut self, fracao: f32) {
        self.seek_dragging = true;
        self.seek_preview = Some(fracao);
        if let Some(duracao) = self
            .current_track
            .as_ref()
            .map(|c| f64::from(c.duration_secs))
            && duracao > 0.0
        {
            self.position_secs = f64::from(fracao) * duracao;
        }
    }

    /// Encerra o arrasto enviando um único `Command::Seek` ao motor.
    fn commit_seek_preview(&mut self, cx: &mut Context<Self>) {
        self.seek_dragging = false;
        if let Some(fracao) = self.seek_preview.take()
            && let Some(duracao) = self
                .current_track
                .as_ref()
                .map(|c| f64::from(c.duration_secs))
            && duracao > 0.0
        {
            let posicao = f64::from(fracao) * duracao;
            if let Some(handle) = &self.engine {
                handle.send(talune_engine::Command::Seek(posicao));
            }
            self.position_secs = posicao;
        }
        cx.notify();
    }

    /// Aplica o volume ao vivo durante o arrasto.
    fn apply_volume(&mut self, fracao: f32, cx: &mut Context<Self>) {
        self.volume_dragging = true;
        self.volume = fracao;
        if fracao > 0.0 {
            self.prev_volume = fracao;
        }
        if let Some(handle) = &self.engine {
            handle.send(talune_engine::Command::SetVolume(fracao));
        }
        cx.notify();
    }

    /// Encerra o arrasto do volume (o valor já foi aplicado ao vivo).
    fn end_volume_drag(&mut self, cx: &mut Context<Self>) {
        self.volume_dragging = false;
        cx.notify();
    }

    /// Aplica o passo do slider do teto do cache (clique ou arrasto no
    /// trilho): grava como os outros Ajustes e o teto vale na hora.
    fn aplicar_passo_capas(&mut self, passo: usize, cx: &mut Context<Self>) {
        let (gb, sem_limite) =
            crate::cover_cache::aplicar_passo(passo, self.settings.cover_cache_max_gb);
        self.settings.cover_cache_max_gb = gb;
        self.settings.cover_cache_unlimited = sem_limite;
        let _ = self.persist_settings();
        cx.notify();
    }

    /// Encerra o arrasto do slider do teto (o passo já foi aplicado).
    fn encerrar_arrasto_capas(&mut self, cx: &mut Context<Self>) {
        self.limite_capas_arrastando = false;
        cx.notify();
    }

    /// O passo do trilho sob o cursor: fração 0..=1 vira 0..=`pontos`-1
    /// (o ponto mais próximo; fora da faixa fixa nos extremos).
    fn passo_capas_em(
        &self,
        bounds: Bounds<Pixels>,
        posicao: Point<Pixels>,
        pontos: usize,
    ) -> usize {
        let pontos = pontos.max(2);
        let fracao = fraction_at(bounds, posicao, Axis::Horizontal);
        (fracao * (pontos - 1) as f32).round() as usize
    }
}

fn icon(name: &str, tint: u32) -> Icon {
    icon_sized(name, tint, 20.0)
}

fn icon_sized(name: &str, tint: u32, size_px: f32) -> Icon {
    Icon::empty()
        .path(format!("talune/icons/{name}.svg"))
        .with_size(px(size_px))
        .text_color(gpui_kit::rgba(tint))
}

/// Altura total da pill flutuante: respiro externo (12+12) +
/// py interno (4+4) + capa (`COVER_PLAYER`).
const ALTURA_PILL: f32 = 84.0;

/// O rótulo da pílula de qualidade, puro: o formato do stream vence;
/// senão vale a qualidade REAL (menor que a pedida no downgrade) e, sem
/// ela, o tier salvo da última faixa (fallback do boot/sem stream);
/// sem real, salva nem formato, o slot fica vazio.
fn quality_label_of(
    actual: Option<talune_model::AudioQuality>,
    saved: Option<talune_model::AudioQuality>,
    stream_format: Option<(u32, u32)>,
) -> String {
    match stream_format {
        Some((bits, taxa)) => {
            format!("{bits}-BIT {:.1} KHZ", f64::from(taxa) / 1000.0)
        }
        None => actual
            .or(saved)
            .map(|q| q.label().to_string())
            .unwrap_or_default(),
    }
}

/// O selo ganha borda quando há algo para mostrar: formato, tier real
/// ou tier salvo. Sem nada disso, o slot só reserva o espaço (pílula
/// nunca vazia-bordada).
fn quality_has_border(
    actual: Option<talune_model::AudioQuality>,
    saved: Option<talune_model::AudioQuality>,
    stream_format: Option<(u32, u32)>,
) -> bool {
    actual.is_some() || saved.is_some() || stream_format.is_some()
}

/// A cor do selo de qualidade, pura, com a MESMA precedência do rótulo:
/// o formato do stream vence — PCM comum é teal (lossless), hi-res de
/// verdade (≥24 bits ou >48 kHz) é dourado, qualquer tier. Sem formato,
/// vale o tier real e, sem ele, o salvo (MAX dourado, LOSSLESS teal,
/// HIGH/LOW cinza, como na pílula de referência do TidalGPUI); sem tier
/// nem formato, a cor neutra do slot. A cor é sempre derivada do tier
/// via `color::QUALITY_*`, nunca persistida.
fn quality_color_of(
    actual: Option<talune_model::AudioQuality>,
    saved: Option<talune_model::AudioQuality>,
    stream_format: Option<(u32, u32)>,
) -> u32 {
    if let Some((bits, taxa)) = stream_format {
        if bits >= 24 || taxa > 48_000 {
            return color::QUALITY_HI_RES;
        }
        return color::QUALITY_LOSSLESS;
    }
    match actual.or(saved) {
        Some(talune_model::AudioQuality::HiResLossless) => color::QUALITY_HI_RES,
        Some(talune_model::AudioQuality::Lossless) => color::QUALITY_LOSSLESS,
        Some(talune_model::AudioQuality::High | talune_model::AudioQuality::Low) | None => {
            color::QUALITY_LOW
        }
    }
}

/// Folga inferior da fila como aside: acima da barra no modo
/// compacto, acima da pill no modo completo.
fn queue_bottom_offset(player_mode: &str) -> Pixels {
    if player_mode == "completa" {
        px(ALTURA_PILL + 12.0)
    } else {
        px(size::PLAYER_BAR + 12.0)
    }
}

/// Destino do bloco foto/perfil na topbar: Ajustes quando logada (a
/// sidebar não tem mais o item); deslogada o pill "Entrar" abre o Auth.
fn destino_foto(logada: bool) -> View {
    if logada { View::Settings } else { View::Auth }
}

/// Folga inferior da sidebar com a barra full-bleed: a coluna
/// termina acima da barra/pill — a mesma conta da fila como aside.
fn sidebar_bottom_offset(player_mode: &str) -> Pixels {
    queue_bottom_offset(player_mode)
}

/// Botão de janela desenhado pelo app (fechar/minimizar/maximizar).
#[derive(Clone, Copy, PartialEq, Eq)]
enum BotaoJanela {
    Fechar,
    Minimizar,
    Maximizar,
}

/// Lado e ordem dos botões como no Plasma (kwinrc
/// [org.kde.kdecoration2] ButtonsOnLeft/Right); sem as chaves,
/// padrão Windows/GNOME à direita.
fn layout_botoes() -> (Vec<BotaoJanela>, Vec<BotaoJanela>) {
    static CACHE: std::sync::OnceLock<(Vec<BotaoJanela>, Vec<BotaoJanela>)> =
        std::sync::OnceLock::new();
    CACHE
        .get_or_init(|| {
            #[cfg(target_os = "linux")]
            let mapa = |letra: char| match letra {
                'X' => Some(BotaoJanela::Fechar),
                'I' => Some(BotaoJanela::Minimizar),
                'A' => Some(BotaoJanela::Maximizar),
                _ => None,
            };
            // O kwinrc só existe no Linux (Plasma); nos demais o
            // padrão é botões à direita (Min, Max, Fechar).
            #[cfg(target_os = "linux")]
            let (esq, dir): (Vec<BotaoJanela>, Vec<BotaoJanela>) = {
                let config = std::env::var_os("XDG_CONFIG_HOME")
                    .map(std::path::PathBuf::from)
                    .or_else(|| {
                        std::env::var_os("HOME")
                            .map(|h| std::path::PathBuf::from(h).join(".config"))
                    })
                    .map(|d| d.join("kwinrc"));
                let mut achou = false;
                let mut esq: Vec<BotaoJanela> = Vec::new();
                let mut dir: Vec<BotaoJanela> = Vec::new();
                if let Some(caminho) = config
                    && let Ok(texto) = std::fs::read_to_string(&caminho)
                {
                    let mut na_secao = false;
                    for linha in texto.lines() {
                        let l = linha.trim();
                        if l.starts_with('[') {
                            na_secao = l.eq_ignore_ascii_case("[org.kde.kdecoration2]");
                            continue;
                        }
                        if na_secao && let Some(v) = l.strip_prefix("ButtonsOnLeft=") {
                            achou = true;
                            esq = v.chars().filter_map(mapa).collect();
                        }
                        if na_secao && let Some(v) = l.strip_prefix("ButtonsOnRight=") {
                            achou = true;
                            dir = v.chars().filter_map(mapa).collect();
                        }
                    }
                }
                if !achou {
                    dir = vec![
                        BotaoJanela::Minimizar,
                        BotaoJanela::Maximizar,
                        BotaoJanela::Fechar,
                    ];
                }
                (esq, dir)
            };
            #[cfg(not(target_os = "linux"))]
            let (esq, dir): (Vec<BotaoJanela>, Vec<BotaoJanela>) = (
                Vec::new(),
                vec![
                    BotaoJanela::Minimizar,
                    BotaoJanela::Maximizar,
                    BotaoJanela::Fechar,
                ],
            );
            (esq, dir)
        })
        .clone()
}

/// De que lado fica o botão ☰: oposto aos botões de janela (o
/// kwinrc manda; no macOS as traffic lights ficam à esquerda e nos
/// demais o padrão é botões à direita).
fn menu_a_direita(tem_botoes_esq: bool, mac: bool) -> bool {
    mac || tem_botoes_esq
}

/// Grupo de botões de janela com glifos próprios: caixas de 46px no
/// Windows; fora dele círculos de 28px estilo Breeze (glifo de 12px,
/// respiro de 4px entre eles; a margem de 6px até a borda vem da zona).
fn grupo_botoes(
    kinds: &[BotaoJanela],
    maximizada: bool,
    cx: &mut Context<Shell>,
) -> gpui_kit::AnyElement {
    if kinds.is_empty() {
        return div().into_any_element();
    }
    #[cfg(target_os = "windows")]
    {
        let mut g = div().flex().items_center().h_full().flex_shrink_0();
        for &botao in kinds {
            let (id, icone) = icone_botao(botao, maximizada);
            // Hit-test nativo no Windows: a área informa ao SO o papel
            // do botão (Fechar/Min/Max) em vez do app mover a janela.
            let btn = div()
                .id(id)
                .w(px(46.0))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .window_control_area(area_botao(botao));
            let btn = match botao {
                BotaoJanela::Fechar => btn.hover(|st| st.bg(gpui_kit::rgba(color::DANGER))),
                _ => btn
                    .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                    .active(|st| st.bg(gpui_kit::rgba(color::OVERLAY_PRESSED))),
            };
            let btn = btn
                .on_click(
                    cx.listener(move |shell: &mut Shell, _, window, _| match botao {
                        BotaoJanela::Fechar => {
                            // Com bandeja o predicado já removeu (some da
                            // barra); sem bandeja, remove aqui e sai.
                            if crate::fechar_ou_esconder(window, shell.settings.fechar_para_bandeja)
                            {
                                window.remove_window();
                            }
                        }
                        BotaoJanela::Minimizar => {
                            // Na bandeja, minimizar esconde (remove) em vez
                            // de ir à barra; a bandeja reabre.
                            if shell.settings.fechar_para_bandeja {
                                window.remove_window();
                            } else {
                                window.minimize_window();
                            }
                        }
                        // No Windows o hit-test nativo (Max) assume o clique.
                        BotaoJanela::Maximizar => {
                            #[cfg(not(target_os = "windows"))]
                            window.zoom_window();
                        }
                    }),
                )
                .child(icon_sized(icone, color::TEXT_PRIMARY, 16.0));
            g = g.child(btn);
        }
        g.into_any_element()
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut g = div()
            .flex()
            .items_center()
            .h_full()
            .flex_shrink_0()
            .gap(px(4.0));
        for &botao in kinds {
            let (id, icone) = icone_botao(botao, maximizada);
            let btn = div()
                .id(id)
                .w(px(28.0))
                .h(px(28.0))
                .rounded(px(size::RADIUS_PILL))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .window_control_area(area_botao(botao));
            let btn = match botao {
                BotaoJanela::Fechar => btn
                    .hover(|st| st.bg(gpui_kit::rgba(color::DANGER)))
                    .active(|st| st.bg(gpui_kit::rgba(color::OVERLAY_PRESSED))),
                _ => btn
                    .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                    .active(|st| st.bg(gpui_kit::rgba(color::OVERLAY_PRESSED))),
            };
            let btn = btn
                .on_click(
                    cx.listener(move |shell: &mut Shell, _, window, _| match botao {
                        BotaoJanela::Fechar => {
                            // Com bandeja o predicado já removeu (some da
                            // barra); sem bandeja, remove aqui e sai.
                            if crate::fechar_ou_esconder(window, shell.settings.fechar_para_bandeja)
                            {
                                window.remove_window();
                            }
                        }
                        BotaoJanela::Minimizar => {
                            // Na bandeja, minimizar esconde (remove) em vez
                            // de ir à barra; a bandeja reabre.
                            if shell.settings.fechar_para_bandeja {
                                window.remove_window();
                            } else {
                                window.minimize_window();
                            }
                        }
                        // No Windows o hit-test nativo (Max) assume o clique.
                        BotaoJanela::Maximizar => {
                            #[cfg(not(target_os = "windows"))]
                            window.zoom_window();
                        }
                    }),
                )
                // TEXT_PRIMARY é branco puro (#FFFFFF): glifo branco
                // sobre o círculo DANGER do Fechar, inclusive no hover.
                .child(icon_sized(icone, color::TEXT_PRIMARY, 12.0));
            g = g.child(btn);
        }
        g.into_any_element()
    }
}

/// Id e glifo de cada botão de janela.
fn icone_botao(botao: BotaoJanela, maximizada: bool) -> (&'static str, &'static str) {
    match botao {
        BotaoJanela::Fechar => ("titlebar-close", "window-close"),
        BotaoJanela::Minimizar => ("titlebar-minimize", "window-minimize"),
        BotaoJanela::Maximizar => (
            "titlebar-maximize",
            if maximizada {
                "window-restore"
            } else {
                "window-maximize"
            },
        ),
    }
}

/// Hit-test nativo de cada botão (o SO assume o papel em vez do app
/// mover a janela).
fn area_botao(botao: BotaoJanela) -> gpui_kit::WindowControlArea {
    match botao {
        BotaoJanela::Fechar => gpui_kit::WindowControlArea::Close,
        BotaoJanela::Minimizar => gpui_kit::WindowControlArea::Min,
        BotaoJanela::Maximizar => gpui_kit::WindowControlArea::Max,
    }
}

/// Seções da página do artista, em ordem fixa de exibição: a bio fecha
/// a página, depois da discografia e dos similares.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SecaoArtista {
    Discografia,
    Similares,
    Bio,
}

/// Ordem fixa das seções do artista: só inclui as presentes, e a bio
/// sempre por último.
fn secoes_do_artista(
    tem_discografia: bool,
    tem_similares: bool,
    tem_bio: bool,
) -> Vec<SecaoArtista> {
    let mut secoes = Vec::with_capacity(3);
    if tem_discografia {
        secoes.push(SecaoArtista::Discografia);
    }
    if tem_similares {
        secoes.push(SecaoArtista::Similares);
    }
    if tem_bio {
        secoes.push(SecaoArtista::Bio);
    }
    secoes
}

/// Grupos da discografia, como os chips da página do artista no TIDAL
/// separam (os 3 filtros v1 que `TidalApi::artist_albums` aceita).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SecaoDiscografia {
    Albums,
    SinglesEps,
    Compilations,
}

/// Uma seção da discografia: o título (i18n) e os cartões do filtro.
#[derive(Clone, Debug)]
struct DiscografiaSecao {
    kind: SecaoDiscografia,
    titulo: String,
    cards: Vec<fake::Card>,
}

/// Monta as seções da discografia na ordem fixa (álbuns, singles/EPs,
/// coletâneas); seção vazia some.
fn secoes_discografia(
    albuns: Vec<fake::Card>,
    eps: Vec<fake::Card>,
    comps: Vec<fake::Card>,
    strings: &i18n::RailStrings,
) -> Vec<DiscografiaSecao> {
    let mut secoes = Vec::with_capacity(3);
    if !albuns.is_empty() {
        secoes.push(DiscografiaSecao {
            kind: SecaoDiscografia::Albums,
            titulo: strings.albums.to_string(),
            cards: albuns,
        });
    }
    if !eps.is_empty() {
        secoes.push(DiscografiaSecao {
            kind: SecaoDiscografia::SinglesEps,
            titulo: strings.singles_eps.to_string(),
            cards: eps,
        });
    }
    if !comps.is_empty() {
        secoes.push(DiscografiaSecao {
            kind: SecaoDiscografia::Compilations,
            titulo: strings.compilations.to_string(),
            cards: comps,
        });
    }
    secoes
}

/// Critério do "Ver tudo" como no TidalGPUI (`shelf` em
/// `shell/pages/cards.rs`): o botão só aparece quando o trilho tem
/// overflow real (`max_offset().x > 1.0`), não por contagem de cartões.
fn ver_tudo_visivel(max_offset_x: f32) -> bool {
    max_offset_x > 1.0
}

/// Dispositivos de saída para o seletor das configurações, como
/// `(id, nome)`: o Linux enumera o ALSA e o Windows o WASAPI
/// (`audio_out::devices`); nas outras plataformas o seletor fica sem
/// opções (o backend compartilhado não enumera).
#[cfg(target_os = "linux")]
fn dispositivos_audio() -> Vec<(String, String)> {
    audio_out::devices()
        .iter()
        .map(|d| (d.id.clone(), d.name.clone()))
        .collect()
}

#[cfg(target_os = "windows")]
fn dispositivos_audio() -> Vec<(String, String)> {
    audio_out::devices()
        .iter()
        .map(|d| (d.id.clone(), d.name.clone()))
        .collect()
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn dispositivos_audio() -> Vec<(String, String)> {
    Vec::new()
}

impl Shell {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        api: Option<Arc<TidalApi>>,
        settings: crate::settings::Settings,
        dirs: Option<talune_platform::paths::AppDirs>,
        fell_back: bool,
        gpu_label: String,
    ) -> Self {
        let locale = settings.locale;
        let transparencia_ini = settings.transparency;
        let estado_menu_global = std::sync::Arc::new(std::sync::Mutex::new(
            crate::globalmenu::EstadoMenuGlobal::default(),
        ));
        #[cfg(target_os = "linux")]
        {
            let (tx_menu, rx_menu) =
                async_channel::unbounded::<crate::globalmenu::AcaoMenuGlobal>();
            crate::globalmenu::iniciar(estado_menu_global.clone(), tx_menu);
            cx.spawn(async move |this, cx| {
                while let Ok(acao) = rx_menu.recv().await {
                    let _ = this.update(cx, |shell, cx| {
                        shell.aplicar_acao_menu_global(acao, cx);
                    });
                }
            })
            .detach();
        }
        // Sem semente pré-login: a última reprodução volta do banco
        // da conta no `load_real` (`restaurar_agora_do_banco`, pós-login).
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        // Tema nativo: redesenha quando o global muda (watcher/toggle) e
        // relê a foto do SO quando a plataforma troca a aparência.
        let vigia_tema = cx.observe_global::<crate::theme::NativeTheme>(|_, cx| {
            cx.notify();
        });
        let vigia_aparencia = window.observe_window_appearance(|_window, cx| {
            // Releitura fora da thread da janela: no Linux são chamadas
            // D-Bus bloqueantes, no macOS um subprocesso `defaults`.
            let leitura = cx
                .background_executor()
                .spawn(async { crate::theme::native::snapshot() });
            cx.spawn(async move |cx| {
                let snap = leitura.await;
                cx.update(|cx| crate::theme::atualizar_snapshot(cx, snap));
            })
            .detach();
        });
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(i18n::rail(locale).search));
        cx.subscribe(&search_input, |this, _, event, cx| {
            match event {
                InputEvent::Focus => this.search_focused = true,
                InputEvent::Blur => {
                    this.search_focused = false;
                    if this.search_query.is_empty() {
                        this.search_expanded = false;
                    }
                }
                _ => {}
            }
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.search_query = this.search_input.read(cx).value().to_string();
                this.go_to(View::Search, cx);
                this.run_search(cx);
                cx.notify();
            }
        })
        .detach();
        // Nível inicial do now-playing: o guardado do programa em disco
        // (o hardware recomeça sempre no topo, por isso só o `Software`
        // persiste). O tipo do adaptador wgpu não chega à shell (o
        // contexto mora no toolkit vendorizado, fora de `vendor/` não há
        // como consultá-lo daqui), então nunca conta como software.
        let cover_tier = {
            let saved = dirs
                .as_ref()
                .map(|dirs| {
                    crate::video_quality::load_tier(
                        &dirs.cache,
                        crate::video_quality::DecoderKind::Software,
                    )
                })
                .unwrap_or(None);
            crate::video_quality::start_tier(false, saved)
        };
        let mut this = Self {
            view: View::Home,
            fell_back,
            gpu_label,
            discrete_label: if settings.prefer_discrete_gpu {
                "ligada".into()
            } else {
                "desligada".into()
            },
            locale_name: i18n::locale_name(locale).into(),
            strings: i18n::rail(locale),
            ui_scale: settings.ui_scale,
            settings,
            dirs,
            rails: Vec::new(),
            rails_real: false,
            home_tab: HomeTab::default(),
            home_editorial: None,
            home_uploads: None,
            home_tab_failed: None,
            search_input,
            search_query: String::new(),
            api: api.clone(),
            playing: false,
            engine: None,
            quality_shared: None,
            actual_quality: None,
            last_quality: None,
            actual_quality_shared: None,
            quality_popover_open: false,
            current_track: None,
            current_context: String::new(),
            sidebar_auto: false,
            selected_track: None,
            stream_format: None,
            track_covers: std::collections::HashMap::new(),
            position_secs: 0.0,
            seek_preview: None,
            volume: 1.0,
            prev_volume: 1.0,
            seek_bounds: None,
            volume_bounds: None,
            seek_dragging: false,
            volume_dragging: false,
            limite_capas_bounds: None,
            limite_capas_arrastando: false,
            seek_hover: false,
            sidebar_header_hover: false,
            volume_hover: false,
            volume_popup_open: false,
            volume_popup_bounds: None,
            volume_track_bounds: None,
            volume_icon_bounds: None,
            volume_icon_hovered: false,
            volume_popup_hovered: false,
            menu_global_estado: estado_menu_global,
            app_menu_open: false,
            menu_btn_bounds: None,
            janela_save: None,
            queue_open: false,
            lyrics: None,
            lyrics_track: None,
            lyrics_loading: false,
            lyrics_failed: None,
            lyrics_panel_open: false,
            lyrics_following: true,
            now_tab: None,
            now_similar: Vec::new(),
            now_similar_for: None,
            now_similar_loading: false,
            now_similar_failed: None,
            now_artist_radio: Vec::new(),
            now_artist_radio_for: None,
            now_credits: Vec::new(),
            now_credits_for: None,
            now_credits_loading: false,
            now_credits_failed: None,
            np_strip: None,
            np_strip_prev: None,
            np_strip_for: None,
            np_fade_started: None,
            np_angle: 0.0,
            np_coast: None,
            np_last_frame: None,
            np_was_playing: false,
            np_scale: NP_SCALE_PAUSED,
            np_scale_from: NP_SCALE_PAUSED,
            np_scale_t0: None,
            np_scale_playing: false,
            np_anim_timer: 0,
            np_anim_live: false,
            _np_anim_task: None,
            lyrics_scroll: gpui_kit::ScrollHandle::new(),
            lyrics_spring: lyrics_follow::Spring::default(),
            lyrics_snap: false,
            lyrics_last_pump: None,
            detail_tracks: Vec::new(),
            feed_data: None,
            feed_failed: None,
            search_v2: None,
            search_lib_rails: Vec::new(),
            search_failed: None,
            explore_shelves: Vec::new(),
            explore_failed: None,
            shelf_page_shelves: Vec::new(),
            shelf_page_failed: None,
            search_loading: false,
            search_scope: "catalogo",
            search_filter: "tudo",
            collection_cards: Vec::new(),
            collection_releases: Vec::new(),
            collection_tracks: Vec::new(),
            collection_loading: false,
            collection_sort: "added",
            detail_loading: false,
            activity_items: Vec::new(),
            mixes_rails: Vec::new(),
            auth_code: None,
            auth_cancel: None,
            auth_deadline: None,
            auth_error: None,
            auth_busy: false,
            _auth_task: None,
            lastfm: {
                crate::lastfm_auth::LastFmUi::with_session(
                    crate::lastfm_auth::load_session().map(|s| s.name.clone()),
                )
            },
            library_stats: None,
            contagens: None,
            collection_kind: "",
            detail_video_cover: None,
            player_video_cover: None,
            player_cover_track: None,
            album_video_covers: std::collections::HashMap::new(),
            cover_loop: None,
            cover_cancel: None,
            cover_timer: 0,
            _cover_task: None,
            cover_tier,
            cover_reload_pending: false,
            cover_np_static: false,
            clipe: None,
            clipe_audio: None,
            clipe_abrindo: false,
            sidebar_playlists_scroll: gpui_kit::ScrollHandle::new(),
            sidebar_playlists: Vec::new(),
            sidebar_recentes: Vec::new(),
            sidebar_folders: Vec::new(),
            collapsed_folders: std::collections::HashSet::new(),
            visibility_cache: std::collections::HashMap::new(),
            context_menu: None,
            back_stack: Vec::new(),
            forward_stack: Vec::new(),
            detail_album_id: None,
            detail_album_meta: None,
            detail_id: None,
            detail_followers: None,
            detail_disco: Vec::new(),
            detail_bio: String::new(),
            detail_similar: Vec::new(),
            detail_latest_meta: None,
            detail_notice: None,
            detail_album_years: std::collections::HashMap::new(),
            section_tracks: Vec::new(),
            share_open: None,
            liked_tracks: std::collections::HashSet::new(),
            user_picture: None,
            user_nome: String::new(),
            rail_scrolls: std::cell::RefCell::new(std::collections::HashMap::new()),
            liked_albums: std::collections::HashSet::new(),
            liked_artists: std::collections::HashSet::new(),
            liked_playlists: std::collections::HashSet::new(),
            saved_later: std::collections::HashSet::new(),
            blocked_tracks: std::collections::HashSet::new(),
            blocked_artists: std::collections::HashSet::new(),
            downloaded_tracks: std::collections::HashSet::new(),
            download_store: None,
            library: None,
            listen_started_ms: None,
            now_playing_saved_at: None,
            restored_queue_ids: Vec::new(),
            restored_queue_index: 0,
            queue_view: None,
            credits_title: String::new(),
            credits_lines: Vec::new(),
            audio_devices: dispositivos_audio(),
            scroll: gpui_kit::ScrollHandle::new(),
            context_menu_scroll: gpui_kit::ScrollHandle::new(),
            queue_scroll: gpui_kit::ScrollHandle::new(),
            last_view_key: String::new(),
            muted: false,
            shuffle: false,
            repeat_mode: talune_engine::RepeatMode::Off,
            search_focused: false,
            search_expanded: false,
            focus: focus_handle,
            _home_task: None,
            _play_task: None,
            _vigia_tema: vigia_tema,
            _vigia_aparencia: vigia_aparencia,
            fundo_transparencia_aplicado: transparencia_ini,
        };
        this.recarregar_contagens();
        this.library_stats = this.contagens.as_ref().map(|c| {
            format!(
                "{} músicas · {} álbuns · {} artistas · {} playlists · {} no histórico",
                c.tracks, c.albums, c.artists, c.playlists, c.history
            )
        });
        if let Some(api) = api {
            this.feed_data = None;
            this.feed_failed = None;
            this.carregar_feed(cx);
            {
                let api = api.clone();
                let load = crate::runtime::spawn(async move {
                    (
                        api.cached_favorite_ids(talune_model::FavoriteKind::Tracks)
                            .await,
                        api.cached_favorite_ids(talune_model::FavoriteKind::Albums)
                            .await,
                        api.cached_favorite_ids(talune_model::FavoriteKind::Artists)
                            .await,
                    )
                });
                cx.spawn(async move |this, cx| {
                    if let Ok((faixas, albuns, artistas)) = load.await {
                        let _ = this.update(cx, |shell, cx| {
                            if let Ok(ids) = faixas {
                                shell.liked_tracks = ids.ids.into_iter().collect();
                            }
                            if let Ok(ids) = albuns {
                                shell.liked_albums = ids.ids.into_iter().collect();
                            }
                            if let Ok(ids) = artistas {
                                shell.liked_artists = ids.ids.into_iter().collect();
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            {
                let api = api.clone();
                let load = crate::runtime::spawn(async move { api.me().await });
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(user)) = load.await {
                        let _ = this.update(cx, |shell, cx| {
                            shell.user_picture = user.picture.as_ref().map(|img| img.url(160, 160));
                            shell.user_nome = user.name.clone();
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            {
                let api = api.clone();
                let load =
                    crate::runtime::spawn(async move { api.collection_playlists(0, 50).await });
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(page)) = load.await {
                        let ids: std::collections::HashSet<String> =
                            page.items.iter().map(|p| p.id.0.clone()).collect();
                        let _ = this.update(cx, |shell, cx| {
                            shell.liked_playlists = ids;
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            {
                let api = api.clone();
                let load = crate::runtime::spawn(async move { api.save_later_page(None).await });
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(page)) = load.await {
                        let salvos: std::collections::HashSet<String> = page
                            .items
                            .iter()
                            .map(|(kind, id)| format!("{}:{id}", kind.api_type()))
                            .collect();
                        let _ = this.update(cx, |shell, cx| {
                            shell.saved_later = salvos;
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            {
                let api = api.clone();
                let load = crate::runtime::spawn(async move { api.blocked_lists().await });
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(listas)) = load.await {
                        let _ = this.update(cx, |shell, cx| {
                            shell.blocked_tracks = listas.tracks.iter().map(|t| t.0).collect();
                            shell.blocked_artists = listas.artists.iter().map(|a| a.0).collect();
                            shell.enviar_bloqueio();
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            if let Some(dirs) = this.dirs.clone()
                && let Some(uid) = crate::session::load_grant().map(|g| g.user_id.to_string())
            {
                let load = crate::runtime::spawn(async move {
                    let handle = talune_library_local::Library::open(&dirs.state, &uid).ok()?;
                    let store = talune_library_local::DownloadStore::open(
                        &handle,
                        &dirs.cache.join("downloads"),
                    )
                    .await
                    .ok()?;
                    let entries = store.list().await.ok()?;
                    Some((std::sync::Arc::new(store), entries))
                });
                cx.spawn(async move |this, cx| {
                    if let Ok(Some((store, entries))) = load.await {
                        let ids: std::collections::HashSet<u64> = entries
                            .iter()
                            .filter_map(|e| e.track_id.parse().ok())
                            .collect();
                        let _ = this.update(cx, |shell, cx| {
                            shell.download_store = Some(store);
                            shell.downloaded_tracks = ids;
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            {
                let api = api.clone();
                let load = crate::runtime::spawn(async move { api.favorite_mixes(0, 50).await });
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(page)) = load.await {
                        let cards: Vec<fake::Card> = page.items.iter().map(card_of_mix).collect();
                        let _ = this.update(cx, |shell, cx| {
                            if !cards.is_empty() {
                                shell.mixes_rails = vec![fake::Rail {
                                    title: "Seus mixes".into(),
                                    cards,
                                }];
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            // O banco local abre já no startup (não só no login novo,
            // como o load_real): restaura o retrato do now-playing e
            // passa a gravar escutas/retrato a cada troca de faixa.
            this.abrir_library(cx);
            this.recarregar_playlists(cx);
            this.carregar_recentes(cx);
            {
                this.carregar_home(cx);
            }
        }
        // O save da geometria sai do `render`: o observador só agenda
        // com debounce (~500 ms), trocando a tarefa pendente (dropar
        // a anterior cancela o save dela).
        cx.observe_window_bounds(window, |this, window, cx| {
            this.agenda_save_janela(window, cx);
        })
        .detach();
        this
    }

    /// Agenda o save da geometria da janela com debounce de ~500 ms.
    fn agenda_save_janela(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (wx, wy, ww, wh, wmax) = match window.window_bounds() {
            gpui_kit::WindowBounds::Windowed(b) | gpui_kit::WindowBounds::Fullscreen(b) => (
                b.origin.x.as_f32(),
                b.origin.y.as_f32(),
                b.size.width.as_f32(),
                b.size.height.as_f32(),
                false,
            ),
            gpui_kit::WindowBounds::Maximized(b) => (
                b.origin.x.as_f32(),
                b.origin.y.as_f32(),
                b.size.width.as_f32(),
                b.size.height.as_f32(),
                true,
            ),
        };
        let atual = crate::settings::JanelaEstado {
            x: wx,
            y: wy,
            w: ww,
            h: wh,
            maximizada: wmax,
        };
        if self.settings.window_state.as_ref() == Some(&atual) {
            return;
        }
        self.janela_save = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(500))
                .await;
            let _ = this.update(cx, |shell, _| {
                shell.settings.window_state = Some(atual);
                if let Err(error) = shell.persist_settings() {
                    log::warn!("geometria da janela não salva: {error}");
                }
            });
        }));
    }

    fn go_to(&mut self, destino: View, cx: &mut Context<Self>) {
        if destino == self.view {
            return;
        }
        let atual = std::mem::replace(&mut self.view, destino);
        self.share_open = None;
        self.back_stack.push(atual);
        self.forward_stack.clear();
        self.after_navigate(cx);
    }

    fn reset_navigation(&mut self, destino: View, cx: &mut Context<Self>) {
        // Sessão nova (logout): solta o clipe sem retomar o motor.
        self.fechar_clipe(false, cx);
        self.view = destino;
        self.back_stack.clear();
        self.forward_stack.clear();
    }

    fn go_back(&mut self, cx: &mut Context<Self>) {
        let Some(anterior) = self.back_stack.pop() else {
            // Pilha vazia: voltar ao máximo retoma a aba Música.
            if self.view != View::Home {
                self.view = View::Home;
                self.after_navigate(cx);
            }
            return;
        };
        let atual = std::mem::replace(&mut self.view, anterior);
        self.forward_stack.push(atual);
        self.after_navigate(cx);
    }

    fn go_forward(&mut self, cx: &mut Context<Self>) {
        let Some(proxima) = self.forward_stack.pop() else {
            return;
        };
        let atual = std::mem::replace(&mut self.view, proxima);
        self.back_stack.push(atual);
        self.after_navigate(cx);
    }

    fn after_navigate(&mut self, cx: &mut Context<Self>) {
        // Sair do clipe por qualquer caminho fecha o mostrador e devolve
        // o motor ao estado anterior.
        if !matches!(self.view, View::Clip { .. }) {
            self.fechar_clipe(true, cx);
        }
        match &self.view {
            View::Collection => self.load_collection(cx),
            View::Activity => self.load_activity(cx),
            View::Explore => self.carregar_explore(cx),
            View::ShelfPage { path, .. } => {
                let caminho = path.clone();
                self.carregar_shelf_page(caminho, cx);
            }
            _ => {}
        }
        // A fonte do loop muda com a tela (detail vs faixa atual).
        self.refresh_cover_loop(cx);
        // O relógio do giro vive com a vista: entrar liga, sair aposenta.
        if matches!(self.view, View::NowPlaying) {
            if !self.np_anim_live {
                self.np_anim_timer = self.np_anim_timer.wrapping_add(1);
                self.np_anim_live = true;
                let timer = self.np_anim_timer;
                self.spawn_np_anim_timer(cx, timer);
            }
        } else {
            self.np_anim_timer = self.np_anim_timer.wrapping_add(1);
            self.np_anim_live = false;
        }
        cx.notify();
    }

    /// O relógio do giro: 30 tiques por segundo enquanto a vista está
    /// aberta; cada tique repinta se algo se move (giro visível, costa,
    /// escala ou fade). Por task com token (o padrão do `cover_timer`):
    /// sair da vista ou trocar o token aposenta a task. Os 30 Hz bastam
    /// (o ângulo anda em passos de 1/30 s) e evitam o repaint dobrado do
    /// `request_animation_frame` a 60 Hz sobre os 30 decodes/s do vídeo.
    fn spawn_np_anim_timer(&mut self, cx: &mut Context<Self>, timer: u64) {
        self._np_anim_task = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs_f64(1.0 / 30.0))
                    .await;
                let keep = this
                    .update(cx, |shell, cx| {
                        // Sair da vista (por qualquer caminho) aposenta e
                        // libera o respawn; token trocado é outra task viva.
                        if shell.view != View::NowPlaying {
                            shell.np_anim_live = false;
                            return false;
                        }
                        if shell.np_anim_timer != timer {
                            return false;
                        }
                        let tocando = shell.playing && shell.current_track.is_some();
                        let gira = shell.np_strip.is_some() && tocando && !cx.reduce_motion();
                        let transicao = shell.np_coast.is_some()
                            || shell.np_fade_started.is_some()
                            || shell.np_scale_t0.is_some();
                        if gira || transicao {
                            cx.notify();
                        }
                        true
                    })
                    .unwrap_or(false);
                if !keep {
                    break;
                }
            }
        }));
    }

    fn logada(&self) -> bool {
        self.api.is_some()
    }

    /// A superfície do loop mudo pela vista: o detail anima com o
    /// álbum aberto, o now-playing fullscreen com a faixa atual; na
    /// barra/pill (e nas telas sem capa grande) nenhum loop é
    /// carregado por ora.
    fn cover_surface(&self) -> crate::video_cover::CoverSurface {
        match &self.view {
            View::Detail { .. } => crate::video_cover::CoverSurface::Detail,
            View::NowPlaying => crate::video_cover::CoverSurface::NowPlaying,
            _ => crate::video_cover::CoverSurface::Player,
        }
    }

    fn wanted_cover_url(&self) -> Option<String> {
        // Fonte e qualidade pela superfície: detail anima com o álbum
        // aberto, now-playing fullscreen com a faixa atual (no nível da
        // escada que a máquina aguenta); na barra/pill (e nas telas sem
        // capa grande) nenhum loop é carregado por ora.
        let surface = self.cover_surface();
        let uuid = crate::video_cover::surface_uuid(
            surface,
            self.detail_video_cover.as_deref(),
            self.player_video_cover.as_deref(),
        );
        if surface == crate::video_cover::CoverSurface::NowPlaying {
            // Desistência da sessão: capa fixa no fullscreen.
            if self.cover_np_static {
                return None;
            }
            let tier = self.cover_tier.min(crate::video_quality::LADDER.len() - 1);
            let pixels = crate::video_quality::LADDER[tier];
            return crate::video_cover::loop_url(uuid, self.settings.animated_covers, pixels);
        }
        let pixels = crate::video_cover::surface_pixels(surface, size::COVER_PLAYER as u32);
        crate::video_cover::loop_url(uuid, self.settings.animated_covers, pixels)
    }

    /// A URL do loop do detail de álbum, sem a prioridade da faixa
    /// atual: a capa grande do detail só anima com o clipe dele, no
    /// tamanho servido do quadrado do detail.
    fn detail_cover_url(&self) -> Option<String> {
        let pixels = crate::video_cover::surface_pixels(
            crate::video_cover::CoverSurface::Detail,
            size::COVER_PLAYER as u32,
        );
        crate::video_cover::loop_url(
            self.detail_video_cover.as_deref(),
            self.settings.animated_covers,
            pixels,
        )
    }

    /// A capa fixa no disco (jpg 1280 canônico): o caminho quando já
    /// baixada (o acerto conta no LRU), `None` no miss. A pintura usa no
    /// próximo lote; o enchimento vem do `obter` das fixas.
    #[allow(dead_code)]
    fn cover_src(&self, url: &str) -> Option<std::path::PathBuf> {
        let dirs = self.dirs.as_ref()?;
        let dir = dirs.still_cover_cache_dir();
        let caminho = crate::still_cover_cache::caminho_para(url, &dir);
        // Só encosta: ler os bytes inteiros aqui seria I/O desperdiçado
        // no caminho quente da pintura.
        crate::still_cover_cache::tocar(url, &dir).then_some(caminho)
    }

    fn quality_label(&self) -> String {
        quality_label_of(self.actual_quality, self.last_quality, self.stream_format)
    }

    fn quality_color(&self) -> u32 {
        quality_color_of(self.actual_quality, self.last_quality, self.stream_format)
    }

    fn quality_bordered(&self) -> bool {
        quality_has_border(self.actual_quality, self.last_quality, self.stream_format)
    }

    fn cover_frame(&self) -> Option<Arc<gpui_kit::RenderImage>> {
        let stream = self.cover_loop.as_ref()?;
        if self.wanted_cover_url().as_deref() != Some(stream.url()) {
            return None;
        }
        stream.current().cloned()
    }

    /// Quadro para a capa grande do detail: só o clipe do álbum aberto
    /// entra nela (o da faixa atual, se outro, fica na barra/pill).
    fn detail_cover_frame(&self) -> Option<Arc<gpui_kit::RenderImage>> {
        let stream = self.cover_loop.as_ref()?;
        if self.detail_cover_url().as_deref() != Some(stream.url()) {
            return None;
        }
        stream.current().cloned()
    }

    /// (Re)carrega o stream da capa animada do álbum aberto, se o gate
    /// (preferência + uuid + decodificador) o pedir; senão aposenta o
    /// atual e fica só na capa fixa.
    fn refresh_cover_loop(&mut self, cx: &mut Context<Self>) {
        let wanted = self.wanted_cover_url();
        if self.cover_loop.as_ref().map(|l| l.url()) == wanted.as_deref() {
            return;
        }
        if let Some(cancel) = &self.cover_cancel {
            cancel.store(true, Ordering::Relaxed);
        }
        // A capa trocou: solta do atlas tudo que o player antigo prendia
        // (o atual, os prontos e a fila), sem vazar VRAM.
        if let Some(mut antigo) = self.cover_loop.take() {
            for quadro in antigo.aposentar_tudo() {
                cx.drop_image(quadro, None);
            }
        }
        self.cover_timer = self.cover_timer.wrapping_add(1);
        self._cover_task = None;
        let Some(url) = wanted else {
            self.cover_cancel = None;
            // Sem stream, não há recarga pendente.
            self.cover_reload_pending = false;
            return;
        };
        let cancel = Arc::new(AtomicBool::new(false));
        self.cover_cancel = Some(cancel.clone());
        let surface = self.cover_surface();
        // O mp4 sai do disco quando já baixado (P24); senão baixa e guarda.
        let dir = self.dirs.as_ref().map(|dirs| dirs.video_cover_cache_dir());
        // Orçamento único, dividido: 2/3 para os mp4, 1/3 para as fixas.
        let teto = crate::cover_cache::orcamento_video(crate::cover_cache::max_bytes_das_settings(
            self.settings.cover_cache_max_gb,
            self.settings.cover_cache_unlimited,
        ));
        let lib = self.library.clone();
        let load = crate::runtime::spawn(async move {
            let agora = talune_library_local::agora_ms();
            if let Some(dir) = dir.as_ref() {
                let tamanho = crate::video_cover::size_da_url(&url);
                // O miss não busca nada aqui (`None`): o download com
                // retry próprio vem abaixo e guarda no disco.
                if let Some(bytes) = crate::cover_cache::obter(&url, tamanho, dir, teto, || None) {
                    if let Some(lib) = lib.as_ref() {
                        let _ = lib
                            .cover_tocar(&talune_library_local::url_hash(&url), agora)
                            .await;
                    }
                    if cancel.load(Ordering::Relaxed) {
                        return None;
                    }
                    // O `Clip` abre direto do mp4 em disco; os bytes seguem
                    // como reserva do decode próprio.
                    let caminho = crate::cover_cache::caminho_para(&url, tamanho, dir);
                    return crate::video_cover::CoverStream::from_bytes_com_arquivo(
                        &url, &bytes, &caminho, cancel, surface,
                    );
                }
            }
            let bytes = reqwest::get(&url).await.ok()?.bytes().await.ok()?;
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let bytes = bytes.to_vec();
            if let Some(dir) = dir.as_ref() {
                let tamanho = crate::video_cover::size_da_url(&url);
                let _ = crate::cover_cache::guardar(&url, tamanho, dir, teto, &bytes);
                // O índice SQL manda na evicção (espécie `video`,
                // `ORDER BY accessed_ms`): o SQL apaga as linhas, o app
                // apaga os arquivos.
                if let Some(lib) = lib.as_ref() {
                    let caminho = crate::cover_cache::caminho_para(&url, tamanho, dir);
                    let _ = lib
                        .cover_registrar(talune_library_local::CoverEntry {
                            url_hash: talune_library_local::url_hash(&url),
                            kind: talune_library_local::COVER_KIND_VIDEO.into(),
                            size_px: tamanho,
                            path: caminho.to_string_lossy().into_owned(),
                            bytes: bytes.len() as u64,
                            content_type: "video/mp4".into(),
                            accessed_ms: agora,
                            created_ms: agora,
                        })
                        .await;
                    if let Some(teto) = teto {
                        match lib
                            .cover_evictar(talune_library_local::COVER_KIND_VIDEO, teto)
                            .await
                        {
                            Ok(vitimas) => {
                                for vitima in vitimas {
                                    let _ = std::fs::remove_file(vitima);
                                }
                            }
                            Err(erro) => log::warn!("índice das capas não evictou os mp4: {erro}"),
                        }
                    }
                }
            }
            // O recém-baixado já está no disco: o `Clip` abre dele.
            match dir.as_ref() {
                Some(dir) => {
                    let tamanho = crate::video_cover::size_da_url(&url);
                    let caminho = crate::cover_cache::caminho_para(&url, tamanho, dir);
                    crate::video_cover::CoverStream::from_bytes_com_arquivo(
                        &url, &bytes, &caminho, cancel, surface,
                    )
                }
                None => crate::video_cover::CoverStream::from_bytes(&url, &bytes, cancel, surface),
            }
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Some(stream)) = load.await {
                let _ = this.update(cx, |shell, cx| {
                    let cancelled = shell
                        .cover_cancel
                        .as_ref()
                        .is_some_and(|c| c.load(Ordering::Relaxed));
                    if !cancelled && shell.wanted_cover_url().as_deref() == Some(stream.url()) {
                        shell.cover_loop = Some(crate::video_cover::CoverPlayer::new(
                            stream,
                            shell.cover_tier,
                        ));
                        // O stream novo pousou: outro `StepDown` vale.
                        shell.cover_reload_pending = false;
                        shell.cover_timer = shell.cover_timer.wrapping_add(1);
                        let timer = shell.cover_timer;
                        shell.spawn_cover_timer(cx, timer);
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    /// O timer do loop: roda contínuo na cadência do clipe (nativa ou
    /// 30 fps) em qualquer tela — detail, now-playing e barra/pill
    /// reproduzem o vídeo igual, sem congelar fora do detail. O passo é
    /// absoluto pelo relógio do stream (o `show_elapsed` puxa os quadros
    /// devidos, sem acumular atraso). O token aposenta a task de um
    /// stream já trocado.
    fn spawn_cover_timer(&mut self, cx: &mut Context<Self>, timer: u64) {
        let (fps, started) = match &self.cover_loop {
            Some(stream) => (
                crate::video_cover::effective_fps(stream.fps()),
                stream.started_at(),
            ),
            None => (crate::video_cover::LOOP_FPS, std::time::Instant::now()),
        };
        self._cover_task = Some(cx.spawn(async move |this, cx| {
            let mut tick: u64 = 0;
            loop {
                tick += 1;
                let alvo = started + std::time::Duration::from_secs_f64(tick as f64 / fps);
                let espera = alvo.saturating_duration_since(std::time::Instant::now());
                if !espera.is_zero() {
                    cx.background_executor().timer(espera).await;
                }
                let keep = this
                    .update(cx, |shell, cx| {
                        if shell.cover_timer != timer || shell.cover_loop.is_none() {
                            return false;
                        }
                        if shell.wanted_cover_url().as_deref()
                            != shell.cover_loop.as_ref().map(|l| l.url())
                        {
                            return true;
                        }
                        let mudou = shell
                            .cover_loop
                            .as_mut()
                            .is_some_and(|stream| stream.tick());
                        if mudou {
                            cx.notify();
                        }
                        // Quadros liberados pelo atraso saem do atlas aqui,
                        // como no `take_np_fade`.
                        let soltos = shell
                            .cover_loop
                            .as_mut()
                            .map(|player| player.take_retired())
                            .unwrap_or_default();
                        for quadro in soltos {
                            cx.drop_image(quadro, None);
                        }
                        // O governador mediu a descodificação na thread de
                        // fundo: rebaixa o fullscreen (e persiste o nível)
                        // ou aposenta o loop da sessão. Só vale no
                        // now-playing; detail/barra seguem intocados.
                        let decisao = shell
                            .cover_loop
                            .as_mut()
                            .and_then(|player| player.take_decision());
                        let no_np =
                            shell.cover_surface() == crate::video_cover::CoverSurface::NowPlaying;
                        match decisao {
                            Some(crate::video_quality::Decision::StepDown) if no_np => {
                                let Some(nivel) = crate::video_quality::step_down_tier(
                                    shell.cover_tier,
                                    shell.cover_reload_pending,
                                ) else {
                                    return true;
                                };
                                shell.cover_tier = nivel;
                                shell.cover_reload_pending = true;
                                // Só o programa persiste o nível (o hardware
                                // recomeça sempre no topo): o tipo sai do
                                // player, sem mutex na UI.
                                let programa = shell
                                    .cover_loop
                                    .as_ref()
                                    .is_some_and(|player| !player.is_hardware());
                                if programa
                                    && let Some(cache) =
                                        shell.dirs.as_ref().map(|dirs| dirs.cache.clone())
                                {
                                    // O disco sai da thread da UI: o
                                    // `save_tier` escreve num `spawn` do
                                    // runtime, como o `load` do stream.
                                    let nivel = shell.cover_tier;
                                    crate::runtime::spawn(async move {
                                        crate::video_quality::save_tier(
                                            &cache,
                                            crate::video_quality::DecoderKind::Software,
                                            nivel,
                                        );
                                    });
                                }
                                shell.refresh_cover_loop(cx);
                            }
                            Some(crate::video_quality::Decision::GiveUp) if no_np => {
                                shell.cover_np_static = true;
                                shell.refresh_cover_loop(cx);
                            }
                            _ => {}
                        }
                        true
                    })
                    .unwrap_or(false);
                if !keep {
                    break;
                }
            }
        }));
    }

    /// Resolve o `videoCover` do álbum da faixa atual (fonte da
    /// barra/pill/now-playing): cache por álbum primeiro; sem álbum
    /// conhecido na faixa, busca a faixa e daí o álbum. Só roda com
    /// "Capas animadas" ligada; desligada, apenas aposenta o loop.
    /// Troca de faixa no meio aposenta o pedido (o id da faixa guarda).
    fn sync_player_cover(&mut self, cx: &mut Context<Self>) {
        let Some(atual) = self.current_track.clone() else {
            self.player_video_cover = None;
            self.player_cover_track = None;
            self.refresh_cover_loop(cx);
            return;
        };
        if self.player_cover_track == Some(atual.id) {
            self.refresh_cover_loop(cx);
            return;
        }
        if !self.settings.animated_covers {
            self.player_video_cover = None;
            self.refresh_cover_loop(cx);
            return;
        }
        self.player_cover_track = Some(atual.id);
        self.player_video_cover = None;
        if let Some(cached) = atual
            .album_id
            .and_then(|id| self.album_video_covers.get(&id).cloned())
        {
            self.player_video_cover = cached;
            self.refresh_cover_loop(cx);
            return;
        }
        self.refresh_cover_loop(cx);
        let Some(api) = self.api.clone() else {
            self.player_cover_track = None;
            return;
        };
        let track_id = atual.id;
        let load = crate::runtime::spawn(async move {
            let Some(album_id) = atual_album_id(&api, track_id, atual.album_id).await else {
                return (track_id, None, String::new(), None);
            };
            let album = api.album(talune_model::AlbumId(album_id)).await.ok();
            let album_title = album
                .as_ref()
                .map(|album| album.title.clone())
                .unwrap_or_default();
            let video_cover = album.and_then(|album| album.video_cover);
            (track_id, Some(album_id), album_title, video_cover)
        });
        cx.spawn(async move |this, cx| {
            if let Ok((id, album_id, album_title, video_cover)) = load.await {
                let _ = this.update(cx, |shell, cx| {
                    if let Some(id_album) = album_id {
                        let uuid = video_cover.clone().filter(|u| !u.is_empty());
                        shell.album_video_covers.insert(id_album, uuid);
                    }
                    let ainda_e_esta = shell.player_cover_track == Some(id)
                        && shell.current_track.as_ref().is_some_and(|c| c.id == id);
                    if ainda_e_esta {
                        // O álbum resolvido completa a faixa atual: a
                        // origem da barra e o retrato gravado nascem
                        // com id+título mesmo quando a fila remontou a
                        // faixa sem eles.
                        if let Some(atual) = &mut shell.current_track {
                            if atual.album_id.is_none() {
                                atual.album_id = album_id;
                            }
                            if atual.album_title.is_empty() && !album_title.is_empty() {
                                atual.album_title = album_title;
                            }
                        }
                        shell.persistir_agora();
                        shell.player_video_cover = video_cover.filter(|u| !u.is_empty());
                        shell.refresh_cover_loop(cx);
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    // 9 args espelham os campos do item de sidebar; agrupar em struct
    // tocaria os call sites sem ganho (P00b).
    #[allow(clippy::too_many_arguments)]
    fn nav_item(
        &self,
        id: &str,
        label: &str,
        name: &str,
        active: bool,
        view: View,
        kind: &'static str,
        contagem: Option<String>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tint = if active {
            color::TEXT_PRIMARY
        } else {
            color::TEXT_SECONDARY
        };
        let recolhida = self.settings.sidebar_recolhida || self.sidebar_auto;
        let contagem_txt = contagem.unwrap_or_default();
        let tem_contagem = !recolhida && !contagem_txt.is_empty();
        div()
            .id(id.to_string())
            .relative()
            .h(px(size::SIDEBAR_ROW))
            .flex()
            .items_center()
            .gap(px(12.0))
            .px(px(8.0))
            .rounded(px(size::RADIUS_MD))
            .cursor_pointer()
            .when(active, |d| d.bg(gpui_kit::rgba(color::OVERLAY_SELECTED)))
            .when(!active, |d| {
                d.hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
            })
            .when(recolhida, |d| d.justify_center())
            .on_click(cx.listener({
                let view = view.clone();
                move |this, _, _, cx| {
                    this.collection_kind = kind;
                    this.go_to(view.clone(), cx);
                }
            }))
            .child(icon(name, tint))
            // Pílula accent inset à esquerda, como o `::before` do bkp.
            .when(active, |d| {
                d.child(
                    div()
                        .absolute()
                        .left(px(0.0))
                        .top(px(8.0))
                        .bottom(px(8.0))
                        .w(px(2.0))
                        .rounded(px(999.0))
                        .bg(gpui_kit::rgba(crate::theme::accent_or_brand(cx))),
                )
            })
            .when(!recolhida, |d| {
                d.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .text_size(px(14.0))
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .text_color(gpui_kit::rgba(tint))
                        .child(label.to_string()),
                )
            })
            .when(tem_contagem, |d| {
                d.child(
                    div()
                        .text_size(px(11.0))
                        .text_color(gpui_kit::rgba(if active {
                            crate::theme::accent_or_brand(cx)
                        } else {
                            color::TEXT_MUTED
                        }))
                        .child(contagem_txt),
                )
            })
    }

    fn section_title(&self, text: &str) -> impl IntoElement {
        if self.settings.sidebar_recolhida || self.sidebar_auto {
            return div().h(px(8.0));
        }
        div()
            .px(px(8.0))
            .pt(px(8.0))
            .pb(px(4.0))
            .text_size(px(11.0))
            .font_weight(gpui_kit::FontWeight::MEDIUM)
            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
            .child(tracked_caps(text))
    }

    fn detail_track_atual(&self) -> Option<DetailTrack> {
        self.current_track.as_ref().map(|c| DetailTrack {
            id: c.id,
            title: c.title.clone(),
            artist: c.artist.clone(),
            duration_secs: c.duration_secs,
            artist_ids: c.artist_ids.clone(),
            album_id: c.album_id,
            album_title: if c.album_title.is_empty() {
                None
            } else {
                Some(c.album_title.clone())
            },
            album_year: None,
            album_cover: c.cover.clone(),
            explicito: false,
            ai: false,
        })
    }

    fn open_context_menu(&mut self, alvo: MenuAlvo, x: f32, y: f32, cx: &mut Context<Self>) {
        if let MenuAlvo::Playlist(p) = &alvo
            && self.sidebar_playlists.iter().any(|x| x.uuid == p.uuid)
            && !self.visibility_cache.contains_key(&p.uuid)
            && let Some(api) = self.api.clone()
        {
            let uuid = p.uuid.clone();
            let load = crate::runtime::spawn(async move {
                api.playlist_visibility(&talune_model::PlaylistId(uuid.clone()))
                    .await
                    .ok()
                    .flatten()
                    .map(|publica| (uuid, publica))
            });
            cx.spawn(async move |this, cx| {
                if let Ok(Some((uuid2, publica))) = load.await {
                    let _ = this.update(cx, |shell, cx| {
                        shell.visibility_cache.insert(uuid2, publica);
                        cx.notify();
                    });
                }
            })
            .detach();
        }
        self.context_menu = Some(MenuState {
            x,
            y,
            alvo,
            picker: None,
            prompt: None,
            prompt_text: String::new(),
            confirm: None,
            folder_picker: None,
        });
        self.context_menu_scroll
            .set_offset(gpui_kit::point(px(0.0), px(0.0)));
        cx.notify();
    }

    fn menu_itens(&self, alvo: &MenuAlvo) -> Vec<MenuEntrada> {
        use MenuEntrada::Item;
        match alvo {
            MenuAlvo::Track(t) => {
                let tocando_esta = self.current_track.as_ref().is_some_and(|c| c.id == t.id);
                let mut itens = Vec::new();
                if !tocando_esta {
                    itens.push(Item("Tocar a seguir".into(), MenuAcao::TocarASeguir));
                    itens.push(Item("Adicionar à fila".into(), MenuAcao::AdicionarAFila));
                }
                itens.push(Item(
                    "Adicionar à playlist".into(),
                    MenuAcao::AdicionarAPlaylist,
                ));
                itens.push(Item(
                    if self.liked_tracks.contains(&t.id) {
                        "Descurtir".into()
                    } else {
                        "Curtir".into()
                    },
                    MenuAcao::Curtir,
                ));
                itens.push(Item(
                    if self.saved_later.contains(&format!("tracks:{}", t.id)) {
                        "Remover de Salvar depois".into()
                    } else {
                        "Salvar para mais tarde".into()
                    },
                    MenuAcao::SalvarDepois,
                ));
                itens.push(Item("Rádio da faixa".into(), MenuAcao::RadioDaFaixa));
                if t.album_id.is_some() {
                    itens.push(Item("Ir para o álbum".into(), MenuAcao::IrParaAlbum));
                }
                if tocando_esta {
                    itens.push(Item("Créditos".into(), MenuAcao::Creditos));
                }
                if let Some(primeiro) = t.artist_ids.first().filter(|id| **id != 0) {
                    if t.artist_ids.len() > 1 {
                        for id in &t.artist_ids {
                            if *id != 0 {
                                itens.push(Item(t.artist.clone(), MenuAcao::IrParaArtista(*id)));
                            }
                        }
                    } else {
                        itens.push(Item(
                            "Ir para o artista".into(),
                            MenuAcao::IrParaArtista(*primeiro),
                        ));
                    }
                }
                itens.push(Item("Compartilhar".into(), MenuAcao::Compartilhar));
                itens.push(Item("Copiar embed".into(), MenuAcao::CopiarEmbed));
                itens.push(Item(
                    if self.downloaded_tracks.contains(&t.id) {
                        "Remover download".into()
                    } else {
                        "Baixar".into()
                    },
                    MenuAcao::Baixar,
                ));
                if !tocando_esta || self.current_context.starts_with("talune://radio/") {
                    itens.push(Item(
                        if self.blocked_tracks.contains(&t.id) {
                            "Desbloquear faixa".into()
                        } else {
                            "Não tocar faixa".into()
                        },
                        MenuAcao::Bloquear,
                    ));
                }
                itens
            }
            MenuAlvo::Album { id, artistas, .. } => {
                let mut itens = vec![
                    Item("Reproduzir agora".into(), MenuAcao::Reproduzir),
                    Item("Tocar a seguir".into(), MenuAcao::TocarASeguir),
                    Item("Adicionar à fila".into(), MenuAcao::AdicionarAFila),
                    Item("Adicionar à playlist".into(), MenuAcao::AdicionarAPlaylist),
                    Item(
                        if self.liked_albums.contains(id) {
                            "Descurtir".into()
                        } else {
                            "Curtir".into()
                        },
                        MenuAcao::Curtir,
                    ),
                    Item(
                        if self.saved_later.contains(&format!("albums:{id}")) {
                            "Remover de Salvar depois".into()
                        } else {
                            "Salvar para mais tarde".into()
                        },
                        MenuAcao::SalvarDepois,
                    ),
                ];
                if artistas.len() == 1 {
                    itens.push(Item(
                        "Ir para o artista".into(),
                        MenuAcao::IrParaArtista(artistas[0].0),
                    ));
                } else {
                    for (artista_id, nome) in artistas {
                        itens.push(Item(nome.clone(), MenuAcao::IrParaArtista(*artista_id)));
                    }
                }
                itens.push(Item("Compartilhar".into(), MenuAcao::Compartilhar));
                itens.push(Item("Baixar".into(), MenuAcao::Baixar));
                itens.push(Item("Créditos".into(), MenuAcao::Creditos));
                itens
            }
            MenuAlvo::Playlist(p) => {
                let propria = self.sidebar_playlists.iter().any(|x| x.uuid == p.uuid);
                let fixada = self.settings.pinned_playlists.contains(&p.uuid);
                let mut itens = vec![
                    Item("Reproduzir agora".into(), MenuAcao::Reproduzir),
                    Item("Embaralhar".into(), MenuAcao::Embaralhar),
                    Item("Tocar a seguir".into(), MenuAcao::TocarASeguir),
                    Item("Adicionar à playlist".into(), MenuAcao::AdicionarAPlaylist),
                ];
                if propria {
                    itens.push(Item(
                        if self.saved_later.contains(&format!("playlists:{}", p.uuid)) {
                            "Remover de Salvar depois".into()
                        } else {
                            "Salvar para mais tarde".into()
                        },
                        MenuAcao::SalvarDepois,
                    ));
                } else {
                    itens.push(Item(
                        if self.liked_playlists.contains(&p.uuid) {
                            "Parar de seguir".into()
                        } else {
                            "Seguir playlist".into()
                        },
                        MenuAcao::Curtir,
                    ));
                }
                itens.push(Item(
                    if fixada {
                        "Desafixar do topo".into()
                    } else {
                        "Fixar no topo".into()
                    },
                    MenuAcao::FixarPlaylist,
                ));
                if propria {
                    itens.push(Item("Editar playlist".into(), MenuAcao::EditarPlaylist));
                    itens.push(Item(
                        match self.visibility_cache.get(&p.uuid) {
                            Some(true) => "Tornar privada".into(),
                            Some(false) => "Tornar pública".into(),
                            None => "Público/privado".into(),
                        },
                        MenuAcao::AlternarPublico,
                    ));
                    itens.push(Item("Pastas".into(), MenuAcao::PastasPlaylist));
                    itens.push(Item("Excluir playlist".into(), MenuAcao::ExcluirPlaylist));
                }
                itens.push(Item("Compartilhar".into(), MenuAcao::Compartilhar));
                itens.push(Item("Baixar".into(), MenuAcao::Baixar));
                itens
            }
            MenuAlvo::Folder { .. } => vec![
                Item("Nova pasta".into(), MenuAcao::NovaPasta),
                Item("Renomear pasta".into(), MenuAcao::RenomearPasta),
                Item("Excluir pasta".into(), MenuAcao::ExcluirPasta),
            ],
            MenuAlvo::Artist { id, .. } => vec![
                Item("Abrir artista".into(), MenuAcao::Abrir),
                Item("Bio".into(), MenuAcao::Bio),
                Item("Rádio do artista".into(), MenuAcao::RadioDoArtista),
                Item(
                    if self.blocked_artists.contains(id) {
                        "Desbloquear artista".into()
                    } else {
                        "Não tocar artista".into()
                    },
                    MenuAcao::Bloquear,
                ),
                Item(
                    if self.liked_artists.contains(id) {
                        "Parar de seguir".into()
                    } else {
                        "Seguir artista".into()
                    },
                    MenuAcao::Seguir,
                ),
                Item(
                    if self.saved_later.contains(&format!("artists:{id}")) {
                        "Remover de Salvar depois".into()
                    } else {
                        "Salvar para mais tarde".into()
                    },
                    MenuAcao::SalvarDepois,
                ),
                Item("Compartilhar".into(), MenuAcao::Compartilhar),
            ],
            MenuAlvo::Recent(_) => vec![
                Item("Abrir".into(), MenuAcao::Abrir),
                Item("Reproduzir".into(), MenuAcao::Reproduzir),
                Item("Tocar a seguir".into(), MenuAcao::TocarASeguir),
                Item("Adicionar à fila".into(), MenuAcao::AdicionarAFila),
            ],
            MenuAlvo::QueueItem { origem, .. } => match origem {
                OrigemFila::Manual => vec![
                    Item("Tocar a seguir".into(), MenuAcao::TocarASeguir),
                    Item("Remover da fila".into(), MenuAcao::RemoverDaFila),
                    Item("Limpar fila".into(), MenuAcao::LimparFila),
                ],
                OrigemFila::Contexto => vec![
                    Item("Reproduzir agora".into(), MenuAcao::ReproduzirAgora),
                    Item("Tocar a seguir".into(), MenuAcao::TocarASeguir),
                    Item("Remover da fila".into(), MenuAcao::RemoverDaFila),
                    Item("Limpar fila".into(), MenuAcao::LimparFila),
                ],
            },
        }
    }

    fn aplicar_favorito(&mut self, item: talune_model::FavoriteItem, ligado: bool) {
        use talune_model::FavoriteItem;
        match item {
            FavoriteItem::Track(id) => {
                if ligado {
                    self.liked_tracks.insert(id.0);
                } else {
                    self.liked_tracks.remove(&id.0);
                }
            }
            FavoriteItem::Album(id) => {
                if ligado {
                    self.liked_albums.insert(id.0);
                } else {
                    self.liked_albums.remove(&id.0);
                }
            }
            FavoriteItem::Artist(id) => {
                if ligado {
                    self.liked_artists.insert(id.0);
                } else {
                    self.liked_artists.remove(&id.0);
                }
            }
            FavoriteItem::Playlist(id) => {
                if ligado {
                    self.liked_playlists.insert(id.0.clone());
                } else {
                    self.liked_playlists.remove(&id.0);
                }
            }
            FavoriteItem::Mix(_) => {}
        }
    }

    pub(crate) fn alternar_favorito(
        &mut self,
        item: talune_model::FavoriteItem,
        cx: &mut Context<Self>,
    ) {
        use talune_model::FavoriteItem;
        let Some(api) = self.api.clone() else {
            return;
        };
        let ligado = match &item {
            FavoriteItem::Track(id) => self.liked_tracks.contains(&id.0),
            FavoriteItem::Album(id) => self.liked_albums.contains(&id.0),
            FavoriteItem::Artist(id) => self.liked_artists.contains(&id.0),
            FavoriteItem::Playlist(id) => self.liked_playlists.contains(&id.0),
            FavoriteItem::Mix(_) => return,
        };
        let item_spawn = item.clone();
        let load = crate::runtime::spawn(async move {
            if ligado {
                api.remove_favorite(&item_spawn).await
            } else {
                api.add_favorite(&item_spawn).await
            }
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(())) = load.await {
                let _ = this.update(cx, |shell, cx| {
                    shell.aplicar_favorito(item, !ligado);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn alternar_salvo(
        &mut self,
        kind: talune_tidal::save_later::SaveKind,
        id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(api) = self.api.clone() else {
            return;
        };
        let chave = format!("{}:{id}", kind.api_type());
        let salvo = self.saved_later.contains(&chave);
        let novo = !salvo;
        let id_spawn = id.clone();
        let load =
            crate::runtime::spawn(async move { api.set_save_later(kind, &id_spawn, novo).await });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(())) = load.await {
                let _ = this.update(cx, |shell, cx| {
                    if novo {
                        shell.saved_later.insert(chave);
                    } else {
                        shell.saved_later.remove(&chave);
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn enviar_bloqueio(&self) {
        if let Some(handle) = &self.engine {
            handle.send(talune_engine::Command::SetBlocked(
                talune_engine::BlockedSet {
                    tracks: self.blocked_tracks.clone(),
                    artists: self.blocked_artists.clone(),
                },
            ));
        }
    }

    fn alternar_bloqueio_faixa(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else {
            return;
        };
        let bloqueado = self.blocked_tracks.contains(&id);
        let load = crate::runtime::spawn(async move {
            if bloqueado {
                api.unblock_track(talune_model::TrackId(id)).await
            } else {
                api.block_track(talune_model::TrackId(id)).await
            }
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(())) = load.await {
                let _ = this.update(cx, |shell, cx| {
                    if bloqueado {
                        shell.blocked_tracks.remove(&id);
                    } else {
                        shell.blocked_tracks.insert(id);
                    }
                    shell.enviar_bloqueio();
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn alternar_bloqueio_artista(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else {
            return;
        };
        let bloqueado = self.blocked_artists.contains(&id);
        let load = crate::runtime::spawn(async move {
            if bloqueado {
                api.unblock_artist(talune_model::ArtistId(id)).await
            } else {
                api.block_artist(talune_model::ArtistId(id)).await
            }
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(())) = load.await {
                let _ = this.update(cx, |shell, cx| {
                    if bloqueado {
                        shell.blocked_artists.remove(&id);
                    } else {
                        shell.blocked_artists.insert(id);
                    }
                    shell.enviar_bloqueio();
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn alternar_seguir(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else {
            return;
        };
        let seguindo = self.liked_artists.contains(&id);
        let load = crate::runtime::spawn(async move {
            if seguindo {
                api.unfollow_artist(talune_model::ArtistId(id)).await
            } else {
                api.follow_artist(talune_model::ArtistId(id)).await
            }
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(())) = load.await {
                let _ = this.update(cx, |shell, cx| {
                    if seguindo {
                        shell.liked_artists.remove(&id);
                    } else {
                        shell.liked_artists.insert(id);
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    async fn baixar_faixas_ciclo(
        store: &talune_library_local::DownloadStore,
        api: &talune_tidal::api::TidalApi,
        faixas: &[DetailTrack],
        quality: talune_model::AudioQuality,
    ) -> Vec<u64> {
        use std::io::Write as _;
        let mut feitas = Vec::new();
        for t in faixas {
            let ja = store
                .list()
                .await
                .map(|es| es.iter().any(|e| e.track_id == t.id.to_string()))
                .unwrap_or(false);
            if ja {
                feitas.push(t.id);
                continue;
            }
            let Ok(info) = api
                .playback_info(talune_model::TrackId(t.id), quality)
                .await
            else {
                continue;
            };
            let talune_model::ManifestSource::Bts { url } = info.source else {
                continue;
            };
            let Ok(bytes) = api.get_bytes(&url).await else {
                continue;
            };
            let Ok(mut part) = store.begin(&t.id.to_string()) else {
                continue;
            };
            if part.write_all(&bytes).is_err() {
                continue;
            }
            let container = if info.codec.to_ascii_lowercase().contains("flac") {
                talune_library_local::Container::Flac
            } else {
                talune_library_local::Container::Mp4
            };
            let novo = talune_library_local::NewDownload {
                track_id: t.id.to_string(),
                container,
                codec: info.codec.clone(),
                quality,
                meta: talune_library_local::DownloadMeta {
                    title: t.title.clone(),
                    artists: if t.artist.is_empty() {
                        Vec::new()
                    } else {
                        vec![t.artist.clone()]
                    },
                    artist_ids: t.artist_ids.iter().map(|i| i.to_string()).collect(),
                    album_id: t.album_id.map(|i| i.to_string()).unwrap_or_default(),
                    album_title: t.album_title.clone().unwrap_or_default(),
                    cover: t.album_cover.clone(),
                    duration_ms: u64::from(t.duration_secs) * 1000,
                    explicit: t.explicito,
                    ai: t.ai,
                },
                contexts: Vec::new(),
            };
            if store.commit(part, novo).await.is_ok() {
                feitas.push(t.id);
            }
        }
        feitas
    }

    fn baixar_faixas(&mut self, faixas: &[DetailTrack], cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else {
            return;
        };
        let quality = crate::play::audio_quality_of(&self.settings.quality.clone());
        let store_atual = self.download_store.clone();
        let dirs = self.dirs.clone();
        let uid = crate::session::load_grant().map(|g| g.user_id.to_string());
        let tracks: Vec<DetailTrack> = faixas.to_vec();
        let load = crate::runtime::spawn(async move {
            let (store, nova) = match store_atual {
                Some(s) => (s, false),
                None => {
                    let (Some(dirs), Some(uid)) = (dirs, uid) else {
                        return (Vec::new(), None);
                    };
                    let Ok(handle) = talune_library_local::Library::open(&dirs.state, &uid) else {
                        return (Vec::new(), None);
                    };
                    let Ok(s) = talune_library_local::DownloadStore::open(
                        &handle,
                        &dirs.cache.join("downloads"),
                    )
                    .await
                    else {
                        return (Vec::new(), None);
                    };
                    (std::sync::Arc::new(s), true)
                }
            };
            let feitas = Self::baixar_faixas_ciclo(&store, &api, &tracks, quality).await;
            (feitas, nova.then_some(store))
        });
        cx.spawn(async move |this, cx| {
            if let Ok((feitas, nova)) = load.await {
                let _ = this.update(cx, |shell, cx| {
                    if let Some(store) = nova {
                        shell.download_store = Some(store);
                    }
                    for id in feitas {
                        shell.downloaded_tracks.insert(id);
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn remover_download(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(store) = self.download_store.clone() else {
            self.downloaded_tracks.remove(&id);
            cx.notify();
            return;
        };
        let load = crate::runtime::spawn(async move { store.remove(vec![id.to_string()]).await });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(())) = load.await {
                let _ = this.update(cx, |shell, cx| {
                    shell.downloaded_tracks.remove(&id);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn tocar_radio(
        &mut self,
        faixas_model: Vec<talune_model::Track>,
        contexto: String,
        cover: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let faixas = rows_of(&faixas_model);
        self.play_context(faixas, talune_engine::Start::Beginning, contexto, cover, cx);
    }

    fn carregar_contexto(
        &mut self,
        ctx: ContextoMenu,
        modo: MenuAcao,
        cover: Option<String>,
        pos_alvo: Option<(f32, f32, MenuAlvo)>,
        cx: &mut Context<Self>,
    ) {
        let Some(api) = self.api.clone() else {
            return;
        };
        let contexto_uri = match &ctx {
            ContextoMenu::Album(id) => format!("talune://album/{id}"),
            ContextoMenu::Artist(id) => format!("talune://artist/{id}"),
            ContextoMenu::Playlist(uuid) => format!("talune://playlist/{uuid}"),
        };
        let load = crate::runtime::spawn(async move {
            match ctx {
                ContextoMenu::Album(id) => api
                    .album_tracks(talune_model::AlbumId(id), 0, 100)
                    .await
                    .map(|p| p.items),
                ContextoMenu::Artist(id) => api
                    .artist_top_tracks(talune_model::ArtistId(id), 0, 50)
                    .await
                    .map(|p| p.items),
                ContextoMenu::Playlist(uuid) => api
                    .playlist_items(&talune_model::PlaylistId(uuid.clone()), 0, 100)
                    .await
                    .map(|p| p.items),
            }
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(tracks_model)) = load.await {
                let detalhes = rows_of(&tracks_model);
                let _ = this.update(cx, |shell, cx| {
                    match modo {
                        MenuAcao::Reproduzir => {
                            shell.play_context(
                                detalhes,
                                talune_engine::Start::Beginning,
                                contexto_uri,
                                cover,
                                cx,
                            );
                        }
                        MenuAcao::Embaralhar => {
                            shell.shuffle = true;
                            if shell.ensure_engine(cx)
                                && let Some(handle) = &shell.engine
                            {
                                handle.send(talune_engine::Command::Shuffle(true));
                            }
                            shell.play_context(
                                detalhes,
                                talune_engine::Start::Beginning,
                                contexto_uri,
                                cover,
                                cx,
                            );
                        }
                        MenuAcao::TocarASeguir => {
                            if shell.ensure_engine(cx)
                                && let Some(handle) = &shell.engine
                            {
                                handle.send(talune_engine::Command::QueueMany {
                                    tracks: detalhes.iter().map(engine_track_of).collect(),
                                    front: true,
                                });
                            }
                        }
                        MenuAcao::AdicionarAFila => {
                            if shell.ensure_engine(cx)
                                && let Some(handle) = &shell.engine
                            {
                                handle.send(talune_engine::Command::QueueMany {
                                    tracks: detalhes.iter().map(engine_track_of).collect(),
                                    front: false,
                                });
                            }
                        }
                        MenuAcao::AdicionarAPlaylist => {
                            if let Some((x, y, alvo)) = pos_alvo {
                                let faixas: Vec<talune_engine::Track> =
                                    detalhes.iter().map(engine_track_of).collect();
                                shell.context_menu = Some(MenuState {
                                    x,
                                    y,
                                    alvo,
                                    picker: Some(faixas),
                                    prompt: None,
                                    prompt_text: String::new(),
                                    confirm: None,
                                    folder_picker: None,
                                });
                            }
                        }
                        MenuAcao::Baixar => {
                            shell.baixar_faixas(&detalhes.clone(), cx);
                        }
                        _ => {}
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn menu_action(&mut self, acao: MenuAcao, cx: &mut Context<Self>) {
        let Some(menu) = self.context_menu.take() else {
            return;
        };
        let x = menu.x;
        let y = menu.y;
        let alvo = menu.alvo.clone();
        match (alvo.clone(), acao) {
            (MenuAlvo::Track(t), MenuAcao::Reproduzir) => {
                let cover = match &self.view {
                    View::Detail { image, .. } => image.clone(),
                    _ => t.album_cover.clone(),
                };
                self.play_context(
                    vec![t],
                    talune_engine::Start::Beginning,
                    "talune://menu".into(),
                    cover,
                    cx,
                );
            }
            (MenuAlvo::Track(t), MenuAcao::TocarASeguir) => {
                if self.ensure_engine(cx)
                    && let Some(handle) = &self.engine
                {
                    handle.send(talune_engine::Command::InsertNext(engine_track_of(&t)));
                }
            }
            (MenuAlvo::Track(t), MenuAcao::AdicionarAFila) => {
                if self.ensure_engine(cx)
                    && let Some(handle) = &self.engine
                {
                    handle.send(talune_engine::Command::AddToQueue(engine_track_of(&t)));
                }
            }
            (MenuAlvo::Track(t), MenuAcao::AdicionarAPlaylist) => {
                self.context_menu = Some(MenuState {
                    x,
                    y,
                    alvo,
                    picker: Some(vec![engine_track_of(&t)]),
                    prompt: None,
                    prompt_text: String::new(),
                    confirm: None,
                    folder_picker: None,
                });
            }
            (MenuAlvo::Track(t), MenuAcao::Curtir) => {
                self.alternar_favorito(
                    talune_model::FavoriteItem::Track(talune_model::TrackId(t.id)),
                    cx,
                );
            }
            (MenuAlvo::Track(t), MenuAcao::SalvarDepois) => {
                self.alternar_salvo(
                    talune_tidal::save_later::SaveKind::Track,
                    t.id.to_string(),
                    cx,
                );
            }
            (MenuAlvo::Track(t), MenuAcao::Baixar) => {
                if self.downloaded_tracks.contains(&t.id) {
                    self.remover_download(t.id, cx);
                } else {
                    self.baixar_faixas(std::slice::from_ref(&t), cx);
                }
            }
            (MenuAlvo::Track(t), MenuAcao::Bloquear) => {
                self.alternar_bloqueio_faixa(t.id, cx);
            }
            (MenuAlvo::Track(t), MenuAcao::RadioDaFaixa) => {
                if let Some(api) = self.api.clone() {
                    let cover = t.album_cover.clone();
                    let load = crate::runtime::spawn(async move {
                        api.track_radio(talune_model::TrackId(t.id), 25).await
                    });
                    cx.spawn(async move |this, cx| {
                        if let Ok(Ok(faixas)) = load.await {
                            let _ = this.update(cx, |shell, cx| {
                                shell.tocar_radio(
                                    faixas,
                                    format!("talune://radio/track/{}", t.id),
                                    cover,
                                    cx,
                                );
                            });
                        }
                    })
                    .detach();
                }
            }
            (MenuAlvo::Track(t), MenuAcao::Creditos) => {
                if let Some(api) = self.api.clone() {
                    let titulo = t.title.clone();
                    let load = crate::runtime::spawn(async move {
                        api.track_credits(talune_model::TrackId(t.id)).await
                    });
                    cx.spawn(async move |this, cx| {
                        if let Ok(Ok(creditos)) = load.await {
                            let lines: Vec<String> = creditos
                                .iter()
                                .map(|c| match &c.role {
                                    Some(role) => format!("{} — {}", c.name, role),
                                    None => c.name.clone(),
                                })
                                .collect();
                            let _ = this.update(cx, |shell, cx| {
                                shell.credits_title = titulo;
                                shell.credits_lines = lines;
                                shell.go_to(View::Credits, cx);
                                cx.notify();
                            });
                        }
                    })
                    .detach();
                }
            }
            (MenuAlvo::Track(t), MenuAcao::IrParaAlbum) => {
                if let (Some(id), Some(titulo)) = (t.album_id, t.album_title.clone()) {
                    let card = fake::Card {
                        id: format!("album-{id}"),
                        title: titulo,
                        subtitle: t.artist.clone(),
                        image: t.album_cover.clone(),
                        tipo: fake::CardTipo::Album,
                        explicito: t.explicito,
                        duration_secs: None,
                        artists: Vec::new(),
                    };
                    self.open_detail(&card, cx);
                }
            }
            (MenuAlvo::Track(t), MenuAcao::IrParaArtista(id)) => {
                let card = fake::Card {
                    id: format!("artist-{id}"),
                    title: t.artist.clone(),
                    subtitle: String::new(),
                    image: None,
                    tipo: fake::CardTipo::Artist,
                    explicito: false,
                    duration_secs: None,
                    artists: Vec::new(),
                };
                self.open_detail(&card, cx);
            }
            (MenuAlvo::Track(t), MenuAcao::Compartilhar) => {
                cx.write_to_clipboard(ClipboardItem::new_string(format!(
                    "https://tidal.com/track/{}",
                    t.id
                )));
            }
            (MenuAlvo::Track(t), MenuAcao::CopiarEmbed) => {
                cx.write_to_clipboard(ClipboardItem::new_string(format!(
                    "<iframe src=\"https://embed.tidal.com/tracks/{}\" width=\"500\" height=\"96\" allow=\"encrypted-media; fullscreen; clipboard-write https://embed.tidal.com; web-share\" sandbox=\"allow-same-origin allow-scripts allow-forms allow-popups allow-popups-to-escape-sandbox\" style=\"color-scheme: light dark\" title=\"TIDAL Embed Player\" />",
                    t.id
                )));
            }
            (
                MenuAlvo::Album { id, cover, .. },
                MenuAcao::Reproduzir
                | MenuAcao::Embaralhar
                | MenuAcao::TocarASeguir
                | MenuAcao::AdicionarAFila
                | MenuAcao::AdicionarAPlaylist
                | MenuAcao::Baixar,
            ) => {
                self.carregar_contexto(
                    ContextoMenu::Album(id),
                    acao,
                    cover.clone(),
                    Some((x, y, alvo)),
                    cx,
                );
            }
            (MenuAlvo::Album { id, .. }, MenuAcao::Curtir) => {
                self.alternar_favorito(
                    talune_model::FavoriteItem::Album(talune_model::AlbumId(id)),
                    cx,
                );
            }
            (MenuAlvo::Album { id, .. }, MenuAcao::SalvarDepois) => {
                self.alternar_salvo(
                    talune_tidal::save_later::SaveKind::Album,
                    id.to_string(),
                    cx,
                );
            }
            (MenuAlvo::Album { id, .. }, MenuAcao::Compartilhar) => {
                cx.write_to_clipboard(ClipboardItem::new_string(format!(
                    "https://tidal.com/album/{id}"
                )));
            }
            (MenuAlvo::Album { id, title, .. }, MenuAcao::Creditos) => {
                if let Some(api) = self.api.clone() {
                    let load = crate::runtime::spawn(async move {
                        api.album_credits(talune_model::AlbumId(id)).await
                    });
                    cx.spawn(async move |this, cx| {
                        if let Ok(Ok(creditos)) = load.await {
                            let lines: Vec<String> = creditos
                                .iter()
                                .map(|c| match &c.role {
                                    Some(role) => format!("{} — {}", c.name, role),
                                    None => c.name.clone(),
                                })
                                .collect();
                            let _ = this.update(cx, |shell, cx| {
                                shell.credits_title = title;
                                shell.credits_lines = lines;
                                shell.go_to(View::Credits, cx);
                                cx.notify();
                            });
                        }
                    })
                    .detach();
                }
            }
            (MenuAlvo::Album { artistas, .. }, MenuAcao::IrParaArtista(id)) => {
                let nome = artistas
                    .iter()
                    .find(|(aid, _)| *aid == id)
                    .map(|(_, n)| n.clone())
                    .unwrap_or_default();
                let card = fake::Card {
                    id: format!("artist-{id}"),
                    title: nome,
                    subtitle: String::new(),
                    image: None,
                    tipo: fake::CardTipo::Artist,
                    explicito: false,
                    duration_secs: None,
                    artists: Vec::new(),
                };
                self.open_detail(&card, cx);
            }
            (MenuAlvo::Artist { id, title, cover }, MenuAcao::Abrir) => {
                let card = fake::Card {
                    id: format!("artist-{id}"),
                    title: title.clone(),
                    subtitle: String::new(),
                    image: cover.clone(),
                    tipo: fake::CardTipo::Artist,
                    explicito: false,
                    duration_secs: None,
                    artists: Vec::new(),
                };
                self.open_detail(&card, cx);
            }
            (MenuAlvo::Artist { id, title, .. }, MenuAcao::Bio) => {
                if let Some(api) = self.api.clone() {
                    let load = crate::runtime::spawn(async move {
                        api.artist_bio(talune_model::ArtistId(id)).await
                    });
                    cx.spawn(async move |this, cx| {
                        if let Ok(Ok(bio)) = load.await {
                            let lines: Vec<String> = bio
                                .map(|b| {
                                    b.split("\n\n")
                                        .map(|p| p.trim().to_string())
                                        .filter(|p| !p.is_empty())
                                        .collect()
                                })
                                .unwrap_or_default();
                            let _ = this.update(cx, |shell, cx| {
                                shell.credits_title = title;
                                shell.credits_lines = lines;
                                shell.go_to(View::Credits, cx);
                                cx.notify();
                            });
                        }
                    })
                    .detach();
                }
            }
            (MenuAlvo::Artist { id, cover, .. }, MenuAcao::RadioDoArtista) => {
                if let Some(api) = self.api.clone() {
                    let cover_radio = cover.clone();
                    let load = crate::runtime::spawn(async move {
                        api.artist_radio(talune_model::ArtistId(id), 25).await
                    });
                    cx.spawn(async move |this, cx| {
                        if let Ok(Ok(faixas)) = load.await {
                            let _ = this.update(cx, |shell, cx| {
                                shell.tocar_radio(
                                    faixas,
                                    format!("talune://radio/artist/{id}"),
                                    cover_radio,
                                    cx,
                                );
                            });
                        }
                    })
                    .detach();
                }
            }
            (MenuAlvo::Artist { id, .. }, MenuAcao::Bloquear) => {
                self.alternar_bloqueio_artista(id, cx);
            }
            (MenuAlvo::Artist { id, .. }, MenuAcao::Seguir) => {
                self.alternar_seguir(id, cx);
            }
            (MenuAlvo::Artist { id, .. }, MenuAcao::SalvarDepois) => {
                self.alternar_salvo(
                    talune_tidal::save_later::SaveKind::Artist,
                    id.to_string(),
                    cx,
                );
            }
            (MenuAlvo::Artist { id, .. }, MenuAcao::Compartilhar) => {
                cx.write_to_clipboard(ClipboardItem::new_string(format!(
                    "https://tidal.com/artist/{id}"
                )));
            }
            (MenuAlvo::Playlist(p), MenuAcao::Abrir) => self.open_sidebar_playlist(&p, cx),
            (
                MenuAlvo::Playlist(p),
                MenuAcao::Reproduzir
                | MenuAcao::Embaralhar
                | MenuAcao::TocarASeguir
                | MenuAcao::AdicionarAFila
                | MenuAcao::AdicionarAPlaylist
                | MenuAcao::Baixar,
            ) => {
                let cover = p.cover.clone();
                let uuid = p.uuid.clone();
                self.carregar_contexto(
                    ContextoMenu::Playlist(uuid),
                    acao,
                    cover,
                    Some((x, y, alvo)),
                    cx,
                );
            }
            (MenuAlvo::Playlist(p), MenuAcao::Curtir) => {
                self.alternar_favorito(
                    talune_model::FavoriteItem::Playlist(talune_model::PlaylistId(p.uuid.clone())),
                    cx,
                );
            }
            (MenuAlvo::Playlist(p), MenuAcao::SalvarDepois) => {
                self.alternar_salvo(
                    talune_tidal::save_later::SaveKind::Playlist,
                    p.uuid.clone(),
                    cx,
                );
            }
            (MenuAlvo::Playlist(p), MenuAcao::Compartilhar) => {
                cx.write_to_clipboard(ClipboardItem::new_string(format!(
                    "https://tidal.com/playlist/{}",
                    p.uuid
                )));
            }
            (MenuAlvo::Recent(r), MenuAcao::Abrir) => self.open_recent(&r, cx),
            (
                MenuAlvo::Recent(r),
                MenuAcao::Reproduzir | MenuAcao::TocarASeguir | MenuAcao::AdicionarAFila,
            ) => {
                let ctx = match &r.destino {
                    RecentDestino::Album(id) => ContextoMenu::Album(*id),
                    RecentDestino::Artist(id) => ContextoMenu::Artist(*id),
                    RecentDestino::Playlist(uuid) => ContextoMenu::Playlist(uuid.clone()),
                };
                self.carregar_contexto(ctx, acao, r.cover.clone(), Some((x, y, alvo)), cx);
            }
            (
                MenuAlvo::QueueItem {
                    track,
                    origem,
                    ocorrencia,
                },
                MenuAcao::ReproduzirAgora,
            ) => {
                if self.ensure_engine(cx)
                    && let Some(handle) = &self.engine
                {
                    match origem {
                        OrigemFila::Contexto => {
                            handle.send(talune_engine::Command::SkipToNextUp {
                                id: track.id,
                                occurrence: ocorrencia,
                            });
                        }
                        OrigemFila::Manual => {
                            handle.send(talune_engine::Command::ReorderQueued {
                                from: ocorrencia,
                                to: 0,
                            });
                            handle.send(talune_engine::Command::Next);
                        }
                    }
                }
            }
            (
                MenuAlvo::QueueItem {
                    origem, ocorrencia, ..
                },
                MenuAcao::TocarASeguir,
            ) => {
                if self.ensure_engine(cx)
                    && let Some(handle) = &self.engine
                {
                    match origem {
                        OrigemFila::Manual => {
                            handle.send(talune_engine::Command::ReorderQueued {
                                from: ocorrencia,
                                to: 0,
                            });
                        }
                        OrigemFila::Contexto => {
                            handle.send(talune_engine::Command::ReorderNextUp {
                                from: ocorrencia,
                                to: 0,
                            });
                        }
                    }
                }
            }
            (
                MenuAlvo::QueueItem {
                    track,
                    origem,
                    ocorrencia,
                },
                MenuAcao::RemoverDaFila,
            ) => {
                if self.ensure_engine(cx)
                    && let Some(handle) = &self.engine
                {
                    match origem {
                        OrigemFila::Manual => {
                            handle.send(talune_engine::Command::RemoveQueued {
                                id: track.id,
                                occurrence: ocorrencia,
                            });
                        }
                        OrigemFila::Contexto => {
                            handle.send(talune_engine::Command::RemoveFromQueue {
                                id: track.id,
                                occurrence: ocorrencia,
                            });
                        }
                    }
                }
            }
            (MenuAlvo::Playlist(p), MenuAcao::FixarPlaylist) => {
                if let Some(pos) = self
                    .settings
                    .pinned_playlists
                    .iter()
                    .position(|u| *u == p.uuid)
                {
                    self.settings.pinned_playlists.remove(pos);
                } else {
                    self.settings.pinned_playlists.insert(0, p.uuid.clone());
                }
                let _ = self.persist_settings();
            }
            (MenuAlvo::Playlist(p), MenuAcao::EditarPlaylist) => {
                self.context_menu = Some(MenuState {
                    x,
                    y,
                    alvo,
                    picker: None,
                    prompt: Some(PromptKind::RenamePlaylist(p.clone())),
                    prompt_text: p.title.clone(),
                    confirm: None,
                    folder_picker: None,
                });
            }
            (MenuAlvo::Playlist(p), MenuAcao::AlternarPublico) => {
                let uuid = p.uuid.clone();
                self.alternar_publico(&uuid, cx);
            }
            (MenuAlvo::Playlist(p), MenuAcao::PastasPlaylist) => {
                self.context_menu = Some(MenuState {
                    x,
                    y,
                    alvo,
                    picker: None,
                    prompt: None,
                    prompt_text: String::new(),
                    confirm: None,
                    folder_picker: Some(p.uuid.clone()),
                });
            }
            (MenuAlvo::Playlist(p), MenuAcao::ExcluirPlaylist) => {
                self.context_menu = Some(MenuState {
                    x,
                    y,
                    alvo,
                    picker: None,
                    prompt: None,
                    prompt_text: String::new(),
                    confirm: Some(ConfirmKind::DeletePlaylist(p.clone())),
                    folder_picker: None,
                });
            }
            (MenuAlvo::Folder { id, name }, MenuAcao::RenomearPasta) => {
                self.context_menu = Some(MenuState {
                    x,
                    y,
                    alvo,
                    picker: None,
                    prompt: Some(PromptKind::RenameFolder { id }),
                    prompt_text: name,
                    confirm: None,
                    folder_picker: None,
                });
            }
            (MenuAlvo::Folder { id, name }, MenuAcao::ExcluirPasta) => {
                self.context_menu = Some(MenuState {
                    x,
                    y,
                    alvo,
                    picker: None,
                    prompt: None,
                    prompt_text: String::new(),
                    confirm: Some(ConfirmKind::DeleteFolder(id, name)),
                    folder_picker: None,
                });
            }
            (MenuAlvo::Folder { id, .. }, MenuAcao::NovaPasta) => {
                self.context_menu = Some(MenuState {
                    x,
                    y,
                    alvo,
                    picker: None,
                    prompt: Some(PromptKind::CreateFolder {
                        mover_playlist: None,
                        parent: Some(id),
                    }),
                    prompt_text: String::new(),
                    confirm: None,
                    folder_picker: None,
                });
            }
            (_, MenuAcao::LimparFila) => {
                if self.ensure_engine(cx)
                    && let Some(handle) = &self.engine
                {
                    handle.send(talune_engine::Command::ClearQueue);
                }
            }
            _ => {}
        }
        cx.notify();
    }

    fn context_menu_overlay(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(menu) = &self.context_menu else {
            return div().into_any_element();
        };
        // Dropdown inteiro, sem corte nem scroll: vira para a esquerda/cima
        // quando não cabe a partir do clique.
        let viewport = window.viewport_size();
        let margem = size::PAGE_PADDING;
        let menu_x = if menu.x + 280.0 > viewport.width.as_f32() - margem {
            (menu.x - 280.0).max(margem)
        } else {
            menu.x.max(margem)
        };
        let cabeca: Option<(Option<String>, String, String)> = match &menu.alvo {
            MenuAlvo::Track(t) => Some((t.album_cover.clone(), t.title.clone(), t.artist.clone())),
            MenuAlvo::QueueItem { track, .. } => Some((
                track.album_cover.clone(),
                track.title.clone(),
                track.artist.clone(),
            )),
            MenuAlvo::Album {
                title,
                subtitle,
                cover,
                ..
            } => Some((cover.clone(), title.clone(), subtitle.clone())),
            MenuAlvo::Artist { title, cover, .. } => {
                Some((cover.clone(), title.clone(), String::new()))
            }
            MenuAlvo::Playlist(p) => Some((p.cover.clone(), p.title.clone(), String::new())),
            MenuAlvo::Recent(r) => Some((
                r.cover.clone(),
                r.title.clone(),
                r.subtipo.clone().unwrap_or_default(),
            )),
            MenuAlvo::Folder { name, .. } => Some((None, name.clone(), String::new())),
        };
        let tem_cabeca = cabeca.is_some()
            && menu.confirm.is_none()
            && menu.prompt.is_none()
            && menu.picker.is_none()
            && menu.folder_picker.is_none();
        let mut altura = 8.0f32;
        for item in self.menu_itens(&menu.alvo) {
            altura += match item {
                MenuEntrada::Item(_, _) => 36.0,
                MenuEntrada::Separador => 11.0,
            };
        }
        if tem_cabeca {
            altura += 61.0;
        }
        if menu.confirm.is_some() {
            altura += 80.0;
        }
        if menu.prompt.is_some() {
            altura += 48.0;
        }
        if menu.picker.is_some() || menu.folder_picker.is_some() {
            altura += 260.0;
        }
        altura += 8.0;
        let menu_y = if menu.y + altura > viewport.height.as_f32() - margem {
            (menu.y - altura).max(margem)
        } else {
            menu.y.max(margem)
        };
        let mut lista = v_flex().w_full().gap(px(2.0));
        if let Some(confirm) = &menu.confirm {
            let (titulo, descricao) = match confirm {
                ConfirmKind::DeletePlaylist(p) => (
                    "Excluir playlist?",
                    format!(
                        "“{}” sairá da sua biblioteca. Esta ação não pode ser desfeita.",
                        p.title
                    ),
                ),
                ConfirmKind::DeleteFolder(_, nome) => (
                    "Excluir pasta?",
                    format!(
                        "“{nome}” será removida; as playlists dela voltam para a raiz. Esta ação não pode ser desfeita."
                    ),
                ),
            };
            lista = lista
                .child(
                    div()
                        .px(px(12.0))
                        .pt(px(8.0))
                        .pb(px(4.0))
                        .text_size(px(14.0))
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                        .child(titulo),
                )
                .child(
                    div()
                        .px(px(12.0))
                        .py(px(4.0))
                        .text_size(px(12.0))
                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                        .child(descricao),
                )
                .child(
                    h_flex()
                        .w_full()
                        .justify_end()
                        .gap(px(8.0))
                        .px(px(12.0))
                        .py(px(8.0))
                        .child(
                            div()
                                .id("confirm-cancel")
                                .px(px(10.0))
                                .py(px(4.0))
                                .rounded(px(size::RADIUS_MD))
                                .border_1()
                                .border_color(gpui_kit::rgba(color::BORDER))
                                .cursor_pointer()
                                .hover(|st| st.bg(gpui_kit::rgba(color::SURFACE_OVERLAY)))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.context_menu = None;
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                        .child("Cancelar"),
                                ),
                        )
                        .child(
                            div()
                                .id("confirm-execute")
                                .px(px(10.0))
                                .py(px(4.0))
                                .rounded(px(size::RADIUS_MD))
                                .bg(gpui_kit::rgba(color::DANGER))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| this.executar_confirm(cx)))
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                        .text_color(gpui_kit::rgba(color::BACKGROUND))
                                        .child("Excluir"),
                                ),
                        ),
                );
        } else if let Some(prompt) = &menu.prompt {
            let titulo = match prompt {
                PromptKind::RenamePlaylist(_) => "Editar playlist",
                PromptKind::CreatePlaylist => "Nova playlist",
                PromptKind::CreateFolder { .. } => "Nova pasta",
                PromptKind::RenameFolder { .. } => "Renomear pasta",
            };
            lista = lista
                .child(
                    div()
                        .px(px(12.0))
                        .pt(px(8.0))
                        .pb(px(4.0))
                        .text_size(px(14.0))
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                        .child(titulo),
                )
                .child(
                    div()
                        .mx(px(12.0))
                        .my(px(4.0))
                        .px(px(10.0))
                        .py(px(6.0))
                        .rounded(px(size::RADIUS_MD))
                        .border_1()
                        .border_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                        .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                        .child(
                            div()
                                .overflow_hidden()
                                .text_size(px(14.0))
                                .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                .child(if menu.prompt_text.is_empty() {
                                    "Nome".to_string()
                                } else {
                                    menu.prompt_text.clone()
                                }),
                        ),
                )
                .child(
                    h_flex()
                        .w_full()
                        .justify_end()
                        .gap(px(8.0))
                        .px(px(12.0))
                        .py(px(8.0))
                        .child(
                            div()
                                .id("prompt-cancel")
                                .px(px(10.0))
                                .py(px(4.0))
                                .rounded(px(size::RADIUS_MD))
                                .border_1()
                                .border_color(gpui_kit::rgba(color::BORDER))
                                .cursor_pointer()
                                .hover(|st| st.bg(gpui_kit::rgba(color::SURFACE_OVERLAY)))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.context_menu = None;
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                        .child("Cancelar"),
                                ),
                        )
                        .child(
                            div()
                                .id("prompt-save")
                                .px(px(10.0))
                                .py(px(4.0))
                                .rounded(px(size::RADIUS_MD))
                                .bg(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| this.submit_prompt(cx)))
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                        .text_color(gpui_kit::rgba(color::BACKGROUND))
                                        .child("Salvar"),
                                ),
                        ),
                );
        } else if let Some(uuid) = &menu.folder_picker {
            lista = lista.child(
                div()
                    .px(px(12.0))
                    .py(px(6.0))
                    .text_size(px(11.0))
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                    .child(tracked_caps("Mover para a pasta")),
            );
            let uuid_click = uuid.clone();
            lista = lista.child(
                div()
                    .id("menu-folder-create")
                    .px(px(12.0))
                    .py(px(6.0))
                    .rounded(px(size::RADIUS_SM))
                    .cursor_pointer()
                    .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                    .on_click(cx.listener({
                        let uuid2 = uuid_click.clone();
                        move |this, _, _, cx| {
                            this.abrir_prompt(
                                PromptKind::CreateFolder {
                                    mover_playlist: Some(uuid2.clone()),
                                    parent: None,
                                },
                                "",
                                cx,
                            )
                        }
                    }))
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(icon("bx-folder-plus", color::TEXT_SECONDARY))
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                    .child("Nova pasta…"),
                            ),
                    ),
            );
            lista = lista.child(
                div()
                    .id("menu-folder-root")
                    .px(px(12.0))
                    .py(px(6.0))
                    .rounded(px(size::RADIUS_SM))
                    .cursor_pointer()
                    .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                    .on_click(cx.listener({
                        let uuid2 = uuid_click.clone();
                        move |this, _, _, cx| {
                            let Some(api) = this.api.clone() else {
                                return;
                            };
                            let uuid3 = uuid2.clone();
                            let load = crate::runtime::spawn(async move {
                                api.move_playlists_to_folder(
                                    &[talune_model::PlaylistId(uuid3)],
                                    None,
                                )
                                .await
                            });
                            cx.spawn(async move |this, cx| {
                                if let Ok(Ok(())) = load.await {
                                    let _ = this.update(cx, |shell, cx| {
                                        shell.context_menu = None;
                                        shell.recarregar_playlists(cx);
                                        cx.notify();
                                    });
                                }
                            })
                            .detach();
                        }
                    }))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                            .child(self.strings.playlists_root),
                    ),
            );
            for pasta in &self.sidebar_folders {
                let uuid2 = uuid_click.clone();
                let folder_id = pasta.id.clone();
                lista = lista.child(
                    div()
                        .id(format!("menu-folder-{}", pasta.id))
                        .px(px(12.0))
                        .py(px(6.0))
                        .rounded(px(size::RADIUS_SM))
                        .cursor_pointer()
                        .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let Some(api) = this.api.clone() else {
                                return;
                            };
                            let uuid3 = uuid2.clone();
                            let folder3 = folder_id.clone();
                            let load = crate::runtime::spawn(async move {
                                api.move_playlists_to_folder(
                                    &[talune_model::PlaylistId(uuid3)],
                                    Some(&folder3),
                                )
                                .await
                            });
                            cx.spawn(async move |this, cx| {
                                if let Ok(Ok(())) = load.await {
                                    let _ = this.update(cx, |shell, cx| {
                                        shell.context_menu = None;
                                        shell.recarregar_playlists(cx);
                                        cx.notify();
                                    });
                                }
                            })
                            .detach();
                        }))
                        .child(
                            div()
                                .overflow_hidden()
                                .text_size(px(14.0))
                                .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                .child(pasta.name.clone()),
                        ),
                );
            }
        } else if let Some(faixas_picker) = &menu.picker {
            lista = lista.child(
                div()
                    .px(px(12.0))
                    .py(px(6.0))
                    .text_size(px(11.0))
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                    .child(tracked_caps("Adicionar à playlist")),
            );
            if self.sidebar_playlists.is_empty() {
                lista = lista.child(
                    div()
                        .px(px(12.0))
                        .py(px(6.0))
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                        .child("Nenhuma playlist."),
                );
            }
            for playlist in &self.sidebar_playlists {
                let faixas = faixas_picker.clone();
                lista = lista.child(
                    div()
                        .id(format!("menu-pick-{}", playlist.uuid))
                        .px(px(12.0))
                        .py(px(6.0))
                        .rounded(px(size::RADIUS_SM))
                        .cursor_pointer()
                        .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                        .on_click(cx.listener({
                            let uuid = playlist.uuid.clone();
                            move |this, _, _, cx| {
                                let Some(api) = this.api.clone() else {
                                    return;
                                };
                                let ids: Vec<talune_model::TrackId> =
                                    faixas.iter().map(|t| talune_model::TrackId(t.id)).collect();
                                let uuid2 = uuid.clone();
                                let load = crate::runtime::spawn(async move {
                                    api.add_tracks(&talune_model::PlaylistId(uuid2), &ids, None)
                                        .await
                                });
                                cx.spawn(async move |this, cx| {
                                    if let Ok(Ok(_)) = load.await {
                                        let _ = this.update(cx, |shell, cx| {
                                            shell.context_menu = None;
                                            cx.notify();
                                        });
                                    }
                                })
                                .detach();
                            }
                        }))
                        .child(
                            div()
                                .overflow_hidden()
                                .text_size(px(14.0))
                                .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                .child(playlist.title.clone()),
                        ),
                );
            }
        } else {
            if let Some((capa_cabeca, titulo_cabeca, subtitulo_cabeca)) = cabeca {
                lista = lista.child(
                    h_flex()
                        .items_center()
                        .gap(px(12.0))
                        .px(px(8.0))
                        .pt(px(6.0))
                        .pb(px(10.0))
                        .mb(px(2.0))
                        .border_b_1()
                        .border_color(gpui_kit::rgba(color::BORDER))
                        .child(match capa_cabeca {
                            Some(url) => div()
                                .w(px(size::COVER_ROW))
                                .h(px(size::COVER_ROW))
                                .flex_shrink_0()
                                .rounded(px(size::RADIUS_ART))
                                .overflow_hidden()
                                .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                                .child(
                                    img(crate::ui::url_redimensionada(&url, 160))
                                        .size_full()
                                        .object_fit(ObjectFit::Cover)
                                        .rounded(px(size::RADIUS_ART)),
                                )
                                .into_any_element(),
                            None => div()
                                .w(px(size::COVER_ROW))
                                .h(px(size::COVER_ROW))
                                .flex_shrink_0()
                                .rounded(px(size::RADIUS_ART))
                                .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                                .into_any_element(),
                        })
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap(px(1.0))
                                .child(
                                    div()
                                        .min_w_0()
                                        .line_clamp(1)
                                        .overflow_hidden()
                                        .text_size(px(14.0))
                                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                                        .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                        .child(titulo_cabeca),
                                )
                                .when(!subtitulo_cabeca.is_empty(), |d| {
                                    d.child(
                                        div()
                                            .min_w_0()
                                            .line_clamp(1)
                                            .overflow_hidden()
                                            .text_size(px(12.0))
                                            .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                            .child(subtitulo_cabeca),
                                    )
                                }),
                        ),
                );
            }
            let entradas = self.menu_itens(&menu.alvo);
            let mut ultimo_foi_item = false;
            for (i, entrada) in entradas.iter().enumerate() {
                match entrada {
                    MenuEntrada::Separador => {
                        if !ultimo_foi_item || i + 1 >= entradas.len() {
                            continue;
                        }
                        ultimo_foi_item = false;
                        lista = lista.child(
                            div()
                                .h(px(1.0))
                                .mx(px(8.0))
                                .my(px(4.0))
                                .bg(gpui_kit::rgba(color::BORDER)),
                        );
                    }
                    MenuEntrada::Item(rotulo, acao) => {
                        ultimo_foi_item = true;
                        let acao_op = *acao;
                        lista = lista.child(
                            div()
                                .id(format!("menu-item-{i}"))
                                .px(px(12.0))
                                .py(px(6.0))
                                .rounded(px(size::RADIUS_SM))
                                .cursor_pointer()
                                .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.menu_action(acao_op, cx);
                                }))
                                .child(
                                    div()
                                        .text_size(px(14.0))
                                        .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                        .child(rotulo.clone()),
                                ),
                        );
                    }
                }
            }
        }
        div()
            .id("context-menu-backdrop")
            .absolute()
            .inset_0()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.context_menu = None;
                    cx.notify();
                }),
            )
            .child(
                div()
                    .id("context-menu")
                    .absolute()
                    .left(px(menu_x))
                    .top(px(menu_y))
                    .w(px(280.0))
                    .max_h(px((viewport.height.as_f32() - menu_y).max(0.0)))
                    .overflow_y_scroll()
                    .track_scroll(&self.context_menu_scroll)
                    .rounded(px(size::RADIUS_MD))
                    .border_1()
                    .border_color(gpui_kit::rgba(color::BORDER))
                    .bg(gpui_kit::rgba(color::SURFACE_OVERLAY))
                    .p(px(4.0))
                    .occlude()
                    .child(lista),
            )
            .into_any_element()
    }

    fn carregar_recentes(&mut self, cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else {
            return;
        };
        let load = crate::runtime::spawn(async move { api.recently_played(20).await });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(itens)) = load.await {
                let recentes = montar_recentes(itens);
                let _ = this.update(cx, |shell, cx| {
                    shell.sidebar_recentes = recentes;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn recarregar_playlists(&mut self, cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else {
            return;
        };
        let load = crate::runtime::spawn(async move { api.user_playlists(0, 50).await });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(page)) = load.await {
                let playlists: Vec<SidebarPlaylist> = page
                    .items
                    .iter()
                    .map(|p| SidebarPlaylist {
                        uuid: p.id.0.clone(),
                        title: p.title.clone(),
                        cover: p
                            .square_image
                            .as_ref()
                            .or(p.image.as_ref())
                            .map(|img| img.url(480, 480)),
                    })
                    .collect();
                let _ = this.update(cx, |shell, cx| {
                    shell.sidebar_playlists = playlists;
                    cx.notify();
                });
            }
        })
        .detach();
        let Some(api) = self.api.clone() else {
            return;
        };
        let load = crate::runtime::spawn(async move { api.playlist_folders().await });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(folders)) = load.await {
                let pastas: Vec<SidebarFolder> = folders
                    .iter()
                    .map(|f| SidebarFolder {
                        id: f.id.clone(),
                        name: f.name.clone(),
                        playlists: f.playlists.iter().map(|p| p.0.clone()).collect(),
                    })
                    .collect();
                let _ = this.update(cx, |shell, cx| {
                    shell.sidebar_folders = pastas;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn abrir_prompt(&mut self, prompt: PromptKind, inicial: &str, cx: &mut Context<Self>) {
        if let Some(menu) = &mut self.context_menu {
            menu.prompt = Some(prompt);
            menu.prompt_text = inicial.to_string();
            menu.picker = None;
            menu.folder_picker = None;
            menu.confirm = None;
        }
        cx.notify();
    }

    fn submit_prompt(&mut self, cx: &mut Context<Self>) {
        let Some(menu) = &self.context_menu else {
            return;
        };
        let Some(kind) = menu.prompt.clone() else {
            return;
        };
        let texto = menu.prompt_text.trim().to_string();
        if texto.is_empty() {
            return;
        }
        let Some(api) = self.api.clone() else {
            return;
        };
        let load = crate::runtime::spawn(async move {
            match &kind {
                PromptKind::RenamePlaylist(p) => {
                    api.update_playlist(
                        &talune_model::PlaylistId(p.uuid.clone()),
                        Some(&texto),
                        None,
                        None,
                    )
                    .await
                }
                PromptKind::CreatePlaylist => api
                    .create_playlist(&texto, "", true, None)
                    .await
                    .map(|_| ()),
                PromptKind::CreateFolder {
                    mover_playlist,
                    parent,
                } => {
                    api.create_folder(&texto, parent.as_deref()).await?;
                    if let Some(uuid) = mover_playlist {
                        let folders = api.playlist_folders().await?;
                        if let Some(f) = folders.iter().find(|f| f.name == texto) {
                            let fid = f.id.clone();
                            api.move_playlists_to_folder(
                                &[talune_model::PlaylistId(uuid.clone())],
                                Some(&fid),
                            )
                            .await?;
                        }
                    }
                    Ok(())
                }
                PromptKind::RenameFolder { id } => api.rename_folder(id, &texto).await,
            }
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(())) = load.await {
                let _ = this.update(cx, |shell, cx| {
                    shell.context_menu = None;
                    shell.recarregar_playlists(cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn executar_confirm(&mut self, cx: &mut Context<Self>) {
        let Some(menu) = &self.context_menu else {
            return;
        };
        let Some(confirm) = menu.confirm.clone() else {
            return;
        };
        let Some(api) = self.api.clone() else {
            return;
        };
        let playlists_da_pasta: Vec<String> = match &confirm {
            ConfirmKind::DeleteFolder(id, _) => self
                .sidebar_folders
                .iter()
                .find(|f| &f.id == id)
                .map(|f| f.playlists.clone())
                .unwrap_or_default(),
            ConfirmKind::DeletePlaylist(_) => Vec::new(),
        };
        let confirm_spawn = confirm.clone();
        let load = crate::runtime::spawn(async move {
            match &confirm_spawn {
                ConfirmKind::DeletePlaylist(p) => {
                    api.delete_playlist(&talune_model::PlaylistId(p.uuid.clone()))
                        .await
                }
                ConfirmKind::DeleteFolder(id, _) => {
                    let pls: Vec<talune_model::PlaylistId> = playlists_da_pasta
                        .iter()
                        .map(|u| talune_model::PlaylistId(u.clone()))
                        .collect();
                    api.delete_folder(id, &pls).await
                }
            }
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(())) = load.await {
                let _ = this.update(cx, |shell, cx| {
                    shell.context_menu = None;
                    if matches!(&confirm, ConfirmKind::DeletePlaylist(_))
                        && let Some(id) = &shell.detail_id
                        && matches!(&confirm, ConfirmKind::DeletePlaylist(p) if id == &format!("playlist-{}", p.uuid))
                    {
                        shell.go_to(View::Home, cx);
                    }
                    shell.recarregar_playlists(cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn alternar_publico(&mut self, uuid: &str, cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else {
            return;
        };
        let cache = self.visibility_cache.get(uuid).copied();
        let uuid_spawn = uuid.to_string();
        let load = crate::runtime::spawn(async move {
            let publico = match cache {
                Some(b) => b,
                None => api
                    .playlist_visibility(&talune_model::PlaylistId(uuid_spawn.clone()))
                    .await?
                    .unwrap_or(false),
            };
            api.update_playlist(
                &talune_model::PlaylistId(uuid_spawn.clone()),
                None,
                None,
                Some(!publico),
            )
            .await?;
            Ok::<(String, bool), talune_tidal::error::ApiError>((uuid_spawn, !publico))
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok((uuid2, novo))) = load.await {
                let _ = this.update(cx, |shell, cx| {
                    shell.visibility_cache.insert(uuid2, novo);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn sidebar_folder_header(
        &self,
        folder: &SidebarFolder,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let recolhida = self.settings.sidebar_recolhida || self.sidebar_auto;
        let expandida = !self.collapsed_folders.contains(&folder.id);
        let folder_click = folder.clone();
        div()
            .id(format!("side-folder-{}", folder.id))
            .cursor_pointer()
            .rounded(px(size::RADIUS_MD))
            .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
            .on_click(cx.listener({
                let id = folder.id.clone();
                move |this, _, _, cx| {
                    if this.collapsed_folders.contains(&id) {
                        this.collapsed_folders.remove(&id);
                    } else {
                        this.collapsed_folders.insert(id.clone());
                    }
                    cx.notify();
                }
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener({
                    let alvo_folder = folder_click.clone();
                    move |this, event: &MouseDownEvent, _, cx| {
                        this.open_context_menu(
                            MenuAlvo::Folder {
                                id: alvo_folder.id.clone(),
                                name: alvo_folder.name.clone(),
                            },
                            event.position.x.as_f32(),
                            event.position.y.as_f32(),
                            cx,
                        )
                    }
                }),
            )
            .child(
                h_flex()
                    .w_full()
                    .h(px(size::TRACK_ROW))
                    .items_center()
                    .gap(px(8.0))
                    .px(px(8.0))
                    .when(recolhida, |d| d.justify_center())
                    .child(icon(
                        if expandida {
                            "bx-chevron-down"
                        } else {
                            "bx-chevron-right"
                        },
                        color::TEXT_MUTED,
                    ))
                    .when(!recolhida, |d| {
                        d.child(
                            h_flex()
                                .flex_1()
                                .min_w_0()
                                .items_center()
                                .gap(px(8.0))
                                .child(icon("bx-folder", color::TEXT_SECONDARY))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .text_size(px(14.0))
                                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                        .child(folder.name.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                        .child(folder.playlists.len().to_string()),
                                ),
                        )
                    }),
            )
    }

    fn sidebar_thumb(
        &self,
        cover: &Option<String>,
        iniciais: Option<String>,
        icone: &str,
    ) -> impl IntoElement {
        let base = div()
            .w(px(size::COVER_ROW))
            .h(px(size::COVER_ROW))
            .flex_shrink_0()
            .rounded(px(size::RADIUS_ART))
            .overflow_hidden()
            .bg(gpui_kit::rgba(color::SURFACE_RAISED));
        match cover {
            Some(url) => base
                .child(
                    img(crate::ui::url_redimensionada(url, 160))
                        .size_full()
                        .object_fit(ObjectFit::Cover)
                        .rounded(px(size::RADIUS_ART)),
                )
                .into_any_element(),
            None => base
                .flex()
                .items_center()
                .justify_center()
                .child(match iniciais {
                    Some(txt) => div()
                        .text_size(px(11.0))
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                        .child(txt)
                        .into_any_element(),
                    None => icon(icone, color::TEXT_SECONDARY).into_any_element(),
                })
                .into_any_element(),
        }
    }

    fn sidebar_recent_row(&self, item: &SidebarRecent, cx: &mut Context<Self>) -> impl IntoElement {
        let recolhida = self.settings.sidebar_recolhida || self.sidebar_auto;
        let chave = match &item.destino {
            RecentDestino::Album(id) => format!("album-{id}"),
            RecentDestino::Artist(id) => format!("artist-{id}"),
            RecentDestino::Playlist(uuid) => format!("playlist-{uuid}"),
        };
        let iniciais = if item.eh_artista {
            Some(iniciais_de(&item.title))
        } else {
            None
        };
        let icone = match &item.destino {
            RecentDestino::Playlist(_) => "bx-list-music",
            _ => "bx-album-covers",
        };
        let thumb = self.sidebar_thumb(&item.cover, iniciais, icone);
        let clicado = item.clone();
        let direito = item.clone();
        let subtipo = item.subtipo.clone();
        let titulo = item.title.clone();
        div()
            .id(format!("side-recent-{chave}"))
            .cursor_pointer()
            .rounded(px(size::RADIUS_MD))
            .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    this.open_context_menu(
                        MenuAlvo::Recent(direito.clone()),
                        event.position.x.as_f32(),
                        event.position.y.as_f32(),
                        cx,
                    )
                }),
            )
            .on_click(cx.listener(move |this, _, _, cx| this.open_recent(&clicado, cx)))
            .child(
                h_flex()
                    .w_full()
                    .h(px(size::TRACK_ROW))
                    .items_center()
                    .gap(px(12.0))
                    .px(px(8.0))
                    .when(recolhida, |d| d.justify_center())
                    .child(thumb)
                    .when(!recolhida, |d| {
                        d.child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(14.0))
                                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                        .child(titulo),
                                )
                                .when(subtipo.is_some(), |d| {
                                    d.child(
                                        div()
                                            .truncate()
                                            .text_size(px(11.0))
                                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                            .child(subtipo.unwrap_or_default()),
                                    )
                                }),
                        )
                    }),
            )
    }

    fn sidebar_playlist_row(
        &self,
        item: &SidebarPlaylist,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let recolhida = self.settings.sidebar_recolhida || self.sidebar_auto;
        let thumb = self.sidebar_thumb(&item.cover, None, "bx-list-music");
        let clicado = item.clone();
        let direito = item.clone();
        let titulo = item.title.clone();
        div()
            .id(format!("side-playlist-{}", item.uuid))
            .cursor_pointer()
            .rounded(px(size::RADIUS_MD))
            .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    this.open_context_menu(
                        MenuAlvo::Playlist(direito.clone()),
                        event.position.x.as_f32(),
                        event.position.y.as_f32(),
                        cx,
                    )
                }),
            )
            .on_click(cx.listener(move |this, _, _, cx| this.open_sidebar_playlist(&clicado, cx)))
            .child(
                h_flex()
                    .w_full()
                    .h(px(size::TRACK_ROW))
                    .items_center()
                    .gap(px(12.0))
                    .px(px(8.0))
                    .when(recolhida, |d| d.justify_center())
                    .child(thumb)
                    .when(!recolhida, |d| {
                        d.child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(px(14.0))
                                .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                .child(titulo),
                        )
                    }),
            )
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let s = self.strings;
        let recolhida = self.settings.sidebar_recolhida || self.sidebar_auto;
        let expandir = mostrar_expandir(recolhida, self.sidebar_header_hover);
        let logada = self.logada();
        let na_colecao = self.view == View::Collection;
        let contagem_artistas = self.contagens.as_ref().map(|c| c.artists.clone());
        let contagem_albuns = self.contagens.as_ref().map(|c| c.albums.clone());
        let contagem_faixas = self.contagens.as_ref().map(|c| c.tracks.clone());
        let mut secao_recentes = v_flex().gap(px(2.0)).child(self.section_title(s.recently));
        for item in &self.sidebar_recentes {
            secao_recentes = secao_recentes.child(self.sidebar_recent_row(item, cx));
        }
        secao_recentes = secao_recentes.child(self.nav_item(
            "nav-history",
            "Histórico completo",
            "bx-history",
            self.view == View::Activity,
            View::Activity,
            "",
            None,
            cx,
        ));
        let mut lista_playlists = v_flex().gap(px(2.0));
        let em_pastas: std::collections::HashSet<String> = self
            .sidebar_folders
            .iter()
            .flat_map(|f| f.playlists.iter().cloned())
            .collect();
        for folder in &self.sidebar_folders {
            lista_playlists = lista_playlists.child(self.sidebar_folder_header(folder, cx));
            if !self.collapsed_folders.contains(&folder.id) {
                for uuid in &folder.playlists {
                    if let Some(item) = self.sidebar_playlists.iter().find(|p| &p.uuid == uuid) {
                        lista_playlists =
                            lista_playlists.child(self.sidebar_playlist_row(item, cx));
                    }
                }
            }
        }
        let mut soltas: Vec<&SidebarPlaylist> = self
            .sidebar_playlists
            .iter()
            .filter(|p| !em_pastas.contains(&p.uuid))
            .collect();
        soltas.sort_by_key(|p| {
            if self.settings.pinned_playlists.contains(&p.uuid) {
                0
            } else {
                1
            }
        });
        for item in soltas {
            lista_playlists = lista_playlists.child(self.sidebar_playlist_row(item, cx));
        }
        lista_playlists = lista_playlists.child(
            div()
                .id("side-new-playlist")
                .cursor_pointer()
                .rounded(px(size::RADIUS_MD))
                .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &MouseDownEvent, _, cx| {
                        this.context_menu = Some(MenuState {
                            x: event.position.x.as_f32(),
                            y: event.position.y.as_f32(),
                            alvo: MenuAlvo::Playlist(SidebarPlaylist {
                                uuid: String::new(),
                                title: String::new(),
                                cover: None,
                            }),
                            picker: None,
                            prompt: Some(PromptKind::CreatePlaylist),
                            prompt_text: String::new(),
                            confirm: None,
                            folder_picker: None,
                        });
                        cx.notify();
                    }),
                )
                .child(
                    h_flex()
                        .w_full()
                        .h(px(size::TRACK_ROW))
                        .items_center()
                        .gap(px(12.0))
                        .px(px(8.0))
                        .when(recolhida, |d| d.justify_center())
                        .child(icon("bx-plus", color::TEXT_SECONDARY))
                        .when(!recolhida, |d| {
                            d.child(
                                div()
                                    .text_size(px(14.0))
                                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                    .child("Nova playlist"),
                            )
                        }),
                ),
        );
        // Só a lista rola: o título da seção fica fixo acima da área
        // rolável e nav/coleção/recentes nunca se movem.
        let secao_playlists = v_flex()
            .flex_1()
            .min_h_0()
            .gap(px(2.0))
            .child(self.section_title(s.playlists))
            .child(
                div()
                    .id("sidebar-playlists-scroll")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.sidebar_playlists_scroll)
                    .child(lista_playlists),
            );

        v_flex()
            .w(if recolhida { px(72.0) } else { px(size::RAIL) })
            .h_full()
            .flex_shrink_0()
            .bg(gpui_kit::rgba(color::BACKGROUND))
            .border_r_1()
            .border_color(gpui_kit::rgba(color::BORDER))
            .px(px(12.0))
            .pt(px(16.0))
            .pb(sidebar_bottom_offset(self.settings.player_mode.as_str()))
            .gap(px(16.0))
            .child(
                h_flex()
                    .id("sidebar-header")
                    .w_full()
                    .justify_between()
                    .items_center()
                    .pb(px(12.0))
                    .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                        this.sidebar_header_hover = *hovered;
                        cx.notify();
                    }))
                    .when(!expandir, |d| {
                        d.child(
                            div()
                                .id("rail-logo")
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.go_to(View::Home, cx);
                                    cx.notify();
                                }))
                                .child(icon_sized("simbolo", color::TEXT_PRIMARY, 28.0)),
                        )
                    })
                    .when(expandir, |d| {
                        d.child(
                            div()
                                .id("toggle-sidebar")
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.settings.sidebar_recolhida =
                                        !this.settings.sidebar_recolhida;
                                    let _ = this.persist_settings();
                                    cx.notify();
                                }))
                                .child(icon("bx-chevron-right", color::TEXT_MUTED)),
                        )
                    })
                    .when(!recolhida, |d| {
                        d.child(
                            div()
                                .id("toggle-sidebar")
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.settings.sidebar_recolhida =
                                        !this.settings.sidebar_recolhida;
                                    let _ = this.persist_settings();
                                    cx.notify();
                                }))
                                .child(icon("bx-chevron-left", color::TEXT_MUTED)),
                        )
                    }),
            )
            .child(
                div()
                    .id("sidebar-nav")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .child(
                        v_flex()
                            .w_full()
                            .flex_1()
                            .min_h_0()
                            .gap(px(16.0))
                            .child(
                                v_flex()
                                    .gap(px(2.0))
                                    .child(self.nav_item(
                                        "nav-music",
                                        s.music,
                                        "bx-music",
                                        self.view == View::Home,
                                        View::Home,
                                        "",
                                        None,
                                        cx,
                                    ))
                                    .child(self.nav_item(
                                        "nav-explore",
                                        s.explore,
                                        "bx-globe",
                                        matches!(&self.view, View::Explore)
                                            || matches!(&self.view, View::ShelfPage { path, .. } if is_module_page(path)),
                                        View::Explore,
                                        "",
                                        None,
                                        cx,
                                    ))
                                    .child(self.nav_item(
                                        "nav-feed",
                                        s.feed,
                                        "bx-bell",
                                        self.view == View::Feed,
                                        View::Feed,
                                        "",
                                        None,
                                        cx,
                                    )),
                            )
                            .when(logada, |d| {
                                d.child(
                                    v_flex()
                                        .gap(px(2.0))
                                        .child(
                                            div()
                                                .id("nav-collection-hub")
                                                .cursor_pointer()
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.collection_kind = "";
                                                    this.go_to(View::Collection, cx);
                                                    cx.notify();
                                                }))
                                                .child(self.section_title(s.collection)),
                                        )
                                        .child(self.nav_item(
                                            "nav-recent-add",
                                            s.recent_additions,
                                            "bx-history",
                                            na_colecao && self.collection_kind == "recentes",
                                            View::Collection,
                                            "recentes",
                                            None,
                                            cx,
                                        ))
                                        .child(self.nav_item(
                                            "nav-artists",
                                            s.artists,
                                            "bx-microphone-alt-2",
                                            na_colecao && self.collection_kind == "artistas",
                                            View::Collection,
                                            "artistas",
                                            contagem_artistas,
                                            cx,
                                        ))
                                        .child(self.nav_item(
                                            "nav-albums",
                                            s.albums,
                                            "bx-album-covers",
                                            na_colecao && self.collection_kind == "albuns",
                                            View::Collection,
                                            "albuns",
                                            contagem_albuns,
                                            cx,
                                        ))
                                        .child(self.nav_item(
                                            "nav-tracks",
                                            s.tracks,
                                            "bx-music",
                                            na_colecao && self.collection_kind == "faixas",
                                            View::Collection,
                                            "faixas",
                                            contagem_faixas,
                                            cx,
                                        )),
                                )
                            })
                            .when(logada && !self.sidebar_recentes.is_empty(), |d| {
                                d.child(secao_recentes)
                            })
                            .when(logada, |d| d.child(secao_playlists)),
                    ),
            )
            .child(
                v_flex().gap(px(2.0)).when(!logada, |d| {
                    d.child(self.nav_item(
                        "nav-signin",
                        s.sign_in,
                        "bx-enter",
                        self.view == View::Auth,
                        View::Auth,
                        "",
                        None,
                        cx,
                    ))
                }),
            )
    }

    fn top_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let pill = |content: gpui_kit::AnyElement| {
            h_flex()
                .items_center()
                .gap(px(4.0))
                .p(px(4.0))
                .rounded(px(999.0))
                .border_1()
                .border_color(gpui_kit::rgba(color::BORDER))
                .when(self.settings.transparency, |d| {
                    d.backdrop_blur(px(24.0))
                        .backdrop_tint(gpui_kit::rgba(color::TOPBAR_TINT), 0.62)
                })
                .when(!self.settings.transparency, |d| {
                    d.bg(gpui_kit::rgba(color::SURFACE_RAISED))
                })
                .child(content)
        };
        let expandida = self.search_expanded || !self.search_input.read(cx).value().is_empty();
        let iniciais: String = self
            .user_nome
            .split_whitespace()
            .take(2)
            .filter_map(|parte| parte.chars().next())
            .collect::<String>()
            .to_uppercase();
        h_flex()
            .w_full()
            .flex_shrink_0()
            .justify_between()
            .items_center()
            .px(px(size::PAGE_PADDING))
            .py(px(16.0))
            .child(pill(
                h_flex()
                    .child(
                        div()
                            .id("nav-back")
                            .block_mouse_except_scroll()
                            .w(px(36.0))
                            .h(px(36.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(999.0))
                            .cursor_pointer()
                            .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                            .on_click(cx.listener(|this, _, _, cx| this.go_back(cx)))
                            .child(icon(
                                "bx-chevron-left",
                                if self.back_stack.is_empty() && self.view == View::Home {
                                    color::TEXT_MUTED
                                } else {
                                    color::TEXT_PRIMARY
                                },
                            )),
                    )
                    .child(
                        div()
                            .id("nav-forward")
                            .block_mouse_except_scroll()
                            .w(px(36.0))
                            .h(px(36.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(999.0))
                            .cursor_pointer()
                            .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                            .on_click(cx.listener(|this, _, _, cx| this.go_forward(cx)))
                            .child(icon(
                                "bx-chevron-right",
                                if self.forward_stack.is_empty() {
                                    color::TEXT_MUTED
                                } else {
                                    color::TEXT_PRIMARY
                                },
                            )),
                    )
                    .into_any_element(),
            ))
            .child(
                h_flex()
                    .items_center()
                    .gap(px(12.0))
                    .when(expandida, |d| {
                        d.child(
                            h_flex()
                                .w(px(320.0))
                                .h(px(46.0))
                                .items_center()
                                .gap(px(8.0))
                                .px(px(12.0))
                                .rounded(px(999.0))
                                .border_1()
                                .border_color(gpui_kit::rgba(color::BORDER))
                                .when(self.settings.transparency, |d| {
                                    d.backdrop_blur(px(24.0))
                                        .backdrop_tint(gpui_kit::rgba(color::TOPBAR_TINT), 0.62)
                                })
                                .when(!self.settings.transparency, |d| {
                                    d.bg(gpui_kit::rgba(color::SURFACE_RAISED))
                                })
                                .block_mouse_except_scroll()
                                .child(icon("bx-search", color::TEXT_MUTED))
                                .child(
                                    div()
                                        .text_size(px(14.0))
                                        .flex_1()
                                        .child(Input::new(&self.search_input).appearance(false)),
                                ),
                        )
                    })
                    .when(!expandida, |d| {
                        d.child(
                            div()
                                .id("search-chip")
                                .h(px(46.0))
                                .w(px(200.0))
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .px(px(16.0))
                                .rounded(px(999.0))
                                .border_1()
                                .border_color(gpui_kit::rgba(color::BORDER))
                                .when(self.settings.transparency, |d| {
                                    d.backdrop_blur(px(24.0))
                                        .backdrop_tint(gpui_kit::rgba(color::TOPBAR_TINT), 0.62)
                                })
                                .when(!self.settings.transparency, |d| {
                                    d.bg(gpui_kit::rgba(color::SURFACE_RAISED))
                                })
                                .block_mouse_except_scroll()
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.search_expanded = true;
                                    let handle = this.search_input.read(cx).focus_handle(cx);
                                    window.focus(&handle, cx);
                                    cx.notify();
                                }))
                                .child(icon("bx-search", color::TEXT_MUTED))
                                .child(
                                    div()
                                        .text_size(px(14.0))
                                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                        .child(self.strings.search_short),
                                ),
                        )
                    })
                    .child(
                        div()
                            .id("user-menu-settings")
                            .cursor_pointer()
                            .block_mouse_except_scroll()
                            .on_click(cx.listener(|this, _, _, cx| {
                                let destino = destino_foto(this.logada());
                                this.go_to(destino, cx);
                                cx.notify();
                            }))
                            .when(self.logada() && self.user_picture.is_some(), |d| {
                                d.child(
                                    div()
                                        .w(px(32.0))
                                        .h(px(32.0))
                                        .flex_shrink_0()
                                        .rounded(px(999.0))
                                        .overflow_hidden()
                                        .child(
                                            img(self.user_picture.clone().unwrap_or_default())
                                                .size_full()
                                                .object_fit(ObjectFit::Cover)
                                                .rounded(px(999.0)),
                                        ),
                                )
                            })
                            .when(self.logada() && self.user_picture.is_none(), |d| {
                                d.child(
                                    div()
                                        .w(px(32.0))
                                        .h(px(32.0))
                                        .flex_shrink_0()
                                        .rounded(px(999.0))
                                        .bg(gpui_kit::rgba(color::SURFACE_OVERLAY))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_size(px(12.0))
                                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                        .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                        .child(if iniciais.is_empty() {
                                            "?".to_string()
                                        } else {
                                            iniciais.clone()
                                        }),
                                )
                            })
                            .when(!self.logada(), |d| {
                                d.child(pill(
                                    div()
                                        .h(px(32.0))
                                        .flex()
                                        .items_center()
                                        .px(px(12.0))
                                        .text_size(px(14.0))
                                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                        .child(self.strings.sign_in)
                                        .into_any_element(),
                                ))
                            }),
                    ),
            )
    }

    fn convite(&self, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap(px(8.0))
            .p(px(24.0))
            .rounded(px(16.0))
            .border_1()
            .border_color(gpui_kit::rgba(color::BORDER))
            .bg(gpui_kit::rgba(color::SURFACE))
            .child(
                div()
                    .text_size(px(11.0))
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                    .child(tracked_caps("Música")),
            )
            .child(
                div()
                    .text_size(px(20.0))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                    .child("Entre para ouvir"),
            )
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                    .child("Sua biblioteca, playlists e lançamentos dos artistas que você segue — com a sua conta TIDAL."),
            )
            .child(
                h_flex().child(
                div()
                    .id("home-entrar")
                    .px(px(16.0))
                    .py(px(8.0))
                    .rounded(px(8.0))
                    .cursor_pointer()
                    .bg(gpui_kit::rgba(color::TEXT_PRIMARY))
                    .text_color(gpui_kit::rgba(color::BACKGROUND))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.go_to(View::Auth, cx);
                        cx.notify();
                    }))
                    .child("Entrar com TIDAL"),
                ),
            )
    }

    fn hero(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let card = self.rails.first()?.cards.first()?.clone();
        Some(
            h_flex()
                .w_full()
                .gap(px(24.0))
                .p(px(24.0))
                .rounded(px(16.0))
                .border_1()
                .border_color(gpui_kit::rgba(color::BORDER))
                .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                .child(match &card.image {
                    Some(url) => div()
                        .w(px(192.0))
                        .h(px(192.0))
                        .flex_shrink_0()
                        .rounded(if card.tipo == fake::CardTipo::Artist {
                            px(999.0)
                        } else {
                            px(8.0)
                        })
                        .overflow_hidden()
                        .child(
                            img(url.clone())
                                .size_full()
                                .object_fit(ObjectFit::Cover)
                                .rounded(if card.tipo == fake::CardTipo::Artist {
                                    px(999.0)
                                } else {
                                    px(8.0)
                                }),
                        )
                        .into_any_element(),
                    None => div()
                        .w(px(192.0))
                        .h(px(192.0))
                        .flex_shrink_0()
                        .rounded(if card.tipo == fake::CardTipo::Artist {
                            px(999.0)
                        } else {
                            px(8.0)
                        })
                        .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                        .into_any_element(),
                })
                .child(
                    v_flex()
                        .gap(px(8.0))
                        .justify_center()
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                                .child(tracked_caps(self.strings.continue_listening)),
                        )
                        .child(
                            div()
                                .text_size(px(24.0))
                                .font_weight(gpui_kit::FontWeight::BOLD)
                                .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                .child(card.title.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(14.0))
                                .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                .child(card.subtitle.clone()),
                        )
                        .child(
                            h_flex()
                                .gap(px(8.0))
                                .pt(px(8.0))
                                .child(
                                    div()
                                        .id("hero-continuar")
                                        .cursor_pointer()
                                        .on_click(cx.listener({
                                            let card = card.clone();
                                            move |this, _, _, cx| {
                                                this.tocar_hero(&card, cx);
                                                cx.notify();
                                            }
                                        }))
                                        .child(crate::ui::botao(
                                            "hero-continuar-inner",
                                            self.strings.continue_button,
                                            crate::ui::BotaoVariante::Primario,
                                        )),
                                )
                                .child(
                                    div()
                                        .id("hero-detalhe")
                                        .cursor_pointer()
                                        .on_click(cx.listener({
                                            let card = card.clone();
                                            move |this, _, _, cx| {
                                                this.open_detail(&card, cx);
                                                cx.notify();
                                            }
                                        }))
                                        .child(crate::ui::botao(
                                            "hero-detalhe-inner",
                                            self.strings.view_detail,
                                            crate::ui::BotaoVariante::Secundario,
                                        )),
                                ),
                        ),
                ),
        )
    }

    fn home(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let s = self.strings;
        let accent = crate::theme::accent_or_brand(cx);
        let tab = |label: &str, selected: bool| {
            div()
                .h(px(32.0))
                .flex()
                .items_center()
                .px(px(12.0))
                .rounded(px(999.0))
                .when(selected, |d| {
                    d.bg(gpui_kit::rgba(color::accent_tint(accent)))
                        .text_color(gpui_kit::rgba(accent))
                })
                .when(!selected, |d| {
                    d.text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                })
                .text_size(px(14.0))
                .font_weight(gpui_kit::FontWeight::MEDIUM)
                .child(label.to_string())
        };
        let aba_atual = self.home_tab;
        let mut content = v_flex().w_full().gap(px(24.0));
        if self.api.is_none() {
            content = content.child(self.convite(cx));
        } else if !self.rails_real {
            let mut esqueleto = v_flex().w_full().gap(px(24.0)).child(
                div()
                    .w_full()
                    .h(px(192.0))
                    .rounded(px(16.0))
                    .bg(gpui_kit::rgba(color::SURFACE_RAISED)),
            );
            for _ in 0..3 {
                let mut trilho = v_flex().gap(px(12.0)).child(skeleton_block(140.0, 14.0));
                let mut fileira = h_flex().gap(px(12.0));
                for _ in 0..5 {
                    fileira = fileira.child(skeleton_block(160.0, 160.0));
                }
                trilho = trilho.child(fileira);
                esqueleto = esqueleto.child(trilho);
            }
            content = content.child(esqueleto);
        } else if let Some(hero) = self.hero(cx) {
            content = content.child(hero);
        }
        let content = content.child(
            h_flex()
                .gap(px(2.0))
                .p(px(2.0))
                .rounded(px(999.0))
                .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                .child(
                    div()
                        .id("home-tab-for-you")
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.select_home_tab(HomeTab::ForYou, cx);
                        }))
                        .child(tab(s.for_you, aba_atual == HomeTab::ForYou)),
                )
                .child(
                    div()
                        .id("home-tab-staff-picks")
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.select_home_tab(HomeTab::StaffPicks, cx);
                        }))
                        .child(tab(s.editorial, aba_atual == HomeTab::StaffPicks)),
                )
                .child(
                    div()
                        .id("home-tab-uploads")
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.select_home_tab(HomeTab::Uploads, cx);
                        }))
                        .child(tab(s.search_uploads, aba_atual == HomeTab::Uploads)),
                ),
        );
        content.child(self.home_rails(cx))
    }

    fn select_home_tab(&mut self, tab: HomeTab, cx: &mut Context<Self>) {
        self.home_tab = tab;
        self.home_tab_failed = None;
        let feed = match tab {
            HomeTab::ForYou => None,
            HomeTab::StaffPicks => Some(HomeFeed::Editorial),
            HomeTab::Uploads => Some(HomeFeed::Uploads),
        };
        if let Some(feed) = feed {
            let carregado = match feed {
                HomeFeed::Static => true,
                HomeFeed::Editorial => self.home_editorial.is_some(),
                HomeFeed::Uploads => self.home_uploads.is_some(),
            };
            if !carregado {
                self.carregar_home_tab(feed, cx);
            }
        }
        cx.notify();
    }

    fn carregar_home_tab(&mut self, feed: HomeFeed, cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else {
            return;
        };
        api.set_locale(self.settings.locale.api_tag());
        let load = crate::runtime::spawn(async move { api.home_tab(feed).await });
        self._home_task = Some(cx.spawn(async move |this, cx| {
            let resultado = load.await;
            let _ = this.update(cx, |shell, cx| {
                match resultado {
                    Ok(Ok(shelves)) => {
                        let rails = fake::rails_from_shelves(shelves);
                        match feed {
                            HomeFeed::Static => {
                                if !rails.is_empty() {
                                    shell.rails = rails;
                                }
                            }
                            HomeFeed::Editorial => shell.home_editorial = Some(rails),
                            HomeFeed::Uploads => shell.home_uploads = Some(rails),
                        }
                        shell.home_tab_failed = None;
                    }
                    Ok(Err(error)) => {
                        log::warn!("aba da home TIDAL falhou: {error}");
                        shell.home_tab_failed = Some(error.to_string());
                    }
                    Err(error) => {
                        log::warn!("aba da home TIDAL falhou: {error}");
                        shell.home_tab_failed = Some(error.to_string());
                    }
                }
                cx.notify();
            });
        }));
    }

    fn carregar_home(&mut self, cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else {
            return;
        };
        api.set_locale(self.settings.locale.api_tag());
        let load = crate::runtime::spawn(async move { api.home().await });
        self._home_task = Some(cx.spawn(async move |this, cx| {
            let resultado = load.await;
            let _ = this.update(cx, |shell, cx| {
                shell.rails_real = true;
                match resultado {
                    Ok(Ok(shelves)) => {
                        let rails = fake::rails_from_shelves(shelves);
                        if !rails.is_empty() {
                            shell.rails = rails;
                        }
                    }
                    Ok(Err(error)) => {
                        log::warn!("home TIDAL falhou: {error}");
                    }
                    Err(error) => {
                        log::warn!("home TIDAL falhou: {error}");
                    }
                }
                cx.notify();
            });
        }));
    }

    fn home_rails(&self, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.rails_real {
            return div().into_any_element();
        }
        let rails = rails_da_aba(
            self.home_tab,
            &self.rails,
            self.home_editorial.as_deref(),
            self.home_uploads.as_deref(),
        )
        .to_vec();
        if rails.is_empty()
            && let Some(falha) = self.home_tab_failed.clone()
        {
            return v_flex()
                .w_full()
                .items_center()
                .pt(px(48.0))
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                        .child(falha),
                )
                .into_any_element();
        }
        self.rails_owned(rails, cx).into_any_element()
    }

    fn grid_owned(&self, cards: Vec<fake::Card>, cx: &mut Context<Self>) -> impl IntoElement {
        let mut content = h_flex().w_full().flex_wrap().gap(px(12.0));
        for card in &cards {
            let alvo_card = alvo_do_card(card);
            content = content.child(
                div()
                    .id(format!("grid-{}", card.id))
                    .w(px(176.0))
                    .flex_shrink_0()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener({
                            let alvo_op = alvo_card.clone();
                            move |this, event: &MouseDownEvent, _, cx| {
                                if let Some(alvo) = alvo_op.clone() {
                                    this.open_context_menu(
                                        alvo,
                                        event.position.x.as_f32(),
                                        event.position.y.as_f32(),
                                        cx,
                                    );
                                }
                            }
                        }),
                    )
                    .on_click(cx.listener({
                        let card = card.clone();
                        move |this, _, _, cx| {
                            this.open_detail(&card, cx);
                            cx.notify();
                        }
                    }))
                    .child(crate::ui::cartao(
                        card,
                        &format!("grid-card-{}", card.id),
                        cx,
                    )),
            );
        }
        content
    }

    fn rails_owned(&self, rails: Vec<fake::Rail>, cx: &mut Context<Self>) -> impl IntoElement {
        let seta_rail = |id: String,
                         icone: &'static str,
                         habilitado: bool,
                         handle: gpui_kit::ScrollHandle,
                         passo: f32,
                         cx: &mut Context<Self>| {
            let mut btn = div()
                .id(id)
                .w(px(36.0))
                .h(px(36.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(999.0))
                .child(icon(
                    icone,
                    if habilitado {
                        color::TEXT_SECONDARY
                    } else {
                        color::TEXT_MUTED
                    },
                ));
            if habilitado {
                btn = btn
                    .cursor_pointer()
                    .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                    .on_click(cx.listener(move |_this, _, _, cx| {
                        let atual = handle.offset().x.as_f32();
                        let maximo = handle.max_offset().x.as_f32();
                        let novo = (atual + passo).clamp(-maximo, 0.0);
                        handle.set_offset(gpui_kit::point(px(novo), px(0.0)));
                        cx.notify();
                    }));
            }
            btn
        };
        let mut content = v_flex().w_full().gap(px(24.0));
        for rail in &rails {
            let handle = self
                .rail_scrolls
                .borrow_mut()
                .entry(rail.title.clone())
                .or_default()
                .clone();
            let mut cards = h_flex()
                .id(format!("rail-{}", rail.title))
                .gap(px(12.0))
                .overflow_x_scroll()
                .track_scroll(&handle);
            for card in &rail.cards {
                cards = cards.child(
                    div()
                        .id(card.id.clone())
                        .flex_shrink_0()
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener({
                                let alvo_card = alvo_do_card(card);
                                move |this, event: &MouseDownEvent, _, cx| {
                                    if let Some(alvo) = alvo_card.clone() {
                                        this.open_context_menu(
                                            alvo,
                                            event.position.x.as_f32(),
                                            event.position.y.as_f32(),
                                            cx,
                                        );
                                    }
                                }
                            }),
                        )
                        .on_click(cx.listener({
                            let card = card.clone();
                            move |this, _, _, cx| {
                                this.open_detail(&card, cx);
                                cx.notify();
                            }
                        }))
                        .child(crate::ui::cartao(card, &format!("card-{}", card.id), cx)),
                );
            }
            let deslocamento = handle.offset().x.as_f32();
            let maximo = handle.max_offset().x.as_f32();
            let pode_voltar = deslocamento < -0.5;
            let pode_avancar = deslocamento > -maximo + 0.5;
            content = content.child(
                v_flex()
                    .gap(px(12.0))
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_end()
                            .child(
                                div()
                                    .text_size(px(20.0))
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                    .child(rail.title.clone()),
                            )
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .gap(px(2.0))
                                            .p(px(2.0))
                                            .rounded(px(999.0))
                                            .border_1()
                                            .border_color(gpui_kit::rgba(color::BORDER))
                                            .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                                            .child(seta_rail(
                                                format!("rail-prev-{}", rail.title),
                                                "bx-chevron-left",
                                                pode_voltar,
                                                handle.clone(),
                                                188.0,
                                                cx,
                                            ))
                                            .child(seta_rail(
                                                format!("rail-next-{}", rail.title),
                                                "bx-chevron-right",
                                                pode_avancar,
                                                handle.clone(),
                                                -188.0,
                                                cx,
                                            )),
                                    )
                                    .when(ver_tudo_visivel(maximo), |d| {
                                        d.child(
                                            div()
                                                .id(format!("all-{}", rail.title))
                                                .cursor_pointer()
                                                .on_click(cx.listener({
                                                    let title = rail.title.clone();
                                                    move |this, _, _, cx| {
                                                        this.view = View::All(title.clone());
                                                        cx.notify();
                                                    }
                                                }))
                                                .child(
                                                    div()
                                                        .text_size(px(12.0))
                                                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                                        .text_color(gpui_kit::rgba(
                                                            color::TEXT_SECONDARY,
                                                        ))
                                                        .child("Ver tudo"),
                                                ),
                                        )
                                    }),
                            ),
                    )
                    .child(cards),
            );
        }
        content
    }

    fn open_sidebar_playlist(&mut self, item: &SidebarPlaylist, cx: &mut Context<Self>) {
        let card = fake::Card {
            id: format!("playlist-{}", item.uuid),
            title: item.title.clone(),
            subtitle: String::new(),
            image: item.cover.clone(),
            tipo: fake::CardTipo::Playlist,
            explicito: false,
            duration_secs: None,
            artists: Vec::new(),
        };
        self.open_detail(&card, cx);
    }

    fn open_recent(&mut self, item: &SidebarRecent, cx: &mut Context<Self>) {
        let (id, tipo) = match &item.destino {
            RecentDestino::Album(id) => (format!("album-{id}"), fake::CardTipo::Album),
            RecentDestino::Artist(id) => (format!("artist-{id}"), fake::CardTipo::Artist),
            RecentDestino::Playlist(uuid) => (format!("playlist-{uuid}"), fake::CardTipo::Playlist),
        };
        let card = fake::Card {
            id,
            title: item.title.clone(),
            subtitle: item.subtipo.clone().unwrap_or_default(),
            image: item.cover.clone(),
            tipo,
            explicito: false,
            duration_secs: None,
            artists: Vec::new(),
        };
        self.open_detail(&card, cx);
    }

    pub(crate) fn open_detail(&mut self, card: &fake::Card, cx: &mut Context<Self>) {
        self.detail_tracks = Vec::new();
        self.detail_video_cover = None;
        self.detail_album_id = None;
        self.detail_album_meta = None;
        self.detail_id = Some(card.id.clone());
        self.detail_followers = None;
        self.detail_disco = Vec::new();
        self.detail_bio = String::new();
        self.detail_similar = Vec::new();
        self.detail_latest_meta = None;
        self.detail_notice = None;
        self.detail_album_years = std::collections::HashMap::new();
        self.section_tracks = Vec::new();
        self.share_open = None;
        self.scroll.scroll_to_top_of_item(0);
        self.detail_followers = None;
        self.detail_disco = Vec::new();
        self.detail_bio = String::new();
        self.detail_similar = Vec::new();
        self.refresh_cover_loop(cx);
        self.view = View::Detail {
            title: card.title.clone(),
            subtitle: card.subtitle.clone(),
            image: card.image.clone(),
            tipo: card.tipo,
        };
        let Some(api) = self.api.clone() else {
            return;
        };
        if let Some(id) = card
            .id
            .strip_prefix("track-")
            .and_then(|n| n.parse::<u64>().ok())
        {
            if let Some(api) = self.api.clone() {
                self.detail_loading = true;
                let load = crate::runtime::spawn(async move {
                    let faixa = api.track(talune_model::TrackId(id)).await?;
                    let artista_faixa = faixa
                        .artists
                        .first()
                        .map(|a| a.name.clone())
                        .unwrap_or_default();
                    let album_ref = faixa.album.clone();
                    let tracks = match &album_ref {
                        Some(album) => api
                            .album_tracks(album.id, 0, 100)
                            .await
                            .map(|p| p.items)
                            .unwrap_or_default(),
                        None => Vec::new(),
                    };
                    let album = match &album_ref {
                        Some(album) => api.album(album.id).await.ok(),
                        None => None,
                    };
                    Ok::<
                        (
                            Option<talune_model::AlbumRef>,
                            Option<talune_model::Album>,
                            Vec<talune_model::Track>,
                            String,
                        ),
                        talune_tidal::error::ApiError,
                    >((album_ref, album, tracks, artista_faixa))
                });
                cx.spawn(async move |this, cx| {
                    let resultado = load.await;
                    let _ = this.update(cx, |shell, cx| {
                        shell.detail_loading = false;
                        if let Ok(Ok((Some(album_ref), album, tracks, artista_faixa))) = resultado {
                            shell.selected_track = Some(id);
                            shell.detail_tracks = rows_of(&tracks);
                            shell.detail_album_id = Some(album_ref.id.0);
                            shell.detail_id = Some(format!("album-{}", album_ref.id.0));
                            if let Some(a) = &album {
                                shell.album_video_covers.insert(
                                    a.id.0,
                                    a.video_cover.clone().filter(|u| !u.is_empty()),
                                );
                            }
                            shell.detail_video_cover =
                                album.as_ref().and_then(|a| a.video_cover.clone());
                            let cover = album
                                .as_ref()
                                .and_then(|a| a.cover.as_ref())
                                .map(|img| img.url(640, 640))
                                .or_else(|| album_ref.cover.as_ref().map(|img| img.url(640, 640)));
                            shell.view = View::Detail {
                                title: album_ref.title.clone(),
                                subtitle: album
                                    .as_ref()
                                    .map(|a| {
                                        a.artists
                                            .iter()
                                            .map(|x| x.name.clone())
                                            .collect::<Vec<_>>()
                                            .join(", ")
                                    })
                                    .filter(|x| !x.is_empty())
                                    .unwrap_or(artista_faixa),
                                image: cover,
                                tipo: fake::CardTipo::Album,
                            };
                            shell.detail_album_meta = album;
                            shell.refresh_cover_loop(cx);
                        }
                        cx.notify();
                    });
                })
                .detach();
            }
            return;
        }
        if let Some(uuid) = card.id.strip_prefix("mix-") {
            let uuid = uuid.to_string();
            self.detail_loading = true;
            let load = crate::runtime::spawn(async move {
                api.mix_items(&talune_model::MixId(uuid), 0, 100).await
            });
            cx.spawn(async move |this, cx| {
                let resultado = load.await;
                let _ = this.update(cx, |shell, cx| {
                    shell.detail_loading = false;
                    if let Ok(Ok(page)) = resultado {
                        shell.detail_tracks = rows_of(&page.items);
                    }
                    cx.notify();
                });
            })
            .detach();
            return;
        }
        if let Some(uuid) = card.id.strip_prefix("playlist-") {
            let uuid = uuid.to_string();
            self.detail_loading = true;
            let load = crate::runtime::spawn(async move {
                api.playlist_items(&talune_model::PlaylistId(uuid), 0, 100)
                    .await
            });
            cx.spawn(async move |this, cx| {
                let resultado = load.await;
                let _ = this.update(cx, |shell, cx| {
                    shell.detail_loading = false;
                    if let Ok(Ok(page)) = resultado {
                        shell.detail_tracks = rows_of(&page.items);
                    }
                    cx.notify();
                });
            })
            .detach();
            return;
        }
        if let Some(id) = card
            .id
            .strip_prefix("artist-")
            .and_then(|n| n.parse::<u64>().ok())
        {
            self.detail_loading = true;
            let load = crate::runtime::spawn(async move {
                let faixas = api
                    .artist_top_tracks(talune_model::ArtistId(id), 0, 50)
                    .await;
                let albuns = api
                    .artist_albums(
                        talune_model::ArtistId(id),
                        talune_model::ReleaseFilter::Albums,
                        0,
                        20,
                    )
                    .await;
                let eps = api
                    .artist_albums(
                        talune_model::ArtistId(id),
                        talune_model::ReleaseFilter::EpSingles,
                        0,
                        20,
                    )
                    .await;
                let comps = api
                    .artist_albums(
                        talune_model::ArtistId(id),
                        talune_model::ReleaseFilter::Compilations,
                        0,
                        20,
                    )
                    .await;
                let bio = api.artist_bio(talune_model::ArtistId(id)).await;
                let seguidores = api.artist_followers(talune_model::ArtistId(id)).await;
                let pagina = api.artist_page(talune_model::ArtistId(id)).await;
                (faixas, albuns, eps, comps, bio, seguidores, pagina)
            });
            cx.spawn(async move |this, cx| {
                let resultado = load.await;
                let _ = this.update(cx, |shell, cx| {
                    shell.detail_loading = false;
                    if let Ok((faixas, albuns, eps, comps, bio, seguidores, pagina)) = resultado {
                        if let Ok(page) = faixas {
                            shell.detail_tracks = rows_of(&page.items);
                        }
                        let anos = |itens: &[talune_model::Album]| {
                            itens
                                .iter()
                                .filter_map(|a| {
                                    let ano = a.release_date.as_deref()?.get(..4)?.parse().ok()?;
                                    Some((a.id.0, ano))
                                })
                                .collect::<Vec<(u64, u16)>>()
                        };
                        let mut cards_albuns = Vec::new();
                        let mut cards_eps = Vec::new();
                        let mut cards_comps = Vec::new();
                        if let Ok(page) = albuns {
                            cards_albuns = page.items.iter().map(card_of_album).collect();
                            shell.detail_album_years = anos(&page.items).into_iter().collect();
                            shell.detail_latest_meta = match page.items.first().and_then(|a| {
                                a.release_date
                                    .as_deref()
                                    .and_then(|d| formatar_data_lancamento(d, &shell.strings))
                            }) {
                                Some(data) => {
                                    Some(format!("{data} · {}", shell.strings.type_album))
                                }
                                None => None,
                            };
                        }
                        if let Ok(page) = eps {
                            cards_eps = page.items.iter().map(card_of_album).collect();
                            shell.detail_album_years.extend(anos(&page.items));
                        }
                        if let Ok(page) = comps {
                            cards_comps = page.items.iter().map(card_of_album).collect();
                            shell.detail_album_years.extend(anos(&page.items));
                        }
                        shell.detail_disco = secoes_discografia(
                            cards_albuns,
                            cards_eps,
                            cards_comps,
                            &shell.strings,
                        );
                        if let Ok(bio) = bio {
                            shell.detail_bio = bio.unwrap_or_default();
                        }
                        if let Ok(seguidores) = seguidores {
                            shell.detail_followers = seguidores;
                        }
                        if let Ok(shelves) = pagina {
                            shell.detail_similar = fake::rails_from_shelves(shelves)
                                .into_iter()
                                .flat_map(|rail| rail.cards)
                                .filter(|c| c.tipo == fake::CardTipo::Artist)
                                .collect();
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
            return;
        }
        let Some(id) = card
            .id
            .strip_prefix("album-")
            .and_then(|n| n.parse::<u64>().ok())
        else {
            return;
        };
        self.detail_loading = true;
        let load = crate::runtime::spawn(async move {
            let tracks = api.album_tracks(talune_model::AlbumId(id), 0, 100).await;
            let album = api.album(talune_model::AlbumId(id)).await;
            (tracks, album)
        });
        cx.spawn(async move |this, cx| {
            let resultado = load.await;
            let _ = this.update(cx, |shell, cx| {
                shell.detail_loading = false;
                if let Ok((Ok(page), album)) = resultado {
                    shell.detail_tracks = rows_of(&page.items);
                    if let Ok(album) = album {
                        shell.detail_album_id = Some(album.id.0);
                        shell.detail_album_meta = Some(album.clone());
                        shell.album_video_covers.insert(
                            album.id.0,
                            album.video_cover.clone().filter(|u| !u.is_empty()),
                        );
                        shell.detail_video_cover = album.video_cover;
                    }
                }
                shell.refresh_cover_loop(cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn page_title(&self, text: &str) -> impl IntoElement {
        div()
            .text_size(px(24.0))
            .font_weight(gpui_kit::FontWeight::BOLD)
            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
            .child(text.to_string())
    }

    /// O cabeçalho de um módulo do Explorar: o título e, com `more`, o
    /// "Ver tudo" que abre a subpágina.
    fn modulo_cabecalho(
        &self,
        id: String,
        shelf: &talune_model::Shelf,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let titulo = shelf.title.clone().unwrap_or_default();
        let cabecalho = h_flex()
            .id(id.clone())
            .w_full()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_size(px(20.0))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                    .child(titulo.clone()),
            );
        match shelf.more.clone() {
            Some(caminho) => cabecalho.child(
                div()
                    .id(format!("{id}-all"))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.go_to(
                            View::ShelfPage {
                                title: titulo.clone(),
                                path: caminho.clone(),
                            },
                            cx,
                        );
                    }))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                            .child(self.strings.view_all),
                    ),
            ),
            None => cabecalho,
        }
    }

    /// Um módulo de pílulas: a fileira rolada de lado com as setas que a
    /// paginam em 80% da largura à vista. A seta desliga sem para onde
    /// rolar, em vez de sumir.
    fn pill_module(
        &self,
        indice: usize,
        shelf: &talune_model::Shelf,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let handle = self
            .rail_scrolls
            .borrow_mut()
            .entry(format!("explore-pills-{indice}"))
            .or_default()
            .clone();
        let mut fileira = h_flex()
            .id(format!("explore-pills-{indice}"))
            .w_full()
            .gap(px(space::PAGE))
            .overflow_x_scroll()
            .track_scroll(&handle);
        for (at, (titulo, caminho, _)) in links_da_shelf(shelf).enumerate() {
            let titulo_pagina = titulo.to_string();
            let caminho_pagina = caminho.to_string();
            fileira = fileira.child(
                div()
                    .id(format!("explore-pill-{indice}-{at}"))
                    .flex_shrink_0()
                    .h(px(size::EXPLORE_CHIP))
                    .px(px(space::PAGE))
                    .flex()
                    .items_center()
                    .rounded(px(size::RADIUS_PILL))
                    .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                    .cursor_pointer()
                    .hover(|st| st.bg(gpui_kit::rgba(color::SURFACE_OVERLAY)))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .child(titulo.to_string()),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.go_to(
                            View::ShelfPage {
                                title: titulo_pagina.clone(),
                                path: caminho_pagina.clone(),
                            },
                            cx,
                        );
                    })),
            );
        }
        let deslocamento = handle.offset().x.as_f32();
        let maximo = handle.max_offset().x.as_f32();
        let mut botoes = h_flex().items_center().gap(px(space::XXS));
        for (sufixo, volta, habilitado, icone) in [
            ("prev", true, deslocamento < -0.5, "bx-chevron-left"),
            (
                "next",
                false,
                deslocamento > -maximo + 0.5,
                "bx-chevron-right",
            ),
        ] {
            let handle = handle.clone();
            let mut botao = div()
                .id(format!("explore-pills-{indice}-{sufixo}"))
                .w(px(36.0))
                .h(px(36.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(size::RADIUS_PILL))
                .child(icon(
                    icone,
                    if habilitado {
                        color::TEXT_SECONDARY
                    } else {
                        color::TEXT_MUTED
                    },
                ));
            if habilitado {
                botao = botao
                    .cursor_pointer()
                    .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                    .on_click(cx.listener(move |_this, _, _, cx| {
                        let largura = f32::from(handle.bounds().size.width);
                        let passo = (largura * 0.8).max(200.0);
                        let atual = handle.offset().x.as_f32();
                        let fim = handle.max_offset().x.as_f32();
                        let alvo = if volta { atual + passo } else { atual - passo };
                        handle.set_offset(gpui_kit::point(px(alvo.clamp(-fim, 0.0)), px(0.0)));
                        cx.notify();
                    }));
            }
            botoes = botoes.child(botao);
        }
        let mut linha = h_flex().w_full().items_center().justify_between();
        if shelf.title.is_some() || shelf.more.is_some() {
            linha = linha.child(self.modulo_cabecalho(
                format!("explore-pills-header-{indice}"),
                shelf,
                cx,
            ));
        } else {
            linha = linha.child(div());
        }
        v_flex()
            .w_full()
            .gap(px(space::LG))
            .child(linha.child(botoes))
            .child(fileira)
    }

    /// Um módulo de links com ícone: três colunas.
    fn link_module(
        &self,
        indice: usize,
        shelf: &talune_model::Shelf,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut celulas = h_flex().w_full().flex_wrap();
        for (at, (titulo, caminho, nomeado)) in links_da_shelf(shelf).enumerate() {
            let icone_nome = link_icon(titulo, caminho, nomeado);
            let titulo_pagina = titulo.to_string();
            let caminho_pagina = caminho.to_string();
            celulas = celulas.child(
                div()
                    .w(relative(1.0 / 3.0))
                    .h(px(size::TRACK_ROW))
                    .flex()
                    .items_center()
                    .child(
                        h_flex()
                            .id(format!("explore-link-{indice}-{at}"))
                            .h(px(36.0))
                            .px(px(space::MD))
                            .gap(px(space::MD))
                            .items_center()
                            .rounded(px(size::RADIUS_MD))
                            .cursor_pointer()
                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                            .hover(|st| st.bg(gpui_kit::rgba(color::SURFACE_RAISED)))
                            .child(icon(icone_nome, color::TEXT_PRIMARY))
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .child(titulo.to_string()),
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.go_to(
                                    View::ShelfPage {
                                        title: titulo_pagina.clone(),
                                        path: caminho_pagina.clone(),
                                    },
                                    cx,
                                );
                            })),
                    ),
            );
        }
        let mut modulo = v_flex().w_full().gap(px(space::LG));
        if shelf.title.is_some() || shelf.more.is_some() {
            modulo = modulo.child(self.modulo_cabecalho(
                format!("explore-links-header-{indice}"),
                shelf,
                cx,
            ));
        }
        modulo.child(celulas)
    }

    /// A fileira rolada de cartões de um módulo do Explorar (os leiautes
    /// que não são pílulas nem links).
    fn trilho_cartoes(
        &self,
        indice: usize,
        trilho: &fake::Rail,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let handle = self
            .rail_scrolls
            .borrow_mut()
            .entry(format!("explore-cards-{indice}"))
            .or_default()
            .clone();
        let mut cartoes = h_flex()
            .id(format!("explore-cards-{indice}"))
            .gap(px(space::MD))
            .overflow_x_scroll()
            .track_scroll(&handle);
        for cartao in &trilho.cards {
            let alvo_cartao = alvo_do_card(cartao);
            cartoes = cartoes.child(
                div()
                    .id(format!("explore-card-{indice}-{}", cartao.id))
                    .flex_shrink_0()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                            if let Some(alvo) = alvo_cartao.clone() {
                                this.open_context_menu(
                                    alvo,
                                    event.position.x.as_f32(),
                                    event.position.y.as_f32(),
                                    cx,
                                );
                            }
                        }),
                    )
                    .on_click(cx.listener({
                        let cartao = cartao.clone();
                        move |this, _, _, cx| {
                            this.open_detail(&cartao, cx);
                            cx.notify();
                        }
                    }))
                    .child(crate::ui::cartao(
                        cartao,
                        &format!("explore-cartao-{indice}-{}", cartao.id),
                        cx,
                    )),
            );
        }
        cartoes
    }

    /// Os módulos de uma página do Explorar: pílulas, links ou o trilho de
    /// cartões — cada `more` abre a subpágina no cabeçalho.
    fn shelf_modules(
        &self,
        shelves: &[talune_model::Shelf],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut conteudo = v_flex().w_full().gap(px(space::GAP));
        for (indice, shelf) in shelves.iter().enumerate() {
            match shelf.layout {
                talune_model::ShelfLayout::Pills => {
                    if links_da_shelf(shelf).next().is_none() {
                        continue;
                    }
                    conteudo = conteudo.child(self.pill_module(indice, shelf, cx));
                }
                talune_model::ShelfLayout::Links => {
                    if links_da_shelf(shelf).next().is_none() {
                        continue;
                    }
                    conteudo = conteudo.child(self.link_module(indice, shelf, cx));
                }
                _ => {
                    let trilhos = fake::rails_from_shelves(vec![shelf.clone()]);
                    if trilhos.is_empty() {
                        continue;
                    }
                    let mut modulo = v_flex().w_full().gap(px(space::LG));
                    if shelf.title.is_some() || shelf.more.is_some() {
                        modulo = modulo.child(self.modulo_cabecalho(
                            format!("explore-cards-header-{indice}"),
                            shelf,
                            cx,
                        ));
                    }
                    conteudo =
                        conteudo.child(modulo.child(self.trilho_cartoes(indice, &trilhos[0], cx)));
                }
            }
        }
        conteudo
    }

    /// A tentativa de novo da página do Explorar quando a rede falha.
    fn explore_retry(
        &self,
        id: String,
        caminho: Option<String>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id(id)
            .px(px(space::LG))
            .py(px(space::XS))
            .rounded(px(size::RADIUS_MD))
            .border_1()
            .border_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| match caminho.clone() {
                Some(caminho) => this.carregar_shelf_page(caminho, cx),
                None => this.carregar_explore(cx),
            }))
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                    .child(self.strings.search_retry),
            )
    }

    fn explore(&self, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(falha) = self.explore_failed.clone() {
            return v_flex()
                .w_full()
                .gap(px(space::LG))
                .child(self.page_title(self.strings.explore))
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                        .child(falha),
                )
                .child(self.explore_retry("explore-retry".to_string(), None, cx))
                .into_any_element();
        }
        if self.explore_shelves.is_empty() {
            if self.api.is_none() {
                // Sem conta: nada vai carregar; mostra o vazio.
                return v_flex()
                    .w_full()
                    .gap(px(space::LG))
                    .child(self.page_title(self.strings.explore))
                    .child(
                        div()
                            .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                            .child(self.strings.explore_empty),
                    )
                    .into_any_element();
            }
            let mut esqueleto = v_flex().w_full().gap(px(space::SM));
            for _ in 0..4 {
                esqueleto = esqueleto.child(skeleton_block(220.0, size::LIST_ROW_MOBILE));
            }
            return v_flex()
                .w_full()
                .gap(px(space::LG))
                .child(self.page_title(self.strings.explore))
                .child(esqueleto)
                .into_any_element();
        }
        v_flex()
            .w_full()
            .gap(px(space::GAP))
            .child(self.page_title(self.strings.explore))
            .child(self.shelf_modules(&self.explore_shelves, cx))
            .into_any_element()
    }

    /// Uma subpágina do Explorar (gênero, humor, década): os módulos do
    /// caminho que o `PageLink` ou o `more` trouxe.
    fn shelf_page(&self, titulo: &str, caminho: &str, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(falha) = self.shelf_page_failed.clone() {
            return v_flex()
                .w_full()
                .gap(px(space::LG))
                .child(self.page_title(titulo))
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                        .child(falha),
                )
                .child(self.explore_retry(
                    "shelf-page-retry".to_string(),
                    Some(caminho.to_string()),
                    cx,
                ))
                .into_any_element();
        }
        if self.shelf_page_shelves.is_empty() {
            if self.api.is_none() {
                // Sem conta: nada vai carregar; mostra o vazio.
                return v_flex()
                    .w_full()
                    .gap(px(space::LG))
                    .child(self.page_title(titulo))
                    .child(
                        div()
                            .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                            .child(self.strings.explore_empty),
                    )
                    .into_any_element();
            }
            let mut esqueleto = v_flex().w_full().gap(px(space::SM));
            for _ in 0..4 {
                esqueleto = esqueleto.child(skeleton_block(220.0, size::LIST_ROW_MOBILE));
            }
            return v_flex()
                .w_full()
                .gap(px(space::LG))
                .child(self.page_title(titulo))
                .child(esqueleto)
                .into_any_element();
        }
        v_flex()
            .w_full()
            .gap(px(space::GAP))
            .child(self.page_title(titulo))
            .child(self.shelf_modules(&self.shelf_page_shelves, cx))
            .into_any_element()
    }

    fn carregar_feed(&mut self, cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else {
            return;
        };
        self.feed_failed = None;
        let load = crate::runtime::spawn(async move { api.feed().await });
        cx.spawn(async move |this, cx| {
            let resultado = load.await;
            let _ = this.update(cx, |shell, cx| {
                match resultado {
                    Ok(Ok(feed)) => {
                        shell.feed_data = Some(feed);
                        shell.feed_failed = None;
                    }
                    Ok(Err(error)) => {
                        log::warn!("feed TIDAL falhou: {error}");
                        shell.feed_failed =
                            Some(format!("{} ({error}).", shell.strings.feed_failed));
                    }
                    Err(error) => {
                        log::warn!("feed TIDAL falhou: {error}");
                        shell.feed_failed =
                            Some(format!("{} ({error}).", shell.strings.feed_failed));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// As prateleiras do Explorar (`pages/explore`): pílulas, links e
    /// trilhos de cartões.
    fn carregar_explore(&mut self, cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else {
            return;
        };
        api.set_locale(self.settings.locale.api_tag());
        self.explore_failed = None;
        let load = crate::runtime::spawn(async move { api.page_shelves("pages/explore").await });
        cx.spawn(async move |this, cx| {
            let resultado = load.await;
            let _ = this.update(cx, |shell, cx| {
                match resultado {
                    Ok(Ok(shelves)) => {
                        shell.explore_shelves = shelves;
                        shell.explore_failed = None;
                    }
                    Ok(Err(error)) => {
                        log::warn!("explore TIDAL falhou: {error}");
                        shell.explore_failed =
                            Some(format!("{} ({error}).", shell.strings.explore_failed));
                    }
                    Err(error) => {
                        log::warn!("explore TIDAL falhou: {error}");
                        shell.explore_failed =
                            Some(format!("{} ({error}).", shell.strings.explore_failed));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// As prateleiras de uma subpágina do Explorar (gênero, humor, década),
    /// pelo caminho que o `PageLink` ou o `more` traz.
    fn carregar_shelf_page(&mut self, path: String, cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else {
            return;
        };
        api.set_locale(self.settings.locale.api_tag());
        self.shelf_page_shelves = Vec::new();
        self.shelf_page_failed = None;
        let load = crate::runtime::spawn(async move { api.page_shelves(&path).await });
        cx.spawn(async move |this, cx| {
            let resultado = load.await;
            let _ = this.update(cx, |shell, cx| {
                match resultado {
                    Ok(Ok(shelves)) => {
                        shell.shelf_page_shelves = shelves;
                        shell.shelf_page_failed = None;
                    }
                    Ok(Err(error)) => {
                        log::warn!("página do explorar falhou: {error}");
                        shell.shelf_page_failed =
                            Some(format!("{} ({error}).", shell.strings.explore_failed));
                    }
                    Err(error) => {
                        log::warn!("página do explorar falhou: {error}");
                        shell.shelf_page_failed =
                            Some(format!("{} ({error}).", shell.strings.explore_failed));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// O cartão que abre o detalhe da linha do feed: álbum (`album-{id}`)
    /// ou mix (`mix-{id}`) — os dois prefixos que `open_detail` resolve.
    pub(crate) fn cartao_de_feed(item: &talune_model::FeedItem) -> fake::Card {
        match item {
            talune_model::FeedItem::Release { album, .. } => card_of_album(album),
            talune_model::FeedItem::Mix(mix) => card_of_mix(mix),
        }
    }

    /// Uma linha do feed (64px, capa 48): ponto de não visto, selo E e
    /// clique que abre o detalhe do álbum ou do mix.
    fn feed_row(
        &self,
        indice: usize,
        entrada: &talune_model::FeedEntry,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let cartao = Self::cartao_de_feed(&entrada.item);
        let (titulo, subtitulo, capa, explicito) = match &entrada.item {
            talune_model::FeedItem::Release { album, .. } => {
                let artistas = album
                    .artists
                    .iter()
                    .map(|a| a.name.clone())
                    .collect::<Vec<_>>()
                    .join(", ");
                (
                    album.title.clone(),
                    artistas,
                    album.cover.as_ref().map(|img| img.url(640, 640)),
                    album.explicit,
                )
            }
            talune_model::FeedItem::Mix(mix) => (
                mix.title.clone(),
                mix.subtitle.clone().unwrap_or_default(),
                mix.image_url.clone(),
                false,
            ),
        };
        let id = format!("feed-row-{indice}");
        let capa = match capa {
            Some(url) => img(url)
                .size(px(size::TRACK_ROW))
                .object_fit(ObjectFit::Cover)
                .rounded(px(size::RADIUS_SM))
                .into_any_element(),
            None => div()
                .size(px(size::TRACK_ROW))
                .rounded(px(size::RADIUS_SM))
                .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                .into_any_element(),
        };
        div()
            .id(id.clone())
            .relative()
            .w_full()
            .h(px(size::LIST_ROW_MOBILE))
            .flex()
            .items_center()
            .gap(px(space::SM))
            .px(px(space::SM))
            .rounded(px(size::RADIUS_MD))
            .cursor_pointer()
            .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
            .on_click(cx.listener({
                move |this, _, _, cx| {
                    this.open_detail(&cartao, cx);
                    cx.notify();
                }
            }))
            .child(
                div()
                    .relative()
                    .size(px(size::TRACK_ROW))
                    .flex_shrink_0()
                    .child(capa)
                    .when(!entrada.seen, |d| {
                        d.child(
                            div()
                                .id(format!("{id}-unseen"))
                                .absolute()
                                .top(px(0.0))
                                .left(px(0.0))
                                .size(px(space::SM))
                                .rounded(px(size::RADIUS_PILL))
                                .bg(gpui_kit::rgba(crate::theme::accent_or_brand(cx))),
                        )
                    }),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(
                        h_flex()
                            .w_full()
                            .gap(px(space::SM))
                            .items_center()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(14.0))
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                    .child(titulo),
                            )
                            .when(explicito, |d| {
                                d.child(
                                    div()
                                        .flex_shrink_0()
                                        .px(px(4.0))
                                        .rounded(px(3.0))
                                        .border_1()
                                        .border_color(gpui_kit::rgba(color::BORDER))
                                        .text_size(px(9.0))
                                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                        .child("E"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .w_full()
                            .truncate()
                            .text_size(px(12.0))
                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                            .child(subtitulo),
                    ),
            )
    }

    fn titulo_grupo_feed(&self, grupo: usize) -> &'static str {
        match grupo {
            0 => self.strings.feed_this_week,
            1 => self.strings.feed_last_week,
            2 => self.strings.feed_this_month,
            _ => self.strings.feed_older,
        }
    }

    fn feed(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(feed) = self.feed_data.as_ref() else {
            if let Some(falha) = self.feed_failed.clone() {
                return v_flex()
                    .w_full()
                    .gap(px(space::LG))
                    .child(self.page_title(self.strings.feed))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                            .child(falha),
                    )
                    .child(
                        div()
                            .id("feed-retry")
                            .px(px(space::LG))
                            .py(px(space::XS))
                            .rounded(px(size::RADIUS_MD))
                            .border_1()
                            .border_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.carregar_feed(cx);
                            }))
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                                    .child(self.strings.search_retry),
                            ),
                    )
                    .into_any_element();
            }
            if self.api.is_none() {
                // Sem conta: nada vai carregar; mostra o vazio.
                return v_flex()
                    .w_full()
                    .gap(px(space::LG))
                    .child(self.page_title(self.strings.feed))
                    .child(
                        div()
                            .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                            .child(self.strings.feed_empty),
                    )
                    .into_any_element();
            }
            let mut esqueleto = v_flex().w_full().gap(px(space::SM));
            for _ in 0..8 {
                esqueleto = esqueleto.child(skeleton_block(220.0, size::LIST_ROW_MOBILE));
            }
            return v_flex()
                .w_full()
                .gap(px(space::LG))
                .child(self.page_title(self.strings.feed))
                .child(esqueleto)
                .into_any_element();
        };
        if feed.entries.is_empty() {
            return v_flex()
                .w_full()
                .gap(px(space::LG))
                .child(self.page_title(self.strings.feed))
                .child(
                    div()
                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                        .child(self.strings.feed_empty),
                )
                .into_any_element();
        }
        let zona = jiff::tz::TimeZone::system();
        let hoje = jiff::Timestamp::now()
            .to_zoned_datetime(zona.clone())
            .date();
        // O Feed vem do mais novo ao mais velho (`talune_model::Feed`):
        // cada grupo abre um cabeçalho na primeira linha que cai nele.
        let mut coluna = v_flex().w_full();
        let mut mostrado: Option<usize> = None;
        for (indice, entrada) in feed.entries.iter().enumerate() {
            let grupo = feed_group_of(&entrada.date, hoje, zona.clone());
            if mostrado != Some(grupo) {
                coluna = coluna.child(
                    div()
                        .id(format!("feed-group-{grupo}"))
                        .mt(if mostrado.is_some() {
                            px(size::SECTION_GAP)
                        } else {
                            px(0.0)
                        })
                        .mb(px(10.0))
                        .text_size(px(16.0))
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                        .child(self.titulo_grupo_feed(grupo)),
                );
                mostrado = Some(grupo);
            }
            coluna = coluna.child(self.feed_row(indice, entrada, cx));
        }
        v_flex()
            .w_full()
            .gap(px(space::XL))
            .child(self.page_title(self.strings.feed))
            .child(coluna)
            .into_any_element()
    }

    fn load_collection(&mut self, cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else {
            return;
        };
        if self.collection_kind.is_empty() {
            return;
        }
        let kind = self.collection_kind;
        self.collection_loading = true;
        self.collection_cards = Vec::new();
        self.collection_releases = Vec::new();
        self.collection_tracks = Vec::new();
        let load = crate::runtime::spawn(async move {
            match kind {
                "albuns" => api.favorite_albums(0, 100).await.map(|p| {
                    ColecaoDados::Cards(
                        p.items
                            .iter()
                            .map(|a| (card_of_album(a), a.release_date.clone()))
                            .collect(),
                    )
                }),
                "artistas" => api.favorite_artists(0, 100).await.map(|p| {
                    ColecaoDados::Cards(p.items.iter().map(|a| (card_of_artist(a), None)).collect())
                }),
                "faixas" => api
                    .favorite_tracks_all()
                    .await
                    .map(|items| ColecaoDados::Faixas(rows_of(&items))),
                "recentes" => api.favorite_albums(0, 100).await.map(|p| {
                    ColecaoDados::Cards(
                        cards_de_adicoes_recentes(&p)
                            .into_iter()
                            .map(|c| (c, None))
                            .collect(),
                    )
                }),
                _ => Ok(ColecaoDados::Cards(Vec::new())),
            }
        });
        cx.spawn(async move |this, cx| {
            let resultado = load.await;
            let _ = this.update(cx, |shell, cx| {
                shell.collection_loading = false;
                if let Ok(Ok(dados)) = resultado {
                    match dados {
                        ColecaoDados::Cards(pares) => {
                            let (cards, releases): (Vec<fake::Card>, Vec<Option<String>>) =
                                pares.into_iter().unzip();
                            shell.collection_cards = cards;
                            shell.collection_releases = releases;
                        }
                        ColecaoDados::Faixas(faixas) => {
                            shell.collection_tracks = faixas;
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn collection(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let titulo = match self.collection_kind {
            "recentes" => self.strings.recent_additions,
            "artistas" => self.strings.artists,
            "albuns" => self.strings.albums,
            "faixas" => self.strings.tracks,
            _ => self.strings.collection,
        };
        let mut content = v_flex()
            .w_full()
            .gap(px(24.0))
            .child(self.page_title(titulo));
        if self.collection_kind.is_empty() {
            if let Some(stats) = &self.library_stats {
                content = content.child(
                    div()
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                        .child(stats.clone()),
                );
            }
            let contagens = self.contagens.clone();
            let mut lista = v_flex().w_full().gap(px(2.0));
            for (kind, rotulo, icone, contagem) in [
                (
                    "recentes",
                    self.strings.recent_additions,
                    "bx-history",
                    contagens.as_ref().map(|c| c.history.clone()),
                ),
                (
                    "artistas",
                    self.strings.artists,
                    "bx-microphone-alt-2",
                    contagens.as_ref().map(|c| c.artists.clone()),
                ),
                (
                    "albuns",
                    self.strings.albums,
                    "bx-album-covers",
                    contagens.as_ref().map(|c| c.albums.clone()),
                ),
                (
                    "faixas",
                    self.strings.tracks,
                    "bx-music",
                    contagens.as_ref().map(|c| c.tracks.clone()),
                ),
            ] {
                lista = lista.child(
                    div()
                        .id(format!("lib-hub-{kind}"))
                        .cursor_pointer()
                        .rounded(px(size::RADIUS_MD))
                        .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                        .on_click(cx.listener({
                            move |this, _, _, cx| {
                                this.collection_kind = kind;
                                this.go_to(View::Collection, cx);
                                this.load_collection(cx);
                                cx.notify();
                            }
                        }))
                        .child(
                            h_flex()
                                .w_full()
                                .h(px(size::TRACK_ROW))
                                .items_center()
                                .gap(px(12.0))
                                .px(px(8.0))
                                .child(icon(icone, color::TEXT_SECONDARY))
                                .child(
                                    div()
                                        .flex_1()
                                        .text_size(px(14.0))
                                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                        .child(rotulo),
                                )
                                .when(contagem.is_some(), |d| {
                                    d.child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                            .child(contagem.unwrap_or_default()),
                                    )
                                })
                                .child(icon("bx-chevron-right", color::TEXT_MUTED)),
                        ),
                );
            }
            return content.child(lista).into_any_element();
        }
        let kind = self.collection_kind;
        let opcoes = ordenacoes_da_especie(kind, &self.strings);
        let selecionado = sort_idx_for(kind, self.collection_sort);
        let acao_ordem: AcaoIndice = Arc::new(
            move |this: &mut Shell, cx: &mut Context<Shell>, idx: usize| {
                this.collection_sort = sort_id_for(kind, idx);
                cx.notify();
            },
        );
        content = content.child(self.settings_segmented(
            "lib-sort",
            &opcoes,
            selecionado,
            cx,
            acao_ordem,
        ));
        if self.collection_loading
            && self.collection_cards.is_empty()
            && self.collection_tracks.is_empty()
        {
            let mut grade = h_flex().w_full().flex_wrap().gap(px(12.0));
            for _ in 0..12 {
                grade = grade.child(skeleton_block(160.0, 160.0));
            }
            return content.child(grade).into_any_element();
        }
        if kind == "faixas" {
            let itens = faixas_da_colecao(
                &self.collection_tracks,
                self.settings.filter_explicit,
                self.collection_sort,
            );
            if itens.is_empty() {
                return content.child(self.not_found()).into_any_element();
            }
            let para_tocar = itens.clone();
            let para_embaralhar = itens.clone();
            content = content.child(
                h_flex()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id("lib-play")
                            .px(px(16.0))
                            .py(px(8.0))
                            .rounded(px(size::RADIUS_MD))
                            .cursor_pointer()
                            .bg(gpui_kit::rgba(color::TEXT_PRIMARY))
                            .text_color(gpui_kit::rgba(color::BACKGROUND))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.play_context(
                                    para_tocar.clone(),
                                    talune_engine::Start::Beginning,
                                    "talune://library/faixas".into(),
                                    None,
                                    cx,
                                );
                            }))
                            .child(self.strings.play_label),
                    )
                    .child(
                        div()
                            .id("lib-shuffle")
                            .px(px(16.0))
                            .py(px(8.0))
                            .rounded(px(size::RADIUS_MD))
                            .border_1()
                            .border_color(gpui_kit::rgba(color::BORDER))
                            .cursor_pointer()
                            .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.shuffle = true;
                                if this.ensure_engine(cx)
                                    && let Some(handle) = &this.engine
                                {
                                    handle.send(talune_engine::Command::Shuffle(true));
                                }
                                this.play_context(
                                    para_embaralhar.clone(),
                                    talune_engine::Start::Beginning,
                                    "talune://library/faixas".into(),
                                    None,
                                    cx,
                                );
                            }))
                            .child(self.strings.shuffle_label),
                    ),
            );
            let mut rows = v_flex().w_full().gap(px(2.0));
            for (i, track) in itens.iter().enumerate() {
                let tocando = self
                    .current_track
                    .as_ref()
                    .is_some_and(|c| c.id == track.id);
                let selecionada = self.selected_track == Some(track.id);
                let lista = itens.clone();
                let direita = itens.clone();
                let capa_faixa = track.album_cover.clone();
                rows = rows.child(
                    div()
                        .id(format!("lib-track-{i}"))
                        .cursor_pointer()
                        .on_click(cx.listener({
                            let lista_clique = lista.clone();
                            let id_clique = track.id;
                            move |this, _, _, cx| {
                                if this.selected_track != Some(id_clique) {
                                    this.selected_track = Some(id_clique);
                                    cx.notify();
                                    return;
                                }
                                this.play_context(
                                    lista_clique.clone(),
                                    talune_engine::Start::Index(i),
                                    "talune://library/faixas".into(),
                                    capa_faixa.clone(),
                                    cx,
                                );
                            }
                        }))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener({
                                let lista_direita = direita.clone();
                                move |this, event: &MouseDownEvent, _, cx| {
                                    if let Some(dt) = lista_direita.get(i).cloned() {
                                        this.open_context_menu(
                                            MenuAlvo::Track(dt),
                                            event.position.x.as_f32(),
                                            event.position.y.as_f32(),
                                            cx,
                                        );
                                    }
                                }
                            }),
                        )
                        .child(crate::ui::linha_faixa(
                            i,
                            &track.title,
                            Some(&track.artist),
                            true,
                            track.album_cover.as_deref(),
                            &fmt_mmss(f64::from(track.duration_secs)),
                            tocando,
                            selecionada,
                            self.liked_tracks.contains(&track.id),
                            track.id,
                            cx,
                        )),
                );
            }
            return content.child(rows).into_any_element();
        }
        let mut pares: Vec<(usize, &fake::Card)> = self
            .collection_cards
            .iter()
            .enumerate()
            .filter(|(_, c)| !self.settings.filter_explicit || !c.explicito)
            .collect();
        match self.collection_sort {
            "alphabetical" => pares.sort_by_key(|a| a.1.title.to_lowercase()),
            "artist" => pares.sort_by(|a, b| {
                a.1.subtitle
                    .to_lowercase()
                    .cmp(&b.1.subtitle.to_lowercase())
            }),
            "release" => pares.sort_by(|a, b| {
                let ra = self
                    .collection_releases
                    .get(a.0)
                    .cloned()
                    .flatten()
                    .unwrap_or_default();
                let rb = self
                    .collection_releases
                    .get(b.0)
                    .cloned()
                    .flatten()
                    .unwrap_or_default();
                rb.cmp(&ra)
            }),
            _ => {}
        }
        let cards: Vec<fake::Card> = pares.into_iter().map(|(_, c)| c.clone()).collect();
        if cards.is_empty() {
            content.child(self.not_found()).into_any_element()
        } else {
            content
                .child(if kind == "albuns" || kind == "artistas" {
                    self.grid_owned(cards, cx).into_any_element()
                } else {
                    self.rails_owned(
                        vec![fake::Rail {
                            title: String::new(),
                            cards,
                        }],
                        cx,
                    )
                    .into_any_element()
                })
                .into_any_element()
        }
    }

    fn artist_top_tracks(
        &self,
        artist_title: &str,
        image: &Option<String>,
        artist_id: u64,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let titulo = self
            .strings
            .section_of
            .replace("{base}", self.strings.top_tracks_title)
            .replace("{artist}", artist_title);
        let total = self.section_tracks.len();
        let contexto = format!("talune://artist-{artist_id}-top");
        let mut content = v_flex().w_full().gap(px(16.0));
        content = content.child(
            h_flex()
                .items_center()
                .gap(px(16.0))
                .child(
                    div()
                        .w(px(64.0))
                        .h(px(64.0))
                        .flex_shrink_0()
                        .rounded(px(32.0))
                        .overflow_hidden()
                        .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                        .flex()
                        .items_center()
                        .justify_center()
                        .when_some(image.clone(), |d, url| {
                            d.child(
                                img(url)
                                    .size_full()
                                    .object_fit(ObjectFit::Cover)
                                    .rounded(px(32.0)),
                            )
                        })
                        .when(image.is_none(), |d| {
                            d.child(icon_sized("bx-music", color::TEXT_MUTED, 28.0))
                        }),
                )
                .child(
                    v_flex()
                        .min_w_0()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_size(px(24.0))
                                .font_weight(gpui_kit::FontWeight::BOLD)
                                .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                .overflow_hidden()
                                .child(titulo),
                        )
                        .child(
                            div()
                                .text_size(px(13.0))
                                .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                .child(format!(
                                    "{total} {}",
                                    if total == 1 {
                                        self.strings.tracks_one
                                    } else {
                                        self.strings.tracks_many
                                    }
                                )),
                        ),
                ),
        );
        // CabecalhoColunas: # | Título | Duração (como no detail)
        content = content.child(
            h_flex()
                .w_full()
                .h(px(32.0))
                .items_center()
                .gap(px(12.0))
                .px(px(8.0))
                .border_b_1()
                .border_color(gpui_kit::rgba(color::BORDER))
                .child(
                    div()
                        .w(px(32.0))
                        .text_size(px(12.0))
                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                        .child("#"),
                )
                .child(
                    div()
                        .flex_1()
                        .text_size(px(12.0))
                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                        .child(tracked_caps(self.strings.col_title)),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                        .child(tracked_caps(self.strings.col_duration)),
                ),
        );
        let mut rows = v_flex().w_full().gap(px(2.0));
        if self.section_tracks.is_empty() {
            if self.detail_loading {
                for _ in 0..8 {
                    rows = rows.child(
                        div()
                            .w_full()
                            .h(px(48.0))
                            .rounded(px(8.0))
                            .bg(gpui_kit::rgba(color::SURFACE_RAISED)),
                    );
                }
            } else {
                rows = rows.child(
                    div()
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                        .child(self.strings.tracks_empty),
                );
            }
        }
        for (i, track) in self.section_tracks.iter().enumerate() {
            let tocando = self
                .current_track
                .as_ref()
                .is_some_and(|c| c.id == track.id);
            let selecionada = self.selected_track == Some(track.id);
            let duracao = fmt_mmss(f64::from(track.duration_secs));
            let ctx_row = contexto.clone();
            rows = rows.child(
                div()
                    .id(format!("artist-top-track-{i}"))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener({
                            let indice = i;
                            move |this, event: &MouseDownEvent, _, cx| {
                                if let Some(dt) = this.section_tracks.get(indice).cloned() {
                                    this.open_context_menu(
                                        MenuAlvo::Track(dt),
                                        event.position.x.as_f32(),
                                        event.position.y.as_f32(),
                                        cx,
                                    );
                                }
                            }
                        }),
                    )
                    .on_click(cx.listener({
                        let indice = i;
                        move |this, _, _, cx| {
                            let id_escolhida = this.section_tracks.get(indice).map(|t| t.id);
                            if this.selected_track != id_escolhida {
                                this.selected_track = id_escolhida;
                                cx.notify();
                                return;
                            }
                            let faixas = this.section_tracks.clone();
                            this.play_context(
                                faixas,
                                talune_engine::Start::Index(indice),
                                ctx_row.clone(),
                                None,
                                cx,
                            );
                        }
                    }))
                    .child(crate::ui::linha_faixa(
                        i,
                        &track.title,
                        Some(&track.artist),
                        true,
                        track.album_cover.as_deref(),
                        &duracao,
                        tocando,
                        selecionada,
                        self.liked_tracks.contains(&track.id),
                        track.id,
                        cx,
                    )),
            );
        }
        content = content.child(rows);
        content
    }

    fn share_overlay(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (link, embed) = self.share_open.clone().unwrap_or_default();
        let link_copiar = link.clone();
        let embed_copiar = embed.clone();
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("share-backdrop")
                    .absolute()
                    .inset_0()
                    .bg(gpui_kit::rgba(0x000000B3))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.share_open = None;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .relative()
                    .w(px(440.0))
                    .rounded(px(12.0))
                    .border_1()
                    .border_color(gpui_kit::rgba(color::BORDER))
                    .bg(gpui_kit::rgba(color::SURFACE))
                    .p(px(20.0))
                    .child(
                        v_flex()
                            .w_full()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .text_size(px(16.0))
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                    .child(self.strings.share_label),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .text_size(px(12.0))
                                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                    .child(link.clone()),
                            )
                            .child(
                                h_flex()
                                    .w_full()
                                    .justify_end()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .id("share-copy-link")
                                            .px(px(14.0))
                                            .py(px(7.0))
                                            .rounded(px(size::RADIUS_MD))
                                            .cursor_pointer()
                                            .bg(gpui_kit::rgba(color::TEXT_PRIMARY))
                                            .text_color(gpui_kit::rgba(color::BACKGROUND))
                                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                            .text_size(px(13.0))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                cx.write_to_clipboard(ClipboardItem::new_string(
                                                    link_copiar.clone(),
                                                ));
                                                this.share_open = None;
                                                cx.notify();
                                            }))
                                            .child(self.strings.copy_link),
                                    )
                                    .child(
                                        div()
                                            .id("share-copy-embed")
                                            .px(px(14.0))
                                            .py(px(7.0))
                                            .rounded(px(size::RADIUS_MD))
                                            .border_1()
                                            .border_color(gpui_kit::rgba(color::BORDER))
                                            .cursor_pointer()
                                            .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                            .text_size(px(13.0))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                cx.write_to_clipboard(ClipboardItem::new_string(
                                                    embed_copiar.clone(),
                                                ));
                                                this.share_open = None;
                                                cx.notify();
                                            }))
                                            .child(self.strings.copy_embed),
                                    )
                                    .child(
                                        div()
                                            .id("share-close")
                                            .px(px(14.0))
                                            .py(px(7.0))
                                            .rounded(px(size::RADIUS_MD))
                                            .border_1()
                                            .border_color(gpui_kit::rgba(color::BORDER))
                                            .cursor_pointer()
                                            .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                            .text_size(px(13.0))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.share_open = None;
                                                cx.notify();
                                            }))
                                            .child(self.strings.close_label),
                                    ),
                            ),
                    ),
            )
    }

    fn detail_artist(
        &self,
        title: &str,
        _subtitle: &str,
        image: &Option<String>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let seguidores_txt = self.detail_followers.and_then(|n| {
            if n >= 1_000_000 {
                let x = format!("{:.1}", n as f64 / 1_000_000.0).replace(".0", "");
                Some(self.strings.followers_millions.replace("{x}", &x))
            } else if n >= 1_000 {
                let mil = (n as f64 / 1_000.0).round() as u64;
                Some(
                    self.strings
                        .followers_thousands
                        .replace("{n}", &mil.to_string()),
                )
            } else if n > 0 {
                Some(self.strings.followers_plain.replace("{n}", &n.to_string()))
            } else {
                None
            }
        });
        let contexto_artist = format!("talune://{}", self.detail_id.clone().unwrap_or_default());
        // Vitrine: 10 populares (2 colunas x 5 linhas); "ver tudo" abre as 50.
        let top10: Vec<DetailTrack> = self.detail_tracks.iter().take(10).cloned().collect();
        let artista_id: Option<u64> = self
            .detail_id
            .as_deref()
            .and_then(|s| s.strip_prefix("artist-"))
            .and_then(|s| s.parse().ok());
        let seguindo = artista_id.is_some_and(|id| self.liked_artists.contains(&id));
        let mut cabecalho = div()
            .relative()
            .w_full()
            .rounded(px(16.0))
            .border_1()
            .border_color(gpui_kit::rgba(color::BORDER))
            .overflow_hidden()
            .bg(gpui_kit::rgba(color::SURFACE));
        if let Some(url) = image {
            cabecalho = cabecalho.child(
                div().absolute().inset_0().opacity(0.35).child(
                    img(url.clone())
                        .size_full()
                        .object_fit(ObjectFit::Cover)
                        .rounded(px(16.0)),
                ),
            );
        }
        // Véu em degradê sobre a foto (o Svelte escurece a base do herói):
        // transparente no topo, quase opaco embaixo para o texto ler.
        cabecalho = cabecalho.child(div().absolute().inset_0().bg(linear_gradient(
            180.0,
            linear_color_stop(gpui_kit::rgba(0x00000000), 0.0),
            linear_color_stop(gpui_kit::rgba(0x00000099), 1.0),
        )));
        let ctx_play = contexto_artist.clone();
        let top10_play = top10.clone();
        let ctx_shuffle = contexto_artist.clone();
        // Aleatório embaralha TODAS as top tracks carregadas (até 50), não só a vitrine.
        let shuffle_all = self.detail_tracks.clone();
        cabecalho = cabecalho.child(
            h_flex()
                .relative()
                .w_full()
                .items_end()
                .gap(px(24.0))
                .p(px(24.0))
                .child(
                    div()
                        .w(px(160.0))
                        .h(px(160.0))
                        .flex_shrink_0()
                        .rounded(px(80.0))
                        .overflow_hidden()
                        .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                        .flex()
                        .items_center()
                        .justify_center()
                        .when_some(image.clone(), |d, url| {
                            d.child(
                                // Foto centralizada via `Cover` (= center:center: preenche
                                // cortando o excesso pelos dois eixos; o gpui vendored
                                // não expõe API de posição para mudar o recorte).
                                img(url)
                                    .size_full()
                                    .object_fit(ObjectFit::Cover)
                                    .rounded(px(80.0)),
                            )
                        })
                        .when(image.is_none(), |d| {
                            d.child(icon_sized("bx-music", color::TEXT_MUTED, 48.0))
                        }),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(4.0))
                        .when_some(eyebrow_do_detail(fake::CardTipo::Artist), |d, _| {
                            d.child(
                                div()
                                    .text_size(px(11.0))
                                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                                    .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                                    .child(tracked_caps(self.strings.artist_label)),
                            )
                        })
                        .child(
                            div()
                                .text_size(px(32.0))
                                .font_weight(gpui_kit::FontWeight::BOLD)
                                .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                .overflow_hidden()
                                .child(title.to_string()),
                        )
                        .when(seguidores_txt.is_some(), |d| {
                            d.child(
                                div()
                                    .text_size(px(14.0))
                                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                    .child(seguidores_txt.clone().unwrap_or_default()),
                            )
                        })
                        .child(
                            h_flex()
                                .items_center()
                                .gap(px(8.0))
                                .pt(px(8.0))
                                .child(
                                    h_flex()
                                        .id("artist-play")
                                        .items_center()
                                        .gap(px(6.0))
                                        .px(px(16.0))
                                        .py(px(8.0))
                                        .rounded(px(size::RADIUS_MD))
                                        .cursor_pointer()
                                        .bg(gpui_kit::rgba(color::TEXT_PRIMARY))
                                        .text_color(gpui_kit::rgba(color::BACKGROUND))
                                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.play_context(
                                                top10_play.clone(),
                                                talune_engine::Start::Beginning,
                                                ctx_play.clone(),
                                                None,
                                                cx,
                                            );
                                        }))
                                        .child(icon_sized("bx-play", color::BACKGROUND, 16.0))
                                        .child(self.strings.play_label),
                                )
                                .child(
                                    h_flex()
                                        .id("artist-shuffle")
                                        .items_center()
                                        .gap(px(6.0))
                                        .px(px(16.0))
                                        .py(px(8.0))
                                        .rounded(px(size::RADIUS_MD))
                                        .border_1()
                                        .border_color(gpui_kit::rgba(color::BORDER))
                                        .cursor_pointer()
                                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            let mut faixas = shuffle_all.clone();
                                            let mut seed = std::time::SystemTime::now()
                                                .duration_since(std::time::UNIX_EPOCH)
                                                .map(|d| d.as_nanos() as u64)
                                                .unwrap_or(0x9e3779b9)
                                                ^ (faixas.len() as u64).wrapping_mul(0x2545F491);
                                            for i in (1..faixas.len()).rev() {
                                                seed ^= seed << 13;
                                                seed ^= seed >> 7;
                                                seed ^= seed << 17;
                                                let j = (seed % ((i + 1) as u64)) as usize;
                                                faixas.swap(i, j);
                                            }
                                            this.shuffle = true;
                                            if this.ensure_engine(cx)
                                                && let Some(handle) = &this.engine
                                            {
                                                handle.send(talune_engine::Command::Shuffle(true));
                                            }
                                            this.play_context(
                                                faixas,
                                                talune_engine::Start::Beginning,
                                                ctx_shuffle.clone(),
                                                None,
                                                cx,
                                            );
                                        }))
                                        .child(icon_sized(
                                            "bx-shuffle",
                                            color::TEXT_SECONDARY,
                                            16.0,
                                        ))
                                        .child(self.strings.shuffle_label),
                                )
                                .child(
                                    div()
                                        .id("artist-follow")
                                        .px(px(16.0))
                                        .py(px(8.0))
                                        .rounded(px(size::RADIUS_MD))
                                        .border_1()
                                        .border_color(gpui_kit::rgba(color::BORDER))
                                        .cursor_pointer()
                                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            let Some(id) = artista_id else {
                                                return;
                                            };
                                            if this.api.is_none() {
                                                this.detail_notice =
                                                    Some(this.strings.follow_login.to_string());
                                            } else {
                                                this.detail_notice = None;
                                                this.alternar_seguir(id, cx);
                                            }
                                            cx.notify();
                                        }))
                                        .child(if seguindo {
                                            self.strings.following_label
                                        } else {
                                            self.strings.follow_label
                                        }),
                                )
                                .child(
                                    div()
                                        .id("artist-share")
                                        .w(px(32.0))
                                        .h(px(32.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(size::RADIUS_MD))
                                        .border_1()
                                        .border_color(gpui_kit::rgba(color::BORDER))
                                        .cursor_pointer()
                                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if let Some(id) = artista_id {
                                                let link = format!("https://tidal.com/artist/{id}");
                                                let embed =
                                                    format!("<iframe src=\"{link}\"></iframe>");
                                                this.share_open = Some((link, embed));
                                            }
                                            cx.notify();
                                        }))
                                        .child(icon_sized("bx-globe", color::TEXT_SECONDARY, 16.0)),
                                ),
                        ),
                ),
        );
        let mut content = v_flex().w_full().gap(px(24.0)).child(cabecalho);
        if let Some(aviso) = &self.detail_notice {
            content = content.child(
                div()
                    .w_full()
                    .text_size(px(14.0))
                    .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                    .child(aviso.clone()),
            );
        }
        let mut destaques = h_flex().w_full().items_start().gap(px(24.0));
        let lanc = self
            .detail_disco
            .iter()
            .find(|secao| secao.kind == SecaoDiscografia::Albums)
            .and_then(|secao| secao.cards.first().cloned());
        if let Some(lanc) = lanc {
            let meta_lanc = self.detail_latest_meta.clone();
            destaques = destaques.child(
                v_flex()
                    .w(px(280.0))
                    .flex_shrink_0()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(18.0))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                            .child(self.strings.latest_release),
                    )
                    .child(
                        div()
                            .id(format!("artist-latest-{}", lanc.id))
                            .w(px(280.0))
                            .cursor_pointer()
                            .on_click(cx.listener({
                                let card = lanc.clone();
                                move |this, _, _, cx| this.open_detail(&card, cx)
                            }))
                            .child(
                                v_flex()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .w(px(280.0))
                                            .h(px(280.0))
                                            .rounded(px(12.0))
                                            .overflow_hidden()
                                            .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .when_some(lanc.image.clone(), |d, url| {
                                                d.child(
                                                    img(url)
                                                        .size_full()
                                                        .object_fit(ObjectFit::Cover)
                                                        .rounded(px(12.0)),
                                                )
                                            })
                                            .when(lanc.image.is_none(), |d| {
                                                d.child(icon_sized(
                                                    "bx-music",
                                                    color::TEXT_MUTED,
                                                    48.0,
                                                ))
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(16.0))
                                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                            .overflow_hidden()
                                            .child(lanc.title.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                            .overflow_hidden()
                                            .child(lanc.subtitle.clone()),
                                    )
                                    .when(meta_lanc.is_some(), |d| {
                                        d.child(
                                            div()
                                                .text_size(px(12.0))
                                                .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                                .child(meta_lanc.clone().unwrap_or_default()),
                                        )
                                    }),
                            ),
                    ),
            );
        }
        let mut populares = v_flex().flex_1().min_w_0().gap(px(8.0)).child(
            h_flex()
                .w_full()
                .items_center()
                .child(
                    div()
                        .text_size(px(18.0))
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                        .child(self.strings.popular_tracks),
                )
                .child(div().flex_1())
                .when(self.detail_tracks.len() > 10 && artista_id.is_some(), |d| {
                    d.child(
                        div()
                            .id("artist-view-all")
                            .cursor_pointer()
                            .text_size(px(13.0))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                            .on_click(cx.listener({
                                let titulo_artista = title.to_string();
                                let imagem_artista = image.clone();
                                move |this, _, _, cx| {
                                    let Some(id) = artista_id else {
                                        return;
                                    };
                                    this.section_tracks = this.detail_tracks.clone();
                                    this.go_to(
                                        View::ArtistTopTracks {
                                            artist_id: id,
                                            artist_title: titulo_artista.clone(),
                                            image: imagem_artista.clone(),
                                        },
                                        cx,
                                    );
                                }
                            }))
                            .child(self.strings.view_all),
                    )
                }),
        );
        if top10.is_empty() {
            if self.detail_loading {
                for _ in 0..10 {
                    populares = populares.child(
                        div()
                            .w_full()
                            .h(px(56.0))
                            .rounded(px(size::RADIUS_SM))
                            .bg(gpui_kit::rgba(color::SURFACE_RAISED)),
                    );
                }
            } else {
                populares = populares.child(
                    div()
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                        .child(self.strings.tracks_empty),
                );
            }
        }
        // Populares em 2 colunas como o Svelte (`Detail.svelte`, faixas em
        // 2 colunas): as linhas ocupam metade da largura e quebram linha.
        let mut grade_populares = h_flex().w_full().flex_wrap();
        for (i, track) in top10.iter().enumerate() {
            let tocando = self
                .current_track
                .as_ref()
                .is_some_and(|c| c.id == track.id);
            let selecionada = self.selected_track == Some(track.id);
            let track_id = track.id;
            let ano = track.album_year.or_else(|| {
                track
                    .album_id
                    .and_then(|aid| self.detail_album_years.get(&aid).copied())
            });
            let meta_txt = match (&track.album_title, ano) {
                (Some(t), Some(y)) => format!("{t} · {y}"),
                (Some(t), None) => t.clone(),
                (None, Some(y)) => y.to_string(),
                (None, None) => track.artist.clone(),
            };
            let ctx_cover = contexto_artist.clone();
            let top10_cover = top10.clone();
            let ctx_info = contexto_artist.clone();
            let top10_info = top10.clone();
            let faixas_menu = top10.clone();
            grade_populares = grade_populares.child(
                div()
                    .id(format!("artist-track-{i}"))
                    .w(relative(0.5))
                    .rounded(px(size::RADIUS_SM))
                    .border_b_1()
                    .border_color(gpui_kit::rgba(color::BORDER))
                    .when(tocando, |d| d.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                    .when(selecionada && !tocando, |d| {
                        d.bg(gpui_kit::rgba(color::OVERLAY_HOVER))
                    })
                    .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .gap(px(12.0))
                            .p(px(8.0))
                            .child(
                                div()
                                    .id(format!("artist-cover-{i}"))
                                    .relative()
                                    .w(px(40.0))
                                    .h(px(40.0))
                                    .flex_shrink_0()
                                    .rounded(px(size::RADIUS_SM))
                                    .overflow_hidden()
                                    .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.selected_track = Some(track_id);
                                        this.play_context(
                                            top10_cover.clone(),
                                            talune_engine::Start::Index(i),
                                            ctx_cover.clone(),
                                            None,
                                            cx,
                                        );
                                    }))
                                    .when_some(track.album_cover.clone(), |d, url| {
                                        d.child(
                                            img(crate::ui::url_redimensionada(&url, 80))
                                                .size_full()
                                                .object_fit(ObjectFit::Cover)
                                                .rounded(px(size::RADIUS_SM)),
                                        )
                                    })
                                    .when(track.album_cover.is_none(), |d| {
                                        d.child(icon_sized("bx-music", color::TEXT_MUTED, 18.0))
                                    })
                                    .when(tocando, |d| {
                                        d.child(
                                            div()
                                                .absolute()
                                                .inset_0()
                                                .bg(gpui_kit::rgba(0x00000099))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .child(icon_sized(
                                                    "bx-play",
                                                    crate::theme::accent_or_brand(cx),
                                                    18.0,
                                                )),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .id(format!("artist-info-{i}"))
                                    .flex_1()
                                    .min_w_0()
                                    .cursor_pointer()
                                    .on_click(cx.listener(
                                        move |this, event: &ClickEvent, _, cx| {
                                            if event.click_count() >= 2 {
                                                this.play_context(
                                                    top10_info.clone(),
                                                    talune_engine::Start::Index(i),
                                                    ctx_info.clone(),
                                                    None,
                                                    cx,
                                                );
                                            } else {
                                                this.selected_track = Some(track_id);
                                            }
                                            cx.notify();
                                        },
                                    ))
                                    .child(
                                        v_flex()
                                            .min_w_0()
                                            .gap(px(2.0))
                                            .child(
                                                h_flex()
                                                    .items_center()
                                                    .gap(px(6.0))
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .min_w_0()
                                                            .overflow_hidden()
                                                            .text_size(px(14.0))
                                                            .font_weight(
                                                                gpui_kit::FontWeight::MEDIUM,
                                                            )
                                                            .text_color(if tocando {
                                                                gpui_kit::rgba(
                                                                    crate::theme::accent_or_brand(
                                                                        cx,
                                                                    ),
                                                                )
                                                            } else {
                                                                gpui_kit::rgba(color::TEXT_PRIMARY)
                                                            })
                                                            .child(track.title.clone()),
                                                    )
                                                    .when(track.explicito, |d| {
                                                        d.child(
                                                            div()
                                                                .flex_shrink_0()
                                                                .px(px(4.0))
                                                                .rounded(px(3.0))
                                                                .border_1()
                                                                .border_color(gpui_kit::rgba(
                                                                    color::BORDER,
                                                                ))
                                                                .text_size(px(9.0))
                                                                .font_weight(
                                                                    gpui_kit::FontWeight::SEMIBOLD,
                                                                )
                                                                .text_color(gpui_kit::rgba(
                                                                    color::TEXT_MUTED,
                                                                ))
                                                                .child("E"),
                                                        )
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .overflow_hidden()
                                                    .text_size(px(12.0))
                                                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                                    .child(meta_txt),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .id(format!("artist-dots-{i}"))
                                    .rounded(px(size::RADIUS_MD))
                                    .w(px(32.0))
                                    .h(px(32.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                            cx.stop_propagation();
                                            this.open_context_menu(
                                                MenuAlvo::Track(faixas_menu[i].clone()),
                                                event.position.x.as_f32(),
                                                event.position.y.as_f32(),
                                                cx,
                                            );
                                        }),
                                    )
                                    .child(icon_sized(
                                        "bx-dots-horizontal",
                                        color::TEXT_SECONDARY,
                                        18.0,
                                    )),
                            ),
                    ),
            );
        }
        if !top10.is_empty() {
            populares = populares.child(grade_populares);
        }
        destaques = destaques.child(populares);
        content = content.child(destaques);
        for secao in secoes_do_artista(
            !self.detail_disco.is_empty(),
            !self.detail_similar.is_empty(),
            !self.detail_bio.is_empty(),
        ) {
            content = content.child(match secao {
                SecaoArtista::Bio => v_flex()
                    .w_full()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(18.0))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                            .child(self.strings.about),
                    )
                    .child(
                        div()
                            .text_size(px(14.0))
                            .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                            .child(self.detail_bio.clone()),
                    )
                    .into_any_element(),
                SecaoArtista::Discografia => v_flex()
                    .w_full()
                    .gap(px(12.0))
                    .child(
                        div()
                            .text_size(px(18.0))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                            .child(self.strings.discography),
                    )
                    .child(
                        self.rails_owned(
                            self.detail_disco
                                .iter()
                                .map(|secao| fake::Rail {
                                    title: secao.titulo.clone(),
                                    cards: secao.cards.clone(),
                                })
                                .collect(),
                            cx,
                        ),
                    )
                    .into_any_element(),
                SecaoArtista::Similares => self
                    .rails_owned(
                        vec![fake::Rail {
                            title: self.strings.similar_artists.into(),
                            cards: self.detail_similar.clone(),
                        }],
                        cx,
                    )
                    .into_any_element(),
            });
        }
        content
    }

    fn detail(
        &self,
        title: &str,
        subtitle: &str,
        image: &Option<String>,
        tipo: fake::CardTipo,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        if tipo == fake::CardTipo::Artist {
            return self
                .detail_artist(title, subtitle, image, cx)
                .into_any_element();
        }
        let tracks: Vec<(String, String, String)> = self
            .detail_tracks
            .iter()
            .map(|t| {
                (
                    t.title.clone(),
                    t.artist.clone(),
                    fmt_mmss(f64::from(t.duration_secs)),
                )
            })
            .collect();
        let is_artist = tipo == fake::CardTipo::Artist;
        let artista_id = self
            .detail_tracks
            .first()
            .and_then(|t| t.artist_ids.first().copied());
        let loop_frame = self.detail_cover_frame();
        let cover = match image {
            Some(url) => div()
                .w(px(crate::video_cover::DETAIL_COVER_PX as f32))
                .h(px(crate::video_cover::DETAIL_COVER_PX as f32))
                .flex_shrink_0()
                .relative()
                .rounded(if is_artist { px(999.0) } else { px(8.0) })
                .overflow_hidden()
                .child(
                    img(url.clone())
                        .size_full()
                        .object_fit(ObjectFit::Cover)
                        .rounded(if is_artist { px(999.0) } else { px(8.0) }),
                )
                .when_some(loop_frame, |cover, frame| {
                    cover.child(
                        div()
                            .id("detail-cover-loop")
                            .absolute()
                            .left(px(0.0))
                            .top(px(0.0))
                            .size_full()
                            .child(
                                img(frame)
                                    .size_full()
                                    .object_fit(ObjectFit::Cover)
                                    .rounded(if is_artist { px(999.0) } else { px(8.0) }),
                            ),
                    )
                })
                .into_any_element(),
            None => div()
                .w(px(crate::video_cover::DETAIL_COVER_PX as f32))
                .h(px(crate::video_cover::DETAIL_COVER_PX as f32))
                .flex_shrink_0()
                .rounded(if is_artist { px(999.0) } else { px(8.0) })
                .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                .into_any_element(),
        };
        let mut rows = v_flex().w_full().gap(px(2.0));
        // CabecalhoColunas (só playlist/mix; o álbum numera por linha): # | Título | Duração
        if tipo != fake::CardTipo::Album {
            rows = rows.child(
                h_flex()
                    .w_full()
                    .h(px(32.0))
                    .items_center()
                    .gap(px(12.0))
                    .px(px(8.0))
                    .border_b_1()
                    .border_color(gpui_kit::rgba(color::BORDER))
                    .child(
                        div()
                            .w(px(32.0))
                            .text_size(px(12.0))
                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                            .child("#"),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(12.0))
                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                            .child(tracked_caps(self.strings.col_title)),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                            .child(tracked_caps(self.strings.col_duration)),
                    ),
            );
        }
        for (i, (name, artist, duration)) in tracks.into_iter().enumerate() {
            let tocando = self
                .current_track
                .as_ref()
                .is_some_and(|c| self.detail_tracks.get(i).is_some_and(|t| t.id == c.id));
            let selecionada = self
                .selected_track
                .is_some_and(|id| self.detail_tracks.get(i).is_some_and(|t| t.id == id));
            let curtido = self
                .detail_tracks
                .get(i)
                .is_some_and(|t| self.liked_tracks.contains(&t.id));
            let (artista_linha, mostrar_capa, capa_linha) = match tipo {
                fake::CardTipo::Album => (None, false, None),
                _ => (
                    Some(artist.as_str()),
                    true,
                    self.detail_tracks
                        .get(i)
                        .and_then(|t| t.album_cover.as_deref()),
                ),
            };
            {
                rows = rows.child(
                    div()
                        .id(format!("detail-track-{i}"))
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener({
                                let indice = i;
                                move |this, event: &MouseDownEvent, _, cx| {
                                    if let Some(dt) = this.detail_tracks.get(indice).cloned() {
                                        this.open_context_menu(
                                            MenuAlvo::Track(dt.clone()),
                                            event.position.x.as_f32(),
                                            event.position.y.as_f32(),
                                            cx,
                                        );
                                    }
                                }
                            }),
                        )
                        .on_click(cx.listener({
                            let indice = i;
                            move |this, _, _, cx| {
                                let id_escolhida = this.detail_tracks.get(indice).map(|t| t.id);
                                if this.selected_track != id_escolhida {
                                    this.selected_track = id_escolhida;
                                    cx.notify();
                                    return;
                                }
                                let faixas = this.detail_tracks.clone();
                                let cover = match &this.view {
                                    View::Detail { image, .. } => image.clone(),
                                    _ => None,
                                };
                                this.play_context(
                                    faixas,
                                    talune_engine::Start::Index(indice),
                                    "talune://detail".into(),
                                    cover,
                                    cx,
                                );
                            }
                        }))
                        .child(crate::ui::linha_faixa(
                            i,
                            &name,
                            artista_linha,
                            mostrar_capa,
                            capa_linha,
                            &duration,
                            tocando,
                            selecionada,
                            curtido,
                            self.detail_tracks.get(i).map(|t| t.id).unwrap_or(0),
                            cx,
                        )),
                );
            }
        }
        if self.detail_tracks.is_empty() {
            if self.detail_loading {
                for _ in 0..8 {
                    rows = rows.child(
                        div()
                            .w_full()
                            .h(px(48.0))
                            .rounded(px(8.0))
                            .bg(gpui_kit::rgba(color::SURFACE_RAISED)),
                    );
                }
            } else {
                rows = rows.child(
                    div()
                        .py(px(16.0))
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                        .child(self.strings.tracks_empty),
                );
            }
        }

        let meta_linha: Option<String> = self
            .detail_album_meta
            .as_ref()
            .map(|album| meta_album(album, &self.strings))
            .filter(|linha| !linha.is_empty());
        let resumo_rodape: Option<String> = self
            .detail_album_meta
            .as_ref()
            .map(|album| partes_album(album, &self.strings, false).join(" · "))
            .filter(|linha| !linha.is_empty());
        // Um elemento por linha de copyright (o GPUI pode não quebrar "\n"
        // dentro de um mesmo texto); vazio quando o álbum não traz nenhum.
        let direitos: Vec<String> = self
            .detail_album_meta
            .as_ref()
            .map(|album| {
                let mut linhas: Vec<String> = album
                    .copyrights
                    .iter()
                    .map(|c| c.text.trim().to_string())
                    .filter(|texto| !texto.is_empty())
                    .collect();
                if let Some(solto) = album
                    .copyright
                    .as_deref()
                    .map(str::trim)
                    .filter(|texto| !texto.is_empty())
                    && !linhas.iter().any(|texto| texto == solto)
                {
                    linhas.push(solto.to_string());
                }
                linhas
            })
            .unwrap_or_default();
        v_flex()
            .w_full()
            .gap(px(24.0))
            .child(
                h_flex().gap(px(24.0)).items_center().child(cover).child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(8.0))
                        .when_some(eyebrow_do_detail(tipo), |d, rotulo| {
                            d.child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                                    .child(tracked_caps(rotulo)),
                            )
                        })
                        .child(
                            div()
                                .min_w_0()
                                .text_size(px(32.0))
                                .font_weight(gpui_kit::FontWeight::BOLD)
                                .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                .child(title.to_string()),
                        )
                        .child(
                            div()
                                .id("detail-artist-link")
                                .cursor_pointer()
                                .line_clamp(1)
                                .hover(|st| st.text_color(gpui_kit::rgba(color::TEXT_PRIMARY)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Some(id) = artista_id {
                                        this.open_artist_by_id(id, cx);
                                    }
                                }))
                                .min_w_0()
                                .text_size(px(14.0))
                                .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                .child(subtitle.to_string()),
                        )
                        .when(tipo == fake::CardTipo::Album, |d| {
                            d.when_some(meta_linha, |d, linha| {
                                let explicito = self
                                    .detail_album_meta
                                    .as_ref()
                                    .is_some_and(|album| album.explicit);
                                let master = self
                                    .detail_album_meta
                                    .as_ref()
                                    .is_some_and(selo_master_do_album);
                                d.child(
                                    h_flex()
                                        .gap(px(space::SM))
                                        .items_center()
                                        .child(
                                            div()
                                                .text_size(px(14.0))
                                                .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                                .child(linha),
                                        )
                                        .when(master, |d| {
                                            d.child(
                                                div()
                                                    .flex_shrink_0()
                                                    .px(px(4.0))
                                                    .rounded(px(3.0))
                                                    .border_1()
                                                    .border_color(gpui_kit::rgba(color::BORDER))
                                                    .text_size(px(9.0))
                                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                                    .text_color(gpui_kit::rgba(
                                                        color::TEXT_SECONDARY,
                                                    ))
                                                    .child("M"),
                                            )
                                        })
                                        .when(explicito, |d| {
                                            d.child(
                                                div()
                                                    .flex_shrink_0()
                                                    .px(px(4.0))
                                                    .rounded(px(3.0))
                                                    .border_1()
                                                    .border_color(gpui_kit::rgba(color::BORDER))
                                                    .text_size(px(9.0))
                                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                                    .child("E"),
                                            )
                                        }),
                                )
                            })
                        })
                        .child(
                            h_flex()
                                .gap(px(8.0))
                                .pt(px(8.0))
                                .child(
                                    div()
                                        .id("detail-play")
                                        .px(px(16.0))
                                        .py(px(8.0))
                                        .rounded(px(size::RADIUS_MD))
                                        .cursor_pointer()
                                        .bg(gpui_kit::rgba(color::TEXT_PRIMARY))
                                        .text_color(gpui_kit::rgba(color::BACKGROUND))
                                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                        .on_click(
                                            cx.listener(|this, _, _, cx| this.toggle_play(cx)),
                                        )
                                        .child(self.strings.play_label),
                                )
                                .child(
                                    div()
                                        .id("detail-shuffle")
                                        .px(px(16.0))
                                        .py(px(8.0))
                                        .rounded(px(size::RADIUS_MD))
                                        .border_1()
                                        .border_color(gpui_kit::rgba(color::BORDER))
                                        .cursor_pointer()
                                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            let mut faixas = this.detail_tracks.clone();
                                            let mut seed = std::time::SystemTime::now()
                                                .duration_since(std::time::UNIX_EPOCH)
                                                .map(|d| d.as_nanos() as u64)
                                                .unwrap_or(0x9e3779b9)
                                                ^ (faixas.len() as u64).wrapping_mul(0x2545F491);
                                            for i in (1..faixas.len()).rev() {
                                                seed ^= seed << 13;
                                                seed ^= seed >> 7;
                                                seed ^= seed << 17;
                                                let j = (seed % ((i + 1) as u64)) as usize;
                                                faixas.swap(i, j);
                                            }
                                            this.shuffle = true;
                                            if this.ensure_engine(cx)
                                                && let Some(handle) = &this.engine
                                            {
                                                handle.send(talune_engine::Command::Shuffle(true));
                                            }
                                            let cover = match &this.view {
                                                View::Detail { image, .. } => image.clone(),
                                                _ => None,
                                            };
                                            this.play_context(
                                                faixas,
                                                talune_engine::Start::Beginning,
                                                "talune://detail".into(),
                                                cover,
                                                cx,
                                            );
                                        }))
                                        .child(self.strings.shuffle_label),
                                )
                                .child(
                                    div()
                                        .id("detail-credits")
                                        .px(px(16.0))
                                        .py(px(8.0))
                                        .rounded(px(size::RADIUS_MD))
                                        .border_1()
                                        .border_color(gpui_kit::rgba(color::BORDER))
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.carregar_creditos_detalhe(cx);
                                        }))
                                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                        .child(self.strings.credits_label),
                                )
                                .child(
                                    div()
                                        .id("detail-videos")
                                        .px(px(16.0))
                                        .py(px(8.0))
                                        .rounded(px(size::RADIUS_MD))
                                        .border_1()
                                        .border_color(gpui_kit::rgba(color::BORDER))
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.go_to(View::Videos, cx);
                                            cx.notify();
                                        }))
                                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                        .child(self.strings.search_videos),
                                )
                                .child(
                                    div()
                                        .id("detail-more")
                                        .w(px(32.0))
                                        .h(px(32.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(size::RADIUS_MD))
                                        .border_1()
                                        .border_color(gpui_kit::rgba(color::BORDER))
                                        .cursor_pointer()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                                let alvo = match &this.view {
                                                    View::Detail {
                                                        title,
                                                        subtitle,
                                                        image,
                                                        tipo,
                                                    } => match tipo {
                                                        fake::CardTipo::Album => this
                                                            .detail_album_id
                                                            .map(|id| MenuAlvo::Album {
                                                                id,
                                                                title: title.clone(),
                                                                subtitle: subtitle.clone(),
                                                                cover: image.clone(),
                                                                artistas: Vec::new(),
                                                            }),
                                                        fake::CardTipo::Artist => this
                                                            .detail_id
                                                            .as_ref()
                                                            .and_then(|d| d.strip_prefix("artist-"))
                                                            .and_then(|n| n.parse::<u64>().ok())
                                                            .map(|id| MenuAlvo::Artist {
                                                                id,
                                                                title: title.clone(),
                                                                cover: image.clone(),
                                                            }),
                                                        fake::CardTipo::Playlist => this
                                                            .detail_id
                                                            .as_ref()
                                                            .and_then(|d| {
                                                                d.strip_prefix("playlist-")
                                                            })
                                                            .map(|uuid| {
                                                                MenuAlvo::Playlist(
                                                                    SidebarPlaylist {
                                                                        uuid: uuid.to_string(),
                                                                        title: title.clone(),
                                                                        cover: image.clone(),
                                                                    },
                                                                )
                                                            }),
                                                        _ => None,
                                                    },
                                                    _ => None,
                                                };
                                                if let Some(alvo) = alvo {
                                                    this.open_context_menu(
                                                        alvo,
                                                        event.position.x.as_f32(),
                                                        event.position.y.as_f32(),
                                                        cx,
                                                    );
                                                }
                                            }),
                                        )
                                        .child(icon("bx-dots-horizontal", color::TEXT_SECONDARY)),
                                ),
                        ),
                ),
            )
            .child(rows)
            .when(tipo == fake::CardTipo::Album, |d| {
                let com_resumo = d.when_some(resumo_rodape, |d, resumo| {
                    d.child(
                        div()
                            .w_full()
                            .text_size(px(13.0))
                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                            .child(resumo),
                    )
                });
                let mut com_direitos = com_resumo;
                for texto in direitos {
                    com_direitos = com_direitos.child(
                        div()
                            .w_full()
                            .text_size(px(12.0))
                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                            .child(texto),
                    );
                }
                com_direitos
            })
            .into_any_element()
    }

    fn run_search(&mut self, cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else {
            return;
        };
        let query = self.search_query.clone();
        self.search_loading = true;
        self.search_failed = None;
        cx.notify();
        if self.search_scope == "biblioteca" {
            let strings = self.strings;
            let load = crate::runtime::spawn(async move {
                let faixas = api.favorite_tracks(0, 100).await;
                let albuns = api.favorite_albums(0, 100).await;
                let artistas = api.favorite_artists(0, 100).await;
                let playlists = api.collection_playlists(0, 50).await;
                (faixas, albuns, artistas, playlists)
            });
            cx.spawn(async move |this, cx| {
                if let Ok((faixas, albuns, artistas, playlists)) = load.await {
                    let rails = rails_da_biblioteca(faixas, albuns, artistas, playlists, &strings);
                    let _ = this.update(cx, |shell, cx| {
                        shell.search_lib_rails = rails;
                        shell.search_v2 = None;
                        shell.search_loading = false;
                        shell.search_failed = None;
                        cx.notify();
                    });
                } else {
                    let _ = this.update(cx, |shell, cx| {
                        shell.search_loading = false;
                        shell.search_failed = Some(shell.strings.search_failed.into());
                        cx.notify();
                    });
                }
            })
            .detach();
        } else {
            let load = crate::runtime::spawn(async move { api.search_v2(&query, 20).await });
            cx.spawn(async move |this, cx| match load.await {
                Ok(Ok(results)) => {
                    let _ = this.update(cx, |shell, cx| {
                        shell.search_v2 = Some(results);
                        shell.search_lib_rails = Vec::new();
                        shell.search_loading = false;
                        shell.search_failed = None;
                        cx.notify();
                    });
                }
                Ok(Err(error)) => {
                    let _ = this.update(cx, |shell, cx| {
                        shell.search_loading = false;
                        shell.search_failed =
                            Some(format!("{} ({error})", shell.strings.search_failed));
                        cx.notify();
                    });
                }
                Err(_) => {
                    let _ = this.update(cx, |shell, cx| {
                        shell.search_loading = false;
                        shell.search_failed = Some(shell.strings.search_failed.into());
                        cx.notify();
                    });
                }
            })
            .detach();
        }
    }

    /// Os trilhos atuais com slug: a seção de faixas sai por chave
    /// (nunca pelo título renderizado) quando as faixas vão em lista.
    fn search_rails_atuais_com_slugs(&self) -> Vec<(&'static str, fake::Rail)> {
        if self.search_scope == "biblioteca" {
            let slug = match self.search_filter {
                "albuns" => Some("albuns"),
                "artistas" => Some("artistas"),
                "faixas" => Some("faixas"),
                "playlists" => Some("playlists"),
                _ => None,
            };
            return self
                .search_lib_rails
                .iter()
                .filter(|(s, _)| slug.is_none() || slug == Some(*s))
                .cloned()
                .collect();
        }
        let Some(v2) = &self.search_v2 else {
            return Vec::new();
        };
        search_rails_v2_com_slugs(v2, self.search_filter, &self.strings)
    }

    /// Seção de faixas da busca (filtros tudo/faixas): lista clicável
    /// como a da coleção "faixas", no lugar do trilho "Músicas".
    fn search_tracks_section(
        &self,
        tracks: Vec<DetailTrack>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut rows = v_flex().w_full().gap(px(2.0));
        for (i, track) in tracks.iter().enumerate() {
            let tocando = self
                .current_track
                .as_ref()
                .is_some_and(|c| c.id == track.id);
            let selecionada = self.selected_track == Some(track.id);
            let lista = tracks.clone();
            let direita = tracks.clone();
            let capa_faixa = track.album_cover.clone();
            rows = rows.child(
                div()
                    .id(format!("search-track-{i}"))
                    .cursor_pointer()
                    .on_click(cx.listener({
                        let lista_clique = lista.clone();
                        let id_clique = track.id;
                        move |this, _, _, cx| {
                            if this.selected_track != Some(id_clique) {
                                this.selected_track = Some(id_clique);
                                cx.notify();
                                return;
                            }
                            this.play_context(
                                lista_clique.clone(),
                                talune_engine::Start::Index(i),
                                "talune://search/faixas".into(),
                                capa_faixa.clone(),
                                cx,
                            );
                        }
                    }))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener({
                            let lista_direita = direita.clone();
                            move |this, event: &MouseDownEvent, _, cx| {
                                if let Some(dt) = lista_direita.get(i).cloned() {
                                    this.open_context_menu(
                                        MenuAlvo::Track(dt),
                                        event.position.x.as_f32(),
                                        event.position.y.as_f32(),
                                        cx,
                                    );
                                }
                            }
                        }),
                    )
                    .child(crate::ui::linha_faixa(
                        i,
                        &track.title,
                        Some(&track.artist),
                        true,
                        track.album_cover.as_deref(),
                        &fmt_mmss(f64::from(track.duration_secs)),
                        tocando,
                        selecionada,
                        self.liked_tracks.contains(&track.id),
                        track.id,
                        cx,
                    )),
            );
        }
        rows
    }

    fn top_hit_row(
        &self,
        hit: &talune_model::SearchTopHit,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (titulo, subtipo, capa, destino, rotulo) = match hit {
            talune_model::SearchTopHit::Track(t) => {
                let artistas = t
                    .artists
                    .iter()
                    .map(|a| a.name.clone())
                    .collect::<Vec<_>>()
                    .join(", ");
                let capa = t
                    .album
                    .as_ref()
                    .and_then(|a| a.cover.as_ref())
                    .map(|img| img.url(640, 640));
                // A faixa abre o álbum (o detail da faixa resolve o
                // álbum; aqui o cartão já aponta para ele).
                let destino = match &t.album {
                    Some(album) => fake::Card {
                        id: format!("album-{}", album.id.0),
                        title: album.title.clone(),
                        subtitle: artistas.clone(),
                        image: capa.clone(),
                        tipo: fake::CardTipo::Album,
                        explicito: false,
                        duration_secs: None,
                        artists: fake::card_artists(&t.artists),
                    },
                    None => card_of_track(t),
                };
                (
                    t.title.clone(),
                    artistas,
                    capa,
                    destino,
                    self.strings.type_track,
                )
            }
            talune_model::SearchTopHit::Album(a) => (
                a.title.clone(),
                a.artists
                    .iter()
                    .map(|x| x.name.clone())
                    .collect::<Vec<_>>()
                    .join(", "),
                a.cover.as_ref().map(|img| img.url(640, 640)),
                card_of_album(a),
                self.strings.type_album,
            ),
            talune_model::SearchTopHit::Artist(a) => (
                a.name.clone(),
                String::new(),
                a.picture.as_ref().map(|img| img.url(480, 480)),
                card_of_artist(a),
                self.strings.artist_label,
            ),
            talune_model::SearchTopHit::Playlist(p) => (
                p.title.clone(),
                p.creator_name.clone().unwrap_or_default(),
                p.square_image
                    .as_ref()
                    .or(p.image.as_ref())
                    .map(|img| img.url(480, 480)),
                card_of_playlist(p),
                self.strings.type_playlist,
            ),
            talune_model::SearchTopHit::Video(v) => (
                v.title.clone(),
                v.artists
                    .iter()
                    .map(|x| x.name.clone())
                    .collect::<Vec<_>>()
                    .join(", "),
                v.cover.as_ref().map(|img| img.url(750, 750)),
                fake::card_of_video(v),
                self.strings.type_video,
            ),
        };
        let abrir = destino.clone();
        h_flex()
            .id("search-top-hit")
            .w_full()
            .items_center()
            .gap(px(16.0))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open_detail(&abrir, cx);
            }))
            .child(match capa {
                Some(url) => div()
                    .w(px(size::SEARCH_TOP_HIT))
                    .h(px(size::SEARCH_TOP_HIT))
                    .flex_shrink_0()
                    .rounded(if destino.tipo == fake::CardTipo::Artist {
                        px(999.0)
                    } else {
                        px(size::RADIUS_MD)
                    })
                    .overflow_hidden()
                    .child(img(url).size_full().object_fit(ObjectFit::Cover).rounded(
                        if destino.tipo == fake::CardTipo::Artist {
                            px(999.0)
                        } else {
                            px(size::RADIUS_MD)
                        },
                    ))
                    .into_any_element(),
                None => div()
                    .w(px(size::SEARCH_TOP_HIT))
                    .h(px(size::SEARCH_TOP_HIT))
                    .flex_shrink_0()
                    .rounded(if destino.tipo == fake::CardTipo::Artist {
                        px(999.0)
                    } else {
                        px(size::RADIUS_MD)
                    })
                    .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                    .into_any_element(),
            })
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .font_weight(gpui_kit::FontWeight::MEDIUM)
                            .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                            .child(tracked_caps(rotulo)),
                    )
                    .child(
                        div()
                            .overflow_hidden()
                            .text_size(px(20.0))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                            .child(titulo),
                    )
                    .when(!subtipo.is_empty(), |d| {
                        d.child(
                            div()
                                .overflow_hidden()
                                .text_size(px(12.0))
                                .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                .child(subtipo),
                        )
                    }),
            )
    }

    fn search(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.search_query.to_lowercase();
        let catalogo = self.search_scope == "catalogo";
        let mut content = v_flex()
            .w_full()
            .gap(px(24.0))
            .child(self.page_title(self.strings.search))
            .child(self.settings_segmented(
                "search-scope",
                &[
                    self.strings.search_scope_catalog,
                    self.strings.search_scope_library,
                ],
                if self.search_scope == "biblioteca" {
                    1
                } else {
                    0
                },
                cx,
                Arc::new(|this: &mut Shell, cx: &mut Context<Shell>, idx: usize| {
                    this.search_scope = if idx == 1 { "biblioteca" } else { "catalogo" };
                    this.run_search(cx);
                    cx.notify();
                }),
            ))
            .child(self.settings_segmented(
                "search-filter",
                &[
                    self.strings.search_filter_all,
                    self.strings.search_filter_albums,
                    self.strings.search_filter_artists,
                    self.strings.search_filter_tracks,
                    self.strings.search_filter_playlists,
                    self.strings.search_videos,
                    self.strings.search_uploads,
                ],
                match self.search_filter {
                    "albuns" => 1,
                    "artistas" => 2,
                    "faixas" => 3,
                    "playlists" => 4,
                    "videos" => 5,
                    "uploads" => 6,
                    _ => 0,
                },
                cx,
                Arc::new(|this: &mut Shell, cx: &mut Context<Shell>, idx: usize| {
                    this.search_filter = [
                        "tudo",
                        "albuns",
                        "artistas",
                        "faixas",
                        "playlists",
                        "videos",
                        "uploads",
                    ][idx.min(6)];
                    cx.notify();
                }),
            ));
        if self.search_loading {
            let mut esqueleto = v_flex().w_full().gap(px(2.0));
            for _ in 0..8 {
                esqueleto = esqueleto.child(
                    div()
                        .w_full()
                        .h(px(size::TRACK_ROW))
                        .rounded(px(size::RADIUS_MD))
                        .bg(gpui_kit::rgba(color::SURFACE_RAISED)),
                );
            }
            return content.child(esqueleto).into_any_element();
        }
        if let Some(falha) = self.search_failed.clone() {
            return content
                .child(
                    v_flex()
                        .w_full()
                        .items_center()
                        .gap(px(12.0))
                        .pt(px(48.0))
                        .child(
                            div()
                                .text_size(px(14.0))
                                .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                .child(falha),
                        )
                        .child(
                            div()
                                .id("search-retry")
                                .px(px(space::LG))
                                .py(px(space::XS))
                                .rounded(px(size::RADIUS_MD))
                                .border_1()
                                .border_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.run_search(cx);
                                }))
                                .child(
                                    div()
                                        .text_size(px(14.0))
                                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                                        .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                        .child(self.strings.search_retry),
                                ),
                        ),
                )
                .into_any_element();
        }
        // "Você quis dizer": a sugestão do v2 vira botão que refaz a
        // busca (o campo de texto não tem setter público, então só a
        // consulta e os resultados mudam).
        if catalogo
            && let Some(sugestao) = self.search_v2.as_ref().and_then(|v| v.did_you_mean.clone())
            && sugestao.to_lowercase() != query
        {
            let rotulo_sugestao = sugestao.clone();
            content = content.child(
                h_flex()
                    .id("search-did-you-mean")
                    .w_full()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                            .child(format!("{}:", self.strings.search_did_you_mean)),
                    )
                    .child(
                        div()
                            .id("search-did-you-mean-apply")
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.search_query = sugestao.clone();
                                this.run_search(cx);
                            }))
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                                    .child(rotulo_sugestao),
                            ),
                    ),
            );
        }
        let tem_top_hit = catalogo
            && self.search_filter == "tudo"
            && self
                .search_v2
                .as_ref()
                .and_then(|v| v.top_hits.as_ref())
                .is_some();
        if tem_top_hit && let Some(hit) = self.search_v2.as_ref().and_then(|v| v.top_hits.as_ref())
        {
            content = content.child(self.top_hit_row(hit, cx));
        }
        // Faixas em lista (não em trilho) nos filtros tudo/faixas do
        // catálogo; os demais filtros continuam em trilhos.
        let mostra_faixas = catalogo && matches!(self.search_filter, "tudo" | "faixas");
        let faixas: Vec<DetailTrack> = if mostra_faixas {
            self.search_v2
                .as_ref()
                .map(|v| rows_of(&v.tracks.items))
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let mut rails: Vec<fake::Rail> = self
            .search_rails_atuais_com_slugs()
            .into_iter()
            .filter(|(slug, _)| !(mostra_faixas && *slug == "faixas"))
            .map(|(_, rail)| rail)
            .collect();
        if !catalogo && !query.is_empty() {
            for rail in &mut rails {
                rail.cards.retain(|c| {
                    c.title.to_lowercase().contains(&query)
                        || c.subtitle.to_lowercase().contains(&query)
                });
            }
            rails.retain(|r| !r.cards.is_empty());
        }
        let tem_faixas = mostra_faixas && !faixas.is_empty();
        if tem_faixas {
            content = content.child(
                v_flex()
                    .w_full()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(16.0))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                            .child(self.strings.tracks),
                    )
                    .child(self.search_tracks_section(faixas, cx)),
            );
        }
        let vazio = rails.is_empty() && !tem_top_hit && !tem_faixas;
        if vazio && query.is_empty() {
            content
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                        .child("Busque por artistas, álbuns, faixas e playlists."),
                )
                .into_any_element()
        } else if vazio {
            content.child(self.not_found()).into_any_element()
        } else {
            content
                .child(self.rails_owned(rails, cx))
                .into_any_element()
        }
    }

    /// Moldura própria (CSD): 3 zonas — botões de janela do lado do
    /// kwinrc, título "Talune" centralizado na largura da janela e
    /// botão ☰ no lado oposto; no macOS as traffic lights são nativas
    /// em (22, 30) com reserva de 82px.
    fn titlebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mac = cfg!(target_os = "macos");
        let maximizada = window.is_maximized();
        let (esq, dir) = layout_botoes();
        let menu_direita = menu_a_direita(!esq.is_empty(), mac);
        let grupo_esq = grupo_botoes(&esq, maximizada, cx);
        let grupo_dir = grupo_botoes(&dir, maximizada, cx);
        h_flex()
            .id("titlebar")
            .relative()
            .h(px(size::PLAYER_ACTION))
            .w_full()
            .flex_shrink_0()
            .items_center()
            .bg(if mac || cfg!(target_os = "windows") {
                if self.settings.transparency {
                    gpui_kit::rgba(0x00000000)
                } else {
                    gpui_kit::rgba(color::BACKGROUND)
                }
            } else {
                gpui_kit::rgba(color::BACKGROUND)
            })
            .when(mac, |d| d.child(div().w(px(82.0)).flex_shrink_0()))
            .when(!mac, |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .h_full()
                        .flex_shrink_0()
                        // Margem de 6px até a borda fora do Windows.
                        .when(!cfg!(target_os = "windows"), |z| z.pl(px(6.0)).gap(px(4.0)))
                        .when(!menu_direita, |z| z.child(self.botao_menu(cx)))
                        .when(!esq.is_empty(), |z| z.child(grupo_esq)),
                )
            })
            .child({
                // No Windows o arrasto é hit-test nativo (Drag); o
                // app só move/alterna/menu fora dele.
                let arrasto = div()
                    .id("titlebar-drag")
                    .flex_1()
                    .h_full()
                    .window_control_area(gpui_kit::WindowControlArea::Drag);
                #[cfg(not(target_os = "windows"))]
                let arrasto = arrasto
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|_, event: &MouseDownEvent, window, _| {
                            if event.click_count == 2 {
                                window.zoom_window();
                            } else {
                                window.start_window_move();
                            }
                        }),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|_, event: &MouseDownEvent, window, _| {
                            window.show_window_menu(event.position);
                        }),
                    );
                arrasto
            })
            .when(!mac, |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .h_full()
                        .flex_shrink_0()
                        .when(!cfg!(target_os = "windows"), |z| z.pr(px(6.0)))
                        // Respiro de 8px entre o ☰ e o grupo direito.
                        .when(menu_direita && !dir.is_empty(), |z| z.gap(px(8.0)))
                        .when(menu_direita, |z| z.child(self.botao_menu(cx)))
                        .when(!dir.is_empty(), |z| z.child(grupo_dir)),
                )
            })
            .when(mac, |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .h_full()
                        .flex_shrink_0()
                        .pr(px(6.0))
                        .child(self.botao_menu(cx)),
                )
            })
            // Título centralizado na largura da janela, por cima do
            // arrasto: só o texto captura o clique (vai para Home) e
            // o resto da faixa continua arrastando (a caixa em si é
            // Drag no hit-test nativo e não tem handler no app).
            .child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .w_full()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .window_control_area(gpui_kit::WindowControlArea::Drag)
                    .child(
                        div()
                            .id("titlebar-home")
                            .px(px(6.0))
                            .py(px(2.0))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.go_to(View::Home, cx);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                    .child("Talune"),
                            ),
                    ),
            )
    }

    /// Botão ☰ do menu do app: caixa de 46px no Windows, círculo de
    /// 28px estilo Breeze fora dele (mesmo tratamento dos botões).
    fn botao_menu(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        #[cfg(target_os = "windows")]
        {
            div()
                .id("titlebar-menu")
                .w(px(46.0))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .flex_shrink_0()
                .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                .on_prepaint({
                    let w = cx.entity().downgrade();
                    move |bounds, _, cx| {
                        let _ = w.update(cx, |shell, _| {
                            shell.menu_btn_bounds = Some(bounds);
                        });
                    }
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.app_menu_open = !this.app_menu_open;
                    cx.notify();
                }))
                .child(icon_sized("bx-menu", color::TEXT_PRIMARY, 16.0))
                .into_any_element()
        }
        #[cfg(not(target_os = "windows"))]
        {
            div()
                .id("titlebar-menu")
                .w(px(28.0))
                .h(px(28.0))
                .rounded(px(size::RADIUS_PILL))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .flex_shrink_0()
                .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                .active(|st| st.bg(gpui_kit::rgba(color::OVERLAY_PRESSED)))
                .on_prepaint({
                    let w = cx.entity().downgrade();
                    move |bounds, _, cx| {
                        let _ = w.update(cx, |shell, _| {
                            shell.menu_btn_bounds = Some(bounds);
                        });
                    }
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.app_menu_open = !this.app_menu_open;
                    cx.notify();
                }))
                .child(icon_sized("bx-menu", color::TEXT_PRIMARY, 14.0))
                .into_any_element()
        }
    }

    /// Popup do menu do app (o mesmo do Menu Global do Plasma e do
    /// hambúrguer da BarraTitulo do Tauri), ancorado no botão.
    fn app_menu_popup(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let estado = match self.menu_global_estado.lock() {
            Ok(g) => *g,
            Err(p) => *p.into_inner(),
        };
        let left = self
            .menu_btn_bounds
            .map(|b| b.origin.x.as_f32())
            .unwrap_or(8.0);
        // ☰ fica no lado oposto aos botões de janela; com ele à
        // direita o popup ancora a borda direita no botão para não
        // sair da tela.
        let (esq, _) = layout_botoes();
        let menu_direita = menu_a_direita(!esq.is_empty(), cfg!(target_os = "macos"));
        let mut lista = v_flex().w_full().gap(px(2.0));
        for (si, sec) in crate::globalmenu::montar(&estado).iter().enumerate() {
            lista = lista.child(
                div()
                    .px(px(12.0))
                    .pt(if si == 0 { px(6.0) } else { px(10.0) })
                    .pb(px(2.0))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                            .child(tracked_caps(&sec.label)),
                    ),
            );
            for it in &sec.children {
                let acao = crate::globalmenu::acao_de(it.id);
                let mut row = div()
                    .id(format!("app-menu-item-{}", it.id))
                    .px(px(12.0))
                    .py(px(6.0))
                    .rounded(px(size::RADIUS_SM))
                    .flex()
                    .items_center()
                    .gap(px(8.0));
                row = row.child(div().w(px(16.0)).flex_shrink_0().when(
                    it.checked == Some(true),
                    |d| {
                        d.child(
                            div()
                                .w(px(6.0))
                                .h(px(6.0))
                                .rounded(px(999.0))
                                .bg(gpui_kit::rgba(crate::theme::accent_or_brand(cx))),
                        )
                    },
                ));
                row = row.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .line_clamp(1)
                        .overflow_hidden()
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(if it.enabled {
                            color::TEXT_PRIMARY
                        } else {
                            color::TEXT_MUTED
                        }))
                        .child(it.label.clone()),
                );
                if it.enabled
                    && let Some(acao) = acao
                {
                    row = row
                        .cursor_pointer()
                        .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.aplicar_acao_menu_global(acao.clone(), cx);
                            this.app_menu_open = false;
                            cx.notify();
                        }));
                }
                lista = lista.child(row);
            }
        }
        div()
            .id("app-menu-backdrop")
            .absolute()
            .inset_0()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.app_menu_open = false;
                    cx.notify();
                }),
            )
            .child(
                div()
                    .id("app-menu")
                    .absolute()
                    .when(menu_direita, |d| d.right(px(8.0)))
                    .when(!menu_direita, |d| d.left(px(left)))
                    .top(px(size::PLAYER_ACTION + 6.0))
                    .w(px(280.0))
                    .rounded(px(size::RADIUS_MD))
                    .border_1()
                    .border_color(gpui_kit::rgba(color::BORDER))
                    .bg(gpui_kit::rgba(color::SURFACE_OVERLAY))
                    .p(px(4.0))
                    .occlude()
                    .child(lista),
            )
    }

    /// O popover da pílula de qualidade (ancorado nas duas barras, que
    /// só alternam `quality_popover_open`): título com a qualidade atual
    /// e as 4 opções de `AudioQuality::ALL`, com a pedida marcada; o
    /// clique grava `settings.quality` + `quality_shared` e fecha.
    fn quality_popover(&self, cx: &mut Context<Self>) -> impl IntoElement {
        use talune_model::AudioQuality;
        let pedida = crate::play::audio_quality_of(&self.settings.quality);
        let mut lista = v_flex().w_full().gap(px(2.0));
        lista = lista.child(
            div()
                .id("quality-popover-title")
                .px(px(12.0))
                .pt(px(6.0))
                .pb(px(2.0))
                .text_size(px(11.0))
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                .child(format!(
                    "{}: {}",
                    if self.actual_quality.is_none()
                        && self.stream_format.is_none()
                        && self.last_quality.is_some()
                    {
                        self.strings.quality_last
                    } else {
                        self.strings.quality_current
                    },
                    self.quality_label()
                )),
        );
        for q in AudioQuality::ALL {
            let valor: String = match q {
                AudioQuality::Low => "low",
                AudioQuality::High => "high",
                AudioQuality::Lossless => "lossless",
                AudioQuality::HiResLossless => "hi_res",
            }
            .into();
            let marcada = pedida == q;
            let rotulo = if marcada {
                format!("{} ✓", q.label())
            } else {
                q.label().to_string()
            };
            let id = format!("quality-opt-{valor}");
            let gravar = valor.clone();
            lista = lista.child(
                div()
                    .id(id)
                    .px(px(12.0))
                    .py(px(6.0))
                    .rounded(px(size::RADIUS_SM))
                    .cursor_pointer()
                    .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings.quality = gravar.clone();
                        if let Some(shared) = &this.quality_shared
                            && let Ok(mut g) = shared.lock()
                        {
                            *g = crate::play::audio_quality_of(&this.settings.quality);
                        }
                        let _ = this.persist_settings();
                        this.quality_popover_open = false;
                        cx.notify();
                    }))
                    .text_size(px(13.0))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(gpui_kit::rgba(if marcada {
                        crate::theme::accent_or_brand(cx)
                    } else {
                        color::TEXT_SECONDARY
                    }))
                    .child(rotulo),
            );
        }
        div()
            .id("quality-popover-root")
            .absolute()
            .inset_0()
            .child(
                div()
                    .id("quality-popover-backdrop")
                    .absolute()
                    .inset_0()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.quality_popover_open = false;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .id("quality-popover")
                    .absolute()
                    .bottom(px(size::PLAYER_BAR + 12.0))
                    .right(px(16.0))
                    .w(px(240.0))
                    .rounded(px(size::RADIUS_MD))
                    .border_1()
                    .border_color(gpui_kit::rgba(color::BORDER))
                    .bg(gpui_kit::rgba(color::SURFACE_OVERLAY))
                    .p(px(4.0))
                    .occlude()
                    .child(lista),
            )
    }

    /// Ponte da bandeja: aplica a ação de transporte sem janela (mesmo
    /// efeito do menu global). Abrir/Sair pertencem ao `main` (janela e
    /// ciclo de vida) e caem aqui como nada a fazer.
    pub(crate) fn acao_bandeja(&mut self, acao: crate::tray::AcaoBandeja, cx: &mut Context<Self>) {
        use crate::globalmenu::AcaoMenuGlobal as G;
        use crate::tray::AcaoBandeja as B;
        match acao {
            B::AlternarReproducao => self.aplicar_acao_menu_global(G::AlternarReproducao, cx),
            B::Proxima => self.aplicar_acao_menu_global(G::Proxima, cx),
            B::Anterior => self.aplicar_acao_menu_global(G::Anterior, cx),
            B::AbrirJanela | B::SairDoApp => {}
        }
    }

    fn aplicar_acao_menu_global(
        &mut self,
        acao: crate::globalmenu::AcaoMenuGlobal,
        cx: &mut Context<Self>,
    ) {
        use crate::globalmenu::AcaoMenuGlobal as A;
        match acao {
            A::Entrar => {
                if !self.logada() {
                    self.go_to(View::Auth, cx);
                }
            }
            A::Sair => {
                self.finalizar_escuta();
                crate::session::clear_grant();
                self.api = None;
                self.engine = None;
                self.quality_shared = None;
                self.actual_quality = None;
                self.last_quality = None;
                self.actual_quality_shared = None;
                self.quality_popover_open = false;
                self.current_track = None;
                self.selected_track = None;
                self.stream_format = None;
                self.track_covers.clear();
                self.playing = false;
                self.position_secs = 0.0;
                self.reset_lyrics();
                self.contagens = None;
                self.library_stats = None;
                self.sidebar_playlists = Vec::new();
                self.sidebar_recentes = Vec::new();
                self.detail_video_cover = None;
                self.player_video_cover = None;
                self.player_cover_track = None;
                self.refresh_cover_loop(cx);
                self.reset_navigation(View::Auth, cx);
            }
            A::IrPara(rota) => {
                let destino = match rota {
                    "/explore" => View::Explore,
                    "/feed" => View::Feed,
                    "/library" => View::Collection,
                    "/settings" => View::Settings,
                    _ => View::Home,
                };
                self.go_to(destino, cx);
            }
            A::AlternarReproducao => {
                if self.current_track.is_some() {
                    self.toggle_play(cx);
                }
            }
            A::Proxima => {
                if let Some(handle) = &self.engine {
                    handle.send(talune_engine::Command::Next);
                }
            }
            A::Anterior => {
                if let Some(handle) = &self.engine {
                    handle.send(talune_engine::Command::Prev);
                }
            }
            A::AlternarBarraLateral => {
                self.settings.sidebar_recolhida = !self.settings.sidebar_recolhida;
                let _ = self.persist_settings();
            }
        }
        cx.notify();
    }

    fn recarregar_contagens(&mut self) {
        self.contagens = carregar_contagens(self.settings.locale);
    }

    fn load_real(&mut self, cx: &mut Context<Self>) {
        self.recarregar_contagens();
        // A última reprodução volta do banco da conta (retrato completo
        // com posição e fila, sem autoplay) ao abrir a biblioteca.
        self.abrir_library(cx);
        self.sync_player_cover(cx);
        let Some(api) = self.api.clone() else {
            return;
        };
        self.feed_data = None;
        self.feed_failed = None;
        self.carregar_feed(cx);
        let load = crate::runtime::spawn(async move { api.home().await });
        self._home_task = Some(cx.spawn(async move |this, cx| match load.await {
            Ok(Ok(shelves)) => {
                let rails = fake::rails_from_shelves(shelves);
                if !rails.is_empty() {
                    let _ = this.update(cx, |shell, cx| {
                        shell.rails = rails;
                        shell.rails_real = true;
                        cx.notify();
                    });
                }
            }
            Ok(Err(error)) => {
                log::warn!("home TIDAL falhou; mantendo trilhos falsos: {error}")
            }
            Err(error) => {
                log::warn!("home TIDAL falhou; mantendo trilhos falsos: {error}")
            }
        }));
    }

    fn start_login(&mut self, cx: &mut Context<Self>) {
        if self.auth_busy {
            return;
        }
        self.auth_busy = true;
        self.auth_error = None;
        cx.notify();
        let begin = crate::runtime::spawn(crate::session::device_begin());
        cx.spawn(async move |this, cx| {
            match begin.await {
                Ok(Ok((code, cancel))) => {
                    let _ = this.update(cx, |shell, cx| {
                        shell.auth_deadline = Some(
                            std::time::Instant::now()
                                + std::time::Duration::from_secs(code.expires_in),
                        );
                        if let Err(error) = open::that(&code.verification_uri_complete) {
                            shell.auth_error = Some(format!(
                                "Não abri o navegador ({error}). Abra: {}",
                                code.verification_uri_complete
                            ));
                        }
                        shell.auth_code = Some(code.clone());
                        shell.auth_cancel = Some(cancel.clone());
                        cx.notify();
                        // O poll roda numa thread (block_on fora da UI).
                        let (tx, rx) = async_channel::bounded::<Result<(), String>>(1);
                        let rx_cancel = cancel.subscribe();
                        std::thread::spawn(move || {
                            let result = crate::runtime::runtime()
                                .block_on(crate::session::device_finish(code, rx_cancel))
                                .map(|_| ())
                                .map_err(|e| e.to_string());
                            let _ = tx.try_send(result);
                        });
                        shell._auth_task =
                            Some(cx.spawn(async move |this, cx| match rx.recv().await {
                                Ok(Ok(())) => {
                                    let _ = this.update(cx, |shell, cx| {
                                        shell.auth_busy = false;
                                        shell.auth_code = None;
                                        shell.api = crate::session::restore_api();
                                        shell.load_real(cx);
                                        shell.go_to(View::Home, cx);
                                        cx.notify();
                                    });
                                }
                                Ok(Err(error)) => {
                                    let _ = this.update(cx, |shell, cx| {
                                        shell.auth_busy = false;
                                        shell.auth_error = Some(error);
                                        cx.notify();
                                    });
                                }
                                Err(_) => {}
                            }));
                        // Tick de 1s para a contagem regressiva.
                        let (tick_tx, tick_rx) = async_channel::bounded::<()>(1);
                        std::thread::spawn(move || {
                            loop {
                                std::thread::sleep(std::time::Duration::from_secs(1));
                                if tick_tx.try_send(()).is_err() {
                                    break;
                                }
                            }
                        });
                        cx.spawn(async move |this, cx| {
                            while tick_rx.recv().await.is_ok() {
                                let alive = this
                                    .update(cx, |shell, cx| {
                                        let alive = shell.auth_code.is_some();
                                        if alive {
                                            cx.notify();
                                        }
                                        alive
                                    })
                                    .unwrap_or(false);
                                if !alive {
                                    break;
                                }
                            }
                        })
                        .detach();
                    });
                }
                Ok(Err(error)) => {
                    let _ = this.update(cx, |shell, cx| {
                        shell.auth_busy = false;
                        shell.auth_error = Some(error.to_string());
                        cx.notify();
                    });
                }
                Err(error) => {
                    let _ = this.update(cx, |shell, cx| {
                        shell.auth_busy = false;
                        shell.auth_error = Some(error.to_string());
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }

    fn auth(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut content = v_flex()
            .w_full()
            .items_center()
            .gap(px(16.0))
            .pt(px(48.0))
            .child(icon_sized(
                "simbolo",
                crate::theme::accent_or_brand(cx),
                28.0,
            ))
            .child(self.page_title("Entrar no TIDAL"));
        if let Some(code) = &self.auth_code {
            let remaining = self
                .auth_deadline
                .map(|d| {
                    d.saturating_duration_since(std::time::Instant::now())
                        .as_secs()
                })
                .unwrap_or(0);
            content = content
                .child(
                    div()
                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                        .child("Confira no navegador e confirme este código:"),
                )
                .child(
                    div()
                        .text_size(px(32.0))
                        .font_weight(gpui_kit::FontWeight::BOLD)
                        .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                        .child(code.user_code.clone()),
                )
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                        .child(code.verification_uri_complete.clone()),
                )
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                        .child(format!(
                            "Expira em {}:{:02} — aguardando você confirmar…",
                            remaining / 60,
                            remaining % 60
                        )),
                )
                .child(
                    h_flex()
                        .gap(px(8.0))
                        .child(
                            div()
                                .id("auth-open")
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(code) = &this.auth_code
                                        && let Err(error) =
                                            open::that(&code.verification_uri_complete)
                                    {
                                        this.auth_error = Some(format!(
                                            "Não abri o navegador ({error}). Abra: {}",
                                            code.verification_uri_complete
                                        ));
                                        cx.notify();
                                    }
                                }))
                                .child(crate::ui::botao(
                                    "auth-open-inner",
                                    "Abrir página",
                                    crate::ui::BotaoVariante::Primario,
                                )),
                        )
                        .child(
                            div()
                                .id("auth-cancel")
                                .px(px(16.0))
                                .py(px(8.0))
                                .rounded(px(8.0))
                                .border_1()
                                .border_color(gpui_kit::rgba(color::BORDER))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(cancel) = &this.auth_cancel {
                                        cancel.send_replace(true);
                                    }
                                    this.auth_code = None;
                                    this.auth_busy = false;
                                    cx.notify();
                                }))
                                .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                .child("Cancelar"),
                        ),
                );
        } else if self.auth_busy {
            content = content.child(
                div()
                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                    .child("Gerando código…"),
            );
        } else {
            content = content
                .child(
                    div()
                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                        .child("Abra o link, confirme o código e volte — a sessão fica guardada no cofre do sistema."),
                )
                .child(
                    div()
                        .id("start-login")
                        .px(px(20.0))
                        .py(px(10.0))
                        .rounded(px(size::RADIUS_MD))
                        .cursor_pointer()
                        .bg(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                        .text_color(gpui_kit::rgba(color::BACKGROUND))
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .on_click(cx.listener(|this, _, _, cx| this.start_login(cx)))
                        .child("Entrar com código"),
                );
        }
        if let Some(error) = &self.auth_error {
            content = content.child(
                div()
                    .text_color(gpui_kit::rgba(0xFF5A5FFF))
                    .child(error.clone()),
            );
        }
        content
    }

    fn mixes(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut content = v_flex()
            .w_full()
            .gap(px(24.0))
            .child(self.page_title(self.strings.mixes));
        if self.mixes_rails.is_empty() {
            content = content.child(
                div()
                    .text_size(px(14.0))
                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                    .child(self.strings.mixes_empty),
            );
        } else {
            content = content.child(self.rails_owned(self.mixes_rails.clone(), cx));
        }
        content
    }

    fn uploads(&self) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap(px(16.0))
            .child(self.page_title(self.strings.search_uploads))
            .child(
                div()
                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                    .child(self.strings.uploads_empty),
            )
    }

    fn videos(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut content = v_flex()
            .w_full()
            .gap(px(24.0))
            .child(self.page_title(self.strings.search_videos));
        let rails: Vec<fake::Rail> = self
            .rails
            .iter()
            .filter_map(|r| {
                let cards: Vec<fake::Card> = r
                    .cards
                    .iter()
                    .filter(|c| c.tipo == fake::CardTipo::Video)
                    .cloned()
                    .collect();
                if cards.is_empty() {
                    None
                } else {
                    Some(fake::Rail {
                        title: r.title.clone(),
                        cards,
                    })
                }
            })
            .collect();
        // Ponto de entrada mínimo do clipe (só dev, com arquivo de stub):
        // a UI nunca cita a variável — o stub a lê fora daqui.
        if cfg!(debug_assertions) && crate::clip_source::StubClipSource::arquivo_dev().is_some() {
            content = content.child(
                div()
                    .id("videos-abrir-clipe")
                    .cursor_pointer()
                    .px(px(16.0))
                    .py(px(8.0))
                    .rounded(px(8.0))
                    .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                    .text_size(px(14.0))
                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                    .on_click(cx.listener(|shell, _, _, cx| {
                        let titulo = shell.strings.clip_title.to_string();
                        shell.abrir_clipe("dev".into(), titulo, cx);
                    }))
                    .child(self.strings.clip_open.to_string()),
            );
        }
        if rails.is_empty() {
            content = content.child(
                div()
                    .text_size(px(14.0))
                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                    .child(self.strings.videos_empty),
            );
        } else {
            content = content.child(self.rails_owned(rails, cx));
        }
        content
    }

    /// Abre o clipe do vídeo: resolve a fonte, pausa o motor e sonda a
    /// mídia fora da UI. Falha antes ou durante a abertura deixa tudo
    /// como estava (motor e tela).
    fn abrir_clipe(&mut self, video_id: String, titulo: String, cx: &mut Context<Self>) {
        // Um clipe por vez: abertura em curso ignora novo pedido, e o
        // mesmo clipe aberto também.
        if self.clipe_abrindo {
            return;
        }
        if matches!(&self.view, View::Clip { video_id: atual, .. } if atual == &video_id) {
            return;
        }
        let fonte = match crate::clip_source::StubClipSource.resolve(&video_id) {
            Ok(fonte) => fonte,
            Err(_) => return,
        };
        // Troca de clipe: solta o mostrador velho sem tocar no motor.
        if self.clipe.is_some() {
            self.soltar_mostrador_do_clipe(cx);
        }
        let (politica, pausar) = match self.clipe_audio.take() {
            // Troca de clipe: a política original segue valendo.
            Some(politica) => (politica, false),
            None => crate::clip_audio::ClipAudioPolicy::entrar(self.playing),
        };
        if pausar {
            if let Some(motor) = &self.engine {
                motor.send(talune_engine::Command::Pause);
            }
            self.playing = false;
            cx.notify();
        }
        self.clipe_abrindo = true;
        // A sonda bloqueia: vai no pool de bloqueio, fora dos workers.
        let abertura = crate::runtime::runtime().spawn_blocking(move || {
            match crate::clip_audio::abrir_saida_do_clipe() {
                Ok(saida) => talune_clip::Clip::open_com_saida(&fonte, saida),
                Err(_) => talune_clip::Clip::open(&fonte),
            }
        });
        cx.spawn(async move |vista, cx| {
            let aberto = abertura.await;
            let _ = vista.update(cx, |shell, cx| {
                shell.clipe_abrindo = false;
                match aberto {
                    Ok(Ok(clip)) => shell.mostrar_clipe(clip, politica, video_id, titulo, cx),
                    // Abertura falhou (ou cancelou): o motor volta ao
                    // estado guardado e a tela nem troca.
                    _ => {
                        if politica.retomar_na_saida() {
                            if let Some(motor) = &shell.engine {
                                motor.send(talune_engine::Command::Resume);
                            }
                            shell.playing = true;
                        }
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    /// Mostra o clipe aberto: cria o mostrador, assina os eventos e navega.
    /// Troca de clipe substitui a vista em vez de empilhar.
    fn mostrar_clipe(
        &mut self,
        clip: talune_clip::Clip,
        politica: crate::clip_audio::ClipAudioPolicy,
        video_id: String,
        titulo: String,
        cx: &mut Context<Self>,
    ) {
        let vista = crate::clip_view::ClipView::new(clip, cx);
        let volume = self.volume;
        vista.update(cx, |vista, _| vista.set_volume(volume));
        cx.subscribe(
            &vista,
            |shell: &mut Shell,
             _vista: Entity<crate::clip_view::ClipView>,
             evento: &crate::clip_view::ClipViewEvent,
             cx: &mut Context<Shell>| {
                match evento {
                    // Erro do clipe: volta ao estado anterior (motor + tela).
                    crate::clip_view::ClipViewEvent::Erro(detalhe) => {
                        log::warn!("clipe falhou, voltando à música: {detalhe}");
                        shell.fechar_clipe(true, cx);
                        shell.go_back(cx);
                    }
                    crate::clip_view::ClipViewEvent::Fim => {}
                    // O slider do clipe vira o volume único da UI.
                    crate::clip_view::ClipViewEvent::Volume(fracao) => {
                        shell.volume = fracao.clamp(0.0, 1.0);
                        if shell.volume > 0.0 {
                            shell.prev_volume = shell.volume;
                        }
                        if let Some(motor) = &shell.engine {
                            motor.send(talune_engine::Command::SetVolume(shell.volume));
                        }
                        cx.notify();
                    }
                }
            },
        )
        .detach();
        // Troca de clipe mantém a política original (nunca sobrescreve).
        if self.clipe_audio.is_none() {
            self.clipe_audio = Some(politica);
        }
        self.clipe = Some(vista);
        if matches!(self.view, View::Clip { .. }) {
            self.view = View::Clip { video_id, titulo };
            self.after_navigate(cx);
        } else {
            self.go_to(View::Clip { video_id, titulo }, cx);
        }
    }

    /// Fecha o clipe: solta o mostrador (texturas para `drop_image`) e,
    /// com `restaurar_motor`, devolve o motor ao estado guardado.
    fn fechar_clipe(&mut self, restaurar_motor: bool, cx: &mut Context<Self>) {
        self.soltar_mostrador_do_clipe(cx);
        let politica = self.clipe_audio.take();
        if restaurar_motor && politica.is_some_and(|p| p.retomar_na_saida()) {
            if let Some(motor) = &self.engine {
                motor.send(talune_engine::Command::Resume);
            }
            self.playing = true;
            cx.notify();
        }
    }

    /// Solta o mostrador do clipe e suas texturas, sem tocar no motor nem
    /// na política (a troca de clipe usa isto; o resto usa `fechar_clipe`).
    fn soltar_mostrador_do_clipe(&mut self, cx: &mut Context<Self>) {
        if let Some(vista) = self.clipe.take() {
            let soltos = vista.update(cx, |vista, _| vista.aposentar_quadros());
            for quadro in soltos {
                cx.drop_image(quadro, None);
            }
        }
    }

    /// A tela do clipe: cabeçalho ("Clipe" + voltar) e o mostrador.
    fn tela_clipe(&self, titulo: &str, cx: &mut Context<Self>) -> impl IntoElement {
        // O volume único da UI vale para o clipe: propaga a cada pintura.
        if let Some(vista) = &self.clipe {
            let volume = self.volume;
            vista.update(cx, |vista, _| vista.set_volume(volume));
        }
        v_flex()
            .w_full()
            .gap(px(16.0))
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .gap(px(12.0))
                    .child(
                        div()
                            .id("clip-voltar")
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .cursor_pointer()
                            .on_click(cx.listener(|shell, _, _, cx| {
                                shell.go_back(cx);
                            }))
                            .child(icon("bx-chevron-left", color::TEXT_SECONDARY))
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                    .child(self.strings.clip_back.to_string()),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .font_weight(gpui_kit::FontWeight::MEDIUM)
                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                            .child(tracked_caps(self.strings.clip_title)),
                    ),
            )
            .child(self.page_title(titulo))
            .child(
                div()
                    .w_full()
                    .flex_1()
                    .min_h(px(360.0))
                    .when_some(self.clipe.clone(), |area, vista| area.child(vista)),
            )
    }

    fn load_activity(&mut self, cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else {
            return;
        };
        let load = crate::runtime::spawn(async move { api.recently_played(50).await });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(itens)) = load.await {
                let itens = montar_atividade(itens);
                let _ = this.update(cx, |shell, cx| {
                    shell.activity_items = itens;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn activity(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut content = v_flex()
            .w_full()
            .gap(px(24.0))
            .child(self.page_title("Atividade"));
        if self.activity_items.is_empty() {
            return content
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                        .child("Nenhuma atividade ainda."),
                )
                .into_any_element();
        }
        let mut atual: Option<String> = None;
        for (data, item) in &self.activity_items {
            if atual.as_deref() != Some(data.as_str()) {
                atual = Some(data.clone());
                content = content.child(
                    div()
                        .pt(px(8.0))
                        .text_size(px(11.0))
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                        .child(tracked_caps(data)),
                );
            }
            content = content.child(self.sidebar_recent_row(item, cx));
        }
        content.into_any_element()
    }

    fn profile(&self) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap(px(16.0))
            .child(self.page_title("Perfil"))
            .child(
                div()
                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                    .child("Conta, plano e dispositivos da sua assinatura TIDAL."),
            )
    }

    fn carregar_creditos_detalhe(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.detail_album_id else {
            return;
        };
        let Some(api) = self.api.clone() else {
            return;
        };
        let titulo = match &self.view {
            View::Detail { title, .. } => title.clone(),
            _ => String::new(),
        };
        let load =
            crate::runtime::spawn(
                async move { api.album_credits(talune_model::AlbumId(id)).await },
            );
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(creditos)) = load.await {
                let lines: Vec<String> = creditos
                    .iter()
                    .map(|c| match &c.role {
                        Some(role) => format!("{} — {}", c.name, role),
                        None => c.name.clone(),
                    })
                    .collect();
                let _ = this.update(cx, |shell, cx| {
                    shell.credits_title = titulo;
                    shell.credits_lines = lines;
                    shell.go_to(View::Credits, cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn credits(&self) -> impl IntoElement {
        let mut content = v_flex()
            .w_full()
            .gap(px(24.0))
            .child(self.page_title(&self.credits_title));
        if self.credits_lines.is_empty() {
            content = content.child(
                div()
                    .text_size(px(14.0))
                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                    .child("Nada para mostrar."),
            );
        } else {
            let mut linhas = v_flex().w_full();
            for linha in &self.credits_lines {
                linhas = linhas.child(
                    div()
                        .py(px(8.0))
                        .border_b_1()
                        .border_color(gpui_kit::rgba(color::BORDER))
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                        .child(linha.clone()),
                );
            }
            content = content.child(linhas);
        }
        content
    }

    fn not_found(&self) -> impl IntoElement {
        v_flex()
            .w_full()
            .items_center()
            .gap(px(12.0))
            .pt(px(48.0))
            .child(self.page_title("Página não encontrada"))
            .child(
                div()
                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                    .child("Este endereço não existe no Talune."),
            )
    }

    fn all_grid(&self, title: &str, cx: &mut Context<Self>) -> impl IntoElement {
        let cards: Vec<fake::Card> = self
            .detail_disco
            .iter()
            .find(|secao| secao.titulo == title)
            .map(|secao| secao.cards.clone())
            .unwrap_or_else(|| self.rails.iter().flat_map(|r| r.cards.clone()).collect());
        let rails: Vec<fake::Rail> = vec![fake::Rail {
            title: title.to_string(),
            cards,
        }];
        v_flex()
            .w_full()
            .gap(px(24.0))
            .child(self.page_title(title))
            .child(self.rails_owned(rails, cx))
    }

    fn settings_section(
        &self,
        titulo: &str,
        descricao: &str,
        conteudo: impl IntoElement,
    ) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap(px(12.0))
            .child(
                v_flex()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_size(px(16.0))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                            .child(titulo.to_string()),
                    )
                    .when(!descricao.is_empty(), |d| {
                        d.child(
                            div()
                                .max_w(px(480.0))
                                .text_size(px(14.0))
                                .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                .child(descricao.to_string()),
                        )
                    }),
            )
            .child(conteudo)
    }

    fn settings_row(
        &self,
        titulo: &str,
        descricao: &str,
        controle: impl IntoElement,
    ) -> impl IntoElement {
        h_flex()
            .w_full()
            .items_center()
            .gap(px(12.0))
            .py(px(12.0))
            .border_b_1()
            .border_color(gpui_kit::rgba(color::BORDER))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(gpui_kit::FontWeight::MEDIUM)
                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                            .child(titulo.to_string()),
                    )
                    .when(!descricao.is_empty(), |d| {
                        d.child(
                            div()
                                .text_size(px(12.0))
                                .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                .child(descricao.to_string()),
                        )
                    }),
            )
            .child(controle)
    }

    fn settings_row_wide(
        &self,
        titulo: &str,
        descricao: &str,
        controle: impl IntoElement,
    ) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap(px(8.0))
            .py(px(12.0))
            .border_b_1()
            .border_color(gpui_kit::rgba(color::BORDER))
            .child(
                v_flex()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(gpui_kit::FontWeight::MEDIUM)
                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                            .child(titulo.to_string()),
                    )
                    .when(!descricao.is_empty(), |d| {
                        d.child(
                            div()
                                .text_size(px(12.0))
                                .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                .child(descricao.to_string()),
                        )
                    }),
            )
            .child(controle)
    }

    fn settings_switch(
        &self,
        id: &str,
        ligado: bool,
        cx: &mut Context<Self>,
        acao: impl Fn(&mut Shell, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id.to_string())
            .relative()
            .w(px(36.0))
            .h(px(16.0))
            .flex_shrink_0()
            .rounded(px(999.0))
            .border_1()
            .border_color(gpui_kit::rgba(if ligado {
                crate::theme::accent_or_brand(cx)
            } else {
                color::BORDER
            }))
            .bg(gpui_kit::rgba(if ligado {
                color::accent_tint(crate::theme::accent_or_brand(cx))
            } else {
                color::SURFACE_RAISED
            }))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| acao(this, cx)))
            .child(
                div()
                    .absolute()
                    .top(px(2.0))
                    .left(if ligado { px(18.0) } else { px(2.0) })
                    .w(px(12.0))
                    .h(px(12.0))
                    .rounded(px(999.0))
                    .bg(gpui_kit::rgba(if ligado {
                        crate::theme::accent_or_brand(cx)
                    } else {
                        color::TEXT_SECONDARY
                    })),
            )
    }

    /// Botão pequeno de linha de Ajustes (colar/limpar, conectar).
    fn settings_button(
        &self,
        id: &'static str,
        rotulo: &str,
        cx: &mut Context<Self>,
        acao: impl Fn(&mut Shell, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .px(px(10.0))
            .py(px(4.0))
            .rounded(px(size::RADIUS_MD))
            .border_1()
            .border_color(gpui_kit::rgba(color::BORDER))
            .bg(gpui_kit::rgba(color::SURFACE_RAISED))
            .cursor_pointer()
            .hover(|st| st.bg(gpui_kit::rgba(color::SURFACE_OVERLAY)))
            .on_click(cx.listener(move |this, _, _, cx| acao(this, cx)))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                    .child(rotulo.to_string()),
            )
    }

    fn settings_segmented(
        &self,
        prefixo: &str,
        opcoes: &[&str],
        selecionado: usize,
        cx: &mut Context<Self>,
        acao: AcaoIndice,
    ) -> impl IntoElement {
        let mut linha = h_flex().flex_wrap().gap(px(4.0));
        for (i, rotulo) in opcoes.iter().enumerate() {
            let marcado = i == selecionado;
            let acao_op = acao.clone();
            linha = linha.child(
                div()
                    .id(format!("{prefixo}-{i}"))
                    .px(px(8.0))
                    .py(px(4.0))
                    .rounded(px(size::RADIUS_MD))
                    .border_1()
                    .border_color(gpui_kit::rgba(if marcado {
                        crate::theme::accent_or_brand(cx)
                    } else {
                        color::BORDER
                    }))
                    .bg(gpui_kit::rgba(if marcado {
                        color::accent_tint(crate::theme::accent_or_brand(cx))
                    } else {
                        color::SURFACE_RAISED
                    }))
                    .cursor_pointer()
                    .when(!marcado, |d| {
                        d.hover(|st| st.bg(gpui_kit::rgba(color::SURFACE_OVERLAY)))
                    })
                    .on_click(cx.listener(move |this, _, _, cx| acao_op(this, cx, i)))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(gpui_kit::FontWeight::MEDIUM)
                            .text_color(gpui_kit::rgba(if marcado {
                                color::TEXT_PRIMARY
                            } else {
                                color::TEXT_SECONDARY
                            }))
                            .child(rotulo.to_string()),
                    ),
            );
        }
        linha
    }

    /// Trilho discreto de Ajustes com uma parada por rótulo (o slider do
    /// teto do cache): o clique numa parada ou no trilho e o arrasto
    /// mudam o passo; a parada atual vai destacada e o valor corrente
    /// sai à direita. Mesmo molde de arrasto do trilho do volume.
    fn settings_slider_stops(
        &self,
        prefixo: &str,
        rotulos: &[&str],
        selecionado: usize,
        cx: &mut Context<Self>,
        acao: AcaoIndice,
    ) -> impl IntoElement {
        let pontos = rotulos.len().max(2);
        let atual = selecionado.min(pontos - 1);
        let fracao = atual as f32 / (pontos - 1) as f32;
        let fraca = cx.entity().downgrade();
        // Rótulos clicáveis sob o trilho (a parada atual destacada).
        let mut paradas = h_flex().w_full();
        for (i, rotulo) in rotulos.iter().enumerate() {
            let marcado = i == atual;
            let acao_rotulo = acao.clone();
            paradas = paradas.child(
                div()
                    .id(format!("{prefixo}-rotulo-{i}"))
                    .flex_1()
                    .flex()
                    .justify_center()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.aplicar_passo_capas_por_acao(&acao_rotulo, i, cx);
                    }))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .font_weight(gpui_kit::FontWeight::MEDIUM)
                            .text_color(gpui_kit::rgba(if marcado {
                                color::TEXT_PRIMARY
                            } else {
                                color::TEXT_SECONDARY
                            }))
                            .child(rotulo.to_string()),
                    ),
            );
        }
        // Trilho com as paradas sobre a linha (só visuais: o clique e o
        // arrasto passam pelo trilho, como no volume).
        let mut trilho = div()
            .id(format!("{prefixo}-trilho"))
            .w_full()
            .h(px(16.0))
            .flex()
            .items_center()
            .cursor_pointer()
            .relative()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, evento: &MouseDownEvent, _, cx| {
                    this.limite_capas_arrastando = true;
                    if let Some(faixa) = this.limite_capas_bounds
                        && faixa.size.width.as_f32() > 0.0
                    {
                        let passo = this.passo_capas_em(faixa, evento.position, pontos);
                        this.aplicar_passo_capas(passo, cx);
                    } else {
                        cx.notify();
                    }
                }),
            )
            .on_drag(LimiteCapasDrag, |_, _, _, cx| cx.new(|_| SliderDragGhost))
            .on_drag_move(cx.listener(
                move |this, evento: &DragMoveEvent<LimiteCapasDrag>, _, cx| {
                    if this.limite_capas_arrastando
                        && let Some(faixa) = this.limite_capas_bounds
                        && faixa.size.width.as_f32() > 0.0
                    {
                        let passo = this.passo_capas_em(faixa, evento.event.position, pontos);
                        this.aplicar_passo_capas(passo, cx);
                    }
                },
            ))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, cx| {
                    this.encerrar_arrasto_capas(cx);
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, cx| {
                    this.encerrar_arrasto_capas(cx);
                }),
            )
            .on_prepaint(move |faixa, _, cx| {
                let _ = fraca.update(cx, |shell, _| {
                    shell.limite_capas_bounds = Some(faixa);
                });
            })
            .child(
                div()
                    .w_full()
                    .h(px(4.0))
                    .rounded(px(999.0))
                    .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                    .child(
                        div()
                            .w(relative(fracao))
                            .h(px(4.0))
                            .rounded(px(999.0))
                            .bg(gpui_kit::rgba(crate::theme::accent_or_brand(cx))),
                    ),
            );
        for i in 0..pontos {
            let marcado = i == atual;
            let centro = i as f32 / (pontos - 1) as f32;
            let lado = if marcado { 12.0 } else { 8.0 };
            trilho = trilho.child(
                div()
                    .absolute()
                    .left(relative(centro))
                    .top(px((16.0 - lado) / 2.0))
                    .ml(px(-lado / 2.0))
                    .w(px(lado))
                    .h(px(lado))
                    .rounded(px(999.0))
                    .bg(gpui_kit::rgba(if marcado {
                        crate::theme::accent_or_brand(cx)
                    } else {
                        color::TEXT_SECONDARY
                    })),
            );
        }
        h_flex()
            .w_full()
            .items_center()
            .gap(px(12.0))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.0))
                    .child(trilho)
                    .child(paradas),
            )
            .child(
                div()
                    .text_size(px(14.0))
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                    .child(rotulos[atual].to_string()),
            )
    }

    /// Aplica o passo do slider pelo `AcaoIndice` da fileira (o clique
    /// nas paradas/rótulos passa por aqui; trilho e arrasto chamam
    /// [`Shell::aplicar_passo_capas`] direto).
    fn aplicar_passo_capas_por_acao(
        &mut self,
        acao: &AcaoIndice,
        passo: usize,
        cx: &mut Context<Self>,
    ) {
        let acao = acao.clone();
        acao(self, cx, passo);
    }

    fn settings_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let logada = self.logada();
        // Sem chave embutida no build, a seção do last.fm some da tela.
        let lastfm_tem_chave = crate::lastfm_auth::embedded_credentials().is_some();
        let lastfm_titulo = match &self.lastfm.session_user {
            Some(usuario) => format!("{}{usuario}", self.strings.lastfm_connected_as),
            None => "—".into(),
        };
        let valor_conta = div()
            .text_size(px(12.0))
            .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
            .child(if logada {
                "Conectado"
            } else {
                "Não conectado"
            });
        let dispositivo_atual = self
            .audio_devices
            .iter()
            .find(|(id, _)| *id == self.settings.audio_device)
            .map(|(_, nome)| nome.clone())
            .unwrap_or_else(|| "Padrão do sistema (compartilhado)".into());
        // Orçamento único, dividido: o uso soma as duas espécies.
        let uso_capas = match &self.dirs {
            Some(dirs) => crate::cover_cache::tamanho_legivel(
                crate::cover_cache::tamanho_atual(&dirs.video_cover_cache_dir())
                    + crate::still_cover_cache::tamanho_atual(&dirs.still_cover_cache_dir()),
            ),
            None => "—".to_string(),
        };
        let acao_qualidade: AcaoIndice =
            Arc::new(|this: &mut Shell, cx: &mut Context<Shell>, idx: usize| {
                let valores = ["low", "high", "lossless", "hi_res"];
                this.settings.quality = valores[idx.min(3)].into();
                if let Some(q) = &this.quality_shared
                    && let Ok(mut g) = q.lock()
                {
                    *g = crate::play::audio_quality_of(&this.settings.quality);
                }
                let _ = this.persist_settings();
                cx.notify();
            });
        let acao_crossfade: AcaoIndice =
            Arc::new(|this: &mut Shell, cx: &mut Context<Shell>, idx: usize| {
                let valores = [0u8, 3, 6, 12];
                this.settings.crossfade_secs = valores[idx.min(3)];
                if let Some(handle) = &this.engine {
                    handle.send(talune_engine::Command::SetCrossfade(f32::from(
                        this.settings.crossfade_secs,
                    )));
                }
                let _ = this.persist_settings();
                cx.notify();
            });
        let acao_tocador: AcaoIndice =
            Arc::new(|this: &mut Shell, cx: &mut Context<Shell>, idx: usize| {
                this.settings.player_mode = if idx == 1 {
                    "completa".into()
                } else {
                    "compacta".into()
                };
                let _ = this.persist_settings();
                cx.notify();
            });
        let acao_limite_capas: AcaoIndice =
            Arc::new(|this: &mut Shell, cx: &mut Context<Shell>, idx: usize| {
                this.aplicar_passo_capas(idx, cx);
            });
        let acao_idioma: AcaoIndice =
            Arc::new(|this: &mut Shell, cx: &mut Context<Shell>, idx: usize| {
                let locales = [
                    crate::settings::Locale::PtBr,
                    crate::settings::Locale::En,
                    crate::settings::Locale::Es,
                ];
                let proximo = locales[idx.min(2)];
                this.settings.locale = proximo;
                this.strings = i18n::rail(proximo);
                this.locale_name = i18n::locale_name(proximo).into();
                this.carregar_home(cx);
                let _ = this.persist_settings();
                cx.notify();
            });
        div()
            .w_full()
            .flex()
            .justify_center()
            .child(
                v_flex()
                    .w_full()
                    .max_w(px(760.0))
                    .gap(px(24.0))
                    .child(
                        div()
                            .text_size(px(20.0))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                            .child(self.strings.settings),
                    )
                    .child(self.settings_section(
                        "Conta",
                        if logada {
                            "Perfil conectado neste aparelho."
                        } else {
                            "Nenhuma conta conectada neste aparelho."
                        },
                        v_flex()
                            .w_full()
                            .child(self.settings_row(
                                "Conta",
                                "Conta conectada ao TIDAL neste aparelho.",
                                valor_conta,
                            ))
                            .when(logada, |d| {
                                d.child(self.settings_row(
                                    "Sair",
                                    "A sessão deste aparelho será encerrada.",
                                    div()
                                        .id("settings-logout")
                                        .px(px(10.0))
                                        .py(px(4.0))
                                        .rounded(px(size::RADIUS_MD))
                                        .border_1()
                                        .border_color(gpui_kit::rgba(color::DANGER))
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.finalizar_escuta();
                                            crate::session::clear_grant();
                                            this.api = None;
                                            this.engine = None;
                                            this.quality_shared = None;
                                            this.actual_quality = None;
                                            this.last_quality = None;
                                            this.actual_quality_shared = None;
                                            this.quality_popover_open = false;
                                            this.current_track = None;
                                            this.selected_track = None;
                                            this.stream_format = None;
                                            this.track_covers.clear();
                                            this.playing = false;
                                            this.position_secs = 0.0;
                                            this.reset_lyrics();
                                            this.contagens = None;
                                            this.library_stats = None;
                                            this.sidebar_playlists = Vec::new();
                                            this.sidebar_recentes = Vec::new();
                                            this.detail_video_cover = None;
                                            this.player_video_cover = None;
                                            this.player_cover_track = None;
                                            this.refresh_cover_loop(cx);
                                            this.reset_navigation(View::Auth, cx);
                                            cx.notify();
                                        }))
                                        .child(
                                            div()
                                                .text_size(px(12.0))
                                                .text_color(gpui_kit::rgba(color::DANGER))
                                                .child("Sair"),
                                        ),
                                ))
                            }),
                    ))
                    .child(self.settings_section(
                        "Áudio",
                        "Qualidade de reprodução e saída de áudio.",
                        v_flex()
                            .w_full()
                            .child(self.settings_row(
                                "Qualidade de reprodução",
                                "O formato entregue aparece quando a reprodução começa.",
                                self.settings_segmented(
                                    "quality",
                                    &["LOW", "HIGH", "LOSSLESS", "HI-RES"],
                                    match self.settings.quality.as_str() {
                                        "low" => 0,
                                        "high" => 1,
                                        "hi_res" => 3,
                                        _ => 2,
                                    },
                                    cx,
                                    acao_qualidade,
                                ),
                            ))
                            .child(self.settings_row(
                                "Crossfade",
                                "Transição gradual entre uma faixa e outra.",
                                self.settings_segmented(
                                    "crossfade",
                                    &["Desligado", "3s", "6s", "12s"],
                                    match self.settings.crossfade_secs {
                                        3 => 1,
                                        6 => 2,
                                        12 => 3,
                                        _ => 0,
                                    },
                                    cx,
                                    acao_crossfade,
                                ),
                            ))
                            .child(self.settings_row_wide(
                                "Saída de áudio",
                                "Dispositivo de saída do áudio. Trocar aposenta o motor atual; a próxima reprodução sobe no novo.",
                                div()
                                    .id("cycle-audio-device")
                                    .max_w(px(340.0))
                                    .px(px(10.0))
                                    .py(px(6.0))
                                    .rounded(px(size::RADIUS_MD))
                                    .border_1()
                                    .border_color(gpui_kit::rgba(color::BORDER))
                                    .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                                    .cursor_pointer()
                                    .hover(|st| {
                                        st.bg(gpui_kit::rgba(color::SURFACE_OVERLAY))
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if !this.audio_devices.is_empty() {
                                            let atual = this
                                                .audio_devices
                                                .iter()
                                                .position(|(id, _)| {
                                                    *id == this.settings.audio_device
                                                })
                                                .unwrap_or(0);
                                            let proximo = this.audio_devices
                                                [(atual + 1) % this.audio_devices.len()]
                                            .clone();
                                            this.settings.audio_device = proximo.0;
                                            this.engine = None;
                                            this.quality_shared = None;
                                            this.actual_quality = None;
                                            this.actual_quality_shared = None;
                                            this.quality_popover_open = false;
                                            this.playing = false;
                                        }
                                        let _ = this.persist_settings();
                                        cx.notify();
                                    }))
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .gap(px(6.0))
                                            .child(
                                                div()
                                                    .overflow_hidden()
                                                    .text_size(px(12.0))
                                                    .text_color(gpui_kit::rgba(
                                                        color::TEXT_PRIMARY,
                                                    ))
                                                    .child(dispositivo_atual),
                                            )
                                            .child(icon(
                                                "bx-chevron-right",
                                                color::TEXT_MUTED,
                                            )),
                                    ),
                            ))
                            .child(self.settings_row(
                                "Filtrar conteúdo explícito",
                                "Esconde conteúdo explícito e de IA.",
                                self.settings_switch(
                                    "toggle-explicit",
                                    self.settings.filter_explicit,
                                    cx,
                                    |this: &mut Shell, cx: &mut Context<Shell>| {
                                        this.settings.filter_explicit =
                                            !this.settings.filter_explicit;
                                        let _ = this.persist_settings();
                                        cx.notify();
                                    },
                                ),
                            )),
                    ))
                    .child(self.settings_section(
                        "Aparência",
                        "Preferências visuais deste aparelho.",
                        v_flex()
                            .w_full()
                            .child(self.settings_row(
                                "Efeitos de transparência",
                                "Deixa o fundo da barra lateral e do tocador translúcido. Desligado deixa o fundo sólido.",
                                self.settings_switch(
                                    "toggle-transparency",
                                    self.settings.transparency,
                                    cx,
                                    |this: &mut Shell, cx: &mut Context<Shell>| {
                                        this.settings.transparency =
                                            !this.settings.transparency;
                                        let _ = this.persist_settings();
                                        cx.notify();
                                    },
                                ),
                            ))
                            .when(
                                crate::settings::accent_system_supported(),
                                |d| {
                                    d.child(self.settings_row(
                                        self.strings.accent_system_title,
                                        self.strings.accent_system_sub,
                                        self.settings_switch(
                                            "toggle-accent-system",
                                            self.settings.accent_system,
                                            cx,
                                            |this: &mut Shell,
                                             cx: &mut Context<Shell>| {
                                                this.settings.accent_system =
                                                    !this.settings.accent_system;
                                                crate::theme::set_accent_enabled(
                                                    cx,
                                                    this.settings.accent_system,
                                                );
                                                let _ = this.persist_settings();
                                                cx.notify();
                                            },
                                        ),
                                    ))
                                },
                            )
                            .child(self.settings_row(
                                "Selo de qualidade",
                                "Mostra o selo de qualidade do áudio no tocador. Desligado esconde o selo.",
                                self.settings_switch(
                                    "toggle-quality-badge",
                                    self.settings.quality_badge,
                                    cx,
                                    |this: &mut Shell, cx: &mut Context<Shell>| {
                                        this.settings.quality_badge =
                                            !this.settings.quality_badge;
                                        let _ = this.persist_settings();
                                        cx.notify();
                                    },
                                ),
                            ))
                            .child(self.settings_row_wide(
                                "Modo do tocador",
                                "A pill acompanha a rolagem sobre o conteúdo; a barra padrão ocupa o rodapé.",
                                self.settings_segmented(
                                    "player-mode",
                                    &["Barra padrão", "Pill flutuante"],
                                    if self.settings.player_mode == "completa" {
                                        1
                                    } else {
                                        0
                                    },
                                    cx,
                                    acao_tocador,
                                ),
                            ))
                            .child(self.settings_row(
                                self.strings.animated_covers_title,
                                self.strings.animated_covers_sub,
                                self.settings_switch(
                                    "toggle-animated-covers",
                                    self.settings.animated_covers,
                                    cx,
                                    |this: &mut Shell, cx: &mut Context<Shell>| {
                                        this.settings.animated_covers =
                                            !this.settings.animated_covers;
                                        let _ = this.persist_settings();
                                        this.sync_player_cover(cx);
                                        cx.notify();
                                    },
                                ),
                            )),
                    ))
                    .child(self.settings_section(
                        "Sistema",
                        "Comportamento da janela.",
                        v_flex()
                            .w_full()
                            .child(self.settings_row(
                                self.strings.tray_close_title,
                                self.strings.tray_close_sub,
                                self.settings_switch(
                                    "toggle-tray-close",
                                    self.settings.fechar_para_bandeja,
                                    cx,
                                    |this: &mut Shell, cx: &mut Context<Shell>| {
                                        this.settings.fechar_para_bandeja =
                                            !this.settings.fechar_para_bandeja;
                                        crate::aplicar_modo_quit(
                                            cx,
                                            this.settings.fechar_para_bandeja,
                                        );
                                        let _ = this.persist_settings();
                                        cx.notify();
                                    },
                                ),
                            )),
                    ))
                    .child(self.settings_section(
                        self.strings.cover_cache_title,
                        self.strings.cover_cache_sub,
                        v_flex()
                            .w_full()
                            .child(self.settings_row_wide(
                                self.strings.cover_cache_limit,
                                self.strings.cover_cache_limit_sub,
                                self.settings_slider_stops(
                                    "cover-cache-limit",
                                    &[
                                        "256 MB",
                                        "512 MB",
                                        "1 GB",
                                        "2 GB",
                                        self.strings.cover_cache_unlimited,
                                    ],
                                    crate::cover_cache::passo_do_slider(
                                        self.settings.cover_cache_max_gb,
                                        self.settings.cover_cache_unlimited,
                                    ),
                                    cx,
                                    acao_limite_capas,
                                ),
                            ))
                            .child(self.settings_row(
                                self.strings.cover_cache_used,
                                "",
                                div()
                                    .text_size(px(12.0))
                                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                    .child(uso_capas),
                            ))
                            .child(self.settings_row(
                                self.strings.cover_cache_clear,
                                self.strings.cover_cache_clear_sub,
                                self.settings_button(
                                    "cover-cache-clear",
                                    self.strings.cover_cache_clear,
                                    cx,
                                    |this: &mut Shell, cx: &mut Context<Shell>| {
                                        if let Some(dirs) = &this.dirs {
                                            let _ = crate::cover_cache::purge(
                                                &dirs.video_cover_cache_dir(),
                                            );
                                            let _ = crate::still_cover_cache::purge(
                                                &dirs.still_cover_cache_dir(),
                                            );
                                        }
                                        cx.notify();
                                    },
                                ),
                            )),
                    ))
                    .child(self.settings_section(
                        "Idioma",
                        "",
                        v_flex().w_full().child(self.settings_row_wide(
                            "Idioma",
                            "Idioma da interface neste aparelho.",
                            self.settings_segmented(
                                "locale",
                                &["Português", "English", "Español"],
                                match self.settings.locale {
                                    crate::settings::Locale::PtBr => 0,
                                    crate::settings::Locale::En => 1,
                                    crate::settings::Locale::Es => 2,
                                },
                                cx,
                                acao_idioma,
                            ),
                        )),
                    ))
                    .when(lastfm_tem_chave, |d| {
                        d.child(self.settings_section(
                            self.strings.lastfm_title,
                            self.strings.lastfm_sub,
                            v_flex()
                                .w_full()
                                .child(self.settings_row(
                                    self.strings.lastfm_enable,
                                    self.strings.lastfm_enable_sub,
                                    self.settings_switch(
                                        "toggle-lastfm",
                                        self.settings.lastfm_enabled,
                                        cx,
                                        |this: &mut Shell,
                                         cx: &mut Context<Shell>| {
                                            this.settings.lastfm_enabled =
                                                !this.settings.lastfm_enabled;
                                            let _ = this.persist_settings();
                                            cx.notify();
                                        },
                                    ),
                                ))
                                .child(self.settings_row(
                                    lastfm_titulo.as_str(),
                                    self.lastfm.login_error.as_deref().unwrap_or(""),
                                if self.lastfm.session_user.is_some() {
                                    self.settings_button(
                                        "lastfm-disconnect",
                                        self.strings.lastfm_disconnect,
                                        cx,
                                        |this: &mut Shell, cx: &mut Context<Shell>| {
                                            this.lastfm_logout();
                                            cx.notify();
                                        },
                                    )
                                    .into_any_element()
                                } else {
                                    self.settings_button(
                                        "lastfm-connect",
                                        self.strings.lastfm_connect,
                                        cx,
                                        |this: &mut Shell, cx: &mut Context<Shell>| {
                                            this.lastfm_login(cx);
                                        },
                                    )
                                    .into_any_element()
                                },
                            )),
                        ))
                    })
                    .child(self.settings_section(
                        "Sobre",
                        "Informações do cliente.",
                        v_flex()
                            .w_full()
                            .child(self.settings_row(
                                "Versão",
                                "Versão do cliente e plataforma em uso.",
                                div()
                                    .text_size(px(12.0))
                                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                    .child("0.1.0"),
                            ))
                            .child(self.settings_row(
                                "GPU",
                                "Adaptador selecionado na abertura.",
                                div()
                                    .text_size(px(12.0))
                                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                    .child(self.gpu_label.clone()),
                            ))
                            .child(self.settings_row(
                                "Aceleração por GPU dedicada",
                                "Prefere a GPU dedicada (discreta) quando disponível.",
                                self.settings_switch(
                                    "toggle-discrete-gpu",
                                    self.settings.prefer_discrete_gpu,
                                    cx,
                                    |this: &mut Shell, cx: &mut Context<Shell>| {
                                        this.settings.prefer_discrete_gpu =
                                            !this.settings.prefer_discrete_gpu;
                                        this.discrete_label =
                                            if this.settings.prefer_discrete_gpu {
                                                "ligada".into()
                                            } else {
                                                "desligada".into()
                                            };
                                        let _ = this.persist_settings();
                                        cx.notify();
                                    },
                                ),
                            ))
                            .when(self.fell_back, |d| {
                                d.child(
                                    div()
                                        .pt(px(8.0))
                                        .text_size(px(12.0))
                                        .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                                        .child(
                                            "GPU dedicada indisponível; usando a GPU padrão.",
                                        ),
                                )
                            }),
                    )),
            )
    }

    fn ensure_engine(&mut self, cx: &mut Context<Self>) -> bool {
        if self.engine.is_some() {
            return true;
        }
        let Some(api) = self.api.clone() else {
            return false;
        };
        let (tx, rx) = async_channel::unbounded::<talune_engine::Event>();
        let (handle, quality, actual) = crate::play::start_persistent_engine(
            api,
            &self.settings.quality,
            self.settings.crossfade_secs,
            &self.settings.audio_device.clone(),
            tx,
        );
        self.engine = Some(handle);
        self.quality_shared = Some(quality);
        self.actual_quality_shared = Some(actual);
        cx.spawn(async move |this, cx| {
            while let Ok(evento) = rx.recv().await {
                let _ = this.update(cx, |shell, cx| {
                    shell.on_engine_event(evento, cx);
                    cx.notify();
                });
            }
        })
        .detach();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(250))
                    .await;
                let segue = this
                    .update(cx, |shell, cx| {
                        if shell.seek_preview.is_none()
                            && let Some(handle) = &shell.engine
                        {
                            shell.position_secs =
                                handle.position_secs().unwrap_or(shell.position_secs);
                        }
                        // A borda da próxima linha acorda a vista entre ticks.
                        shell.agendar_wake_letra(cx);
                        // last.fm: now-playing no armar, scrobble no limiar.
                        shell.lastfm_tick(cx);
                        // Retrato da última reprodução (posição+fila),
                        // throttled a ~5 s; na troca de faixa é forçado.
                        shell.persistir_agora_throttled();
                        if shell.playing {
                            cx.notify();
                        }
                        true
                    })
                    .unwrap_or(false);
                if !segue {
                    break;
                }
            }
        })
        .detach();
        true
    }

    fn on_engine_event(&mut self, evento: talune_engine::Event, cx: &mut Context<Self>) {
        use talune_engine::Event;
        match evento {
            Event::Started { id, params } => {
                self.playing = true;
                self.stream_format = Some((u32::from(params.valid_bits), params.sample_rate));
                // A qualidade real que tocou: vale quando o id bate com o
                // que o resolver anotou (o downgrade silencioso aparece).
                if let Some(shared) = &self.actual_quality_shared
                    && let Ok(guard) = shared.lock()
                    && let Some((gravado, tier)) = *guard
                    && gravado == id
                {
                    self.actual_quality = Some(tier);
                    // O tier resolvido vira o último salvo: no próximo
                    // boot (sem stream) o selo volta a mostrar esta
                    // qualidade em vez da pílula vazia-bordada.
                    self.last_quality = Some(tier);
                    if let Some(handle) = self.library.clone() {
                        handle.set_last_quality_tier_detached(tier);
                    }
                }
            }
            Event::Resumed => self.playing = true,
            Event::Paused => self.playing = false,
            Event::Stopped | Event::QueueEnded => {
                self.playing = false;
                self.stream_format = None;
                self.actual_quality = None;
            }
            Event::QueueChanged(visao) => {
                self.queue_view = Some(visao.clone());
                if let Some(atual) = visao.current {
                    let mesma = self
                        .current_track
                        .as_ref()
                        .is_some_and(|c| c.id == atual.id);
                    if !mesma {
                        // last.fm nunca arma sem artista/título.
                        let tem_meta =
                            !atual.artist.trim().is_empty() && !atual.title.trim().is_empty();
                        self.finalizar_escuta();
                        self.actual_quality = None;
                        let album = album_da_faixa(&self.detail_tracks, atual.id);
                        self.current_track = Some(CurrentNow {
                            id: atual.id,
                            title: atual.title,
                            artist: atual.artist,
                            duration_secs: atual.duration_secs,
                            cover: album
                                .as_ref()
                                .and_then(|(_, _, capa)| capa.clone())
                                .or_else(|| self.track_covers.get(&atual.id).cloned()),
                            album_id: album.as_ref().map(|(id, _, _)| *id),
                            album_title: album.map(|(_, titulo, _)| titulo).unwrap_or_default(),
                            artist_ids: atual.artist_ids.clone(),
                        });
                        self.selected_track = Some(atual.id);
                        self.position_secs = 0.0;
                        self.reset_lyrics();
                        self.fetch_lyrics_current(cx);
                        self.sync_player_cover(cx);
                        self.listen_started_ms = Some(agora_ms());
                        self.persistir_agora();
                        // last.fm arma uma vez por faixa (carimbo = início).
                        self.lastfm.arm.on_track(atual.id, tem_meta, agora_ms());
                    }
                }
            }
            Event::Skipped { id, reason } => {
                log::warn!("faixa {id} pulada pelo motor: {reason}");
            }
            Event::NeedAutoplay { .. } => {
                log::info!("contexto exauriu; autoplay ainda não ligado na shell");
            }
            _ => {}
        }
    }

    /// Zera o pedido da letra (troca de faixa, logout); o painel/aba
    /// continua onde está e segue a próxima — de uma vez (snap).
    fn reset_lyrics(&mut self) {
        self.lyrics = None;
        self.lyrics_track = None;
        self.lyrics_loading = false;
        self.lyrics_failed = None;
        self.lyrics_spring.release();
        self.lyrics_snap = true;
    }

    /// A busca da letra da faixa corrente para o `lyrics_full`.
    fn lyrics_query_atual(&self) -> Option<talune_tidal::LyricsQuery> {
        self.current_track
            .as_ref()
            .map(|c| talune_tidal::LyricsQuery {
                artist: c.artist.clone(),
                title: c.title.clone(),
                album: c.album_title.clone(),
                duration_ms: c.duration_secs.saturating_mul(1000),
            })
    }

    /// Pede a letra da faixa corrente (TIDAL, com reserva no LRCLIB) e
    /// a aplica só se a faixa ainda é a pedida.
    fn fetch_lyrics_current(&mut self, cx: &mut Context<Self>) {
        let (Some(api), Some(id), Some(query)) = (
            self.api.clone(),
            self.current_track.as_ref().map(|c| c.id),
            self.lyrics_query_atual(),
        ) else {
            return;
        };
        self.lyrics_track = Some(id);
        self.lyrics_loading = true;
        self.lyrics_failed = None;
        cx.notify();
        let cache_dir = self.dirs.as_ref().map(|dirs| dirs.lyrics_cache_dir());
        let strings = self.strings;
        let load = crate::runtime::spawn(async move {
            api.lyrics_full(talune_model::TrackId(id), &query, cache_dir.as_deref())
                .await
        });
        cx.spawn(async move |this, cx| {
            match load.await {
                Ok(Ok(lyrics)) => {
                    let _ = this.update(cx, |shell, cx| {
                        if resposta_letra_valida(
                            shell.lyrics_track,
                            shell.current_track.as_ref().map(|c| c.id),
                            id,
                        ) {
                            shell.lyrics = lyrics;
                            shell.lyrics_loading = false;
                            shell.agendar_wake_letra(cx);
                            cx.notify();
                        }
                    });
                }
                Ok(Err(error)) => {
                    let mensagem = mensagem_erro_letra(&strings, &error);
                    let _ = this.update(cx, |shell, cx| {
                        if resposta_letra_valida(
                            shell.lyrics_track,
                            shell.current_track.as_ref().map(|c| c.id),
                            id,
                        ) {
                            shell.lyrics = None;
                            shell.lyrics_loading = false;
                            shell.lyrics_failed = Some(mensagem);
                            cx.notify();
                        }
                    });
                }
                // O pedido foi cancelado (outra faixa pediu depois): o
                // mais novo é dono do `lyrics_loading`.
                Err(_) => {
                    let _ = this.update(cx, |shell, cx| {
                        if shell.lyrics_track.is_some_and(|pedida| pedida == id) {
                            shell.lyrics_loading = false;
                            cx.notify();
                        }
                    });
                }
            }
        })
        .detach();
    }

    /// Abre/fecha o painel de letras; abrir liga o seguir e pede a letra
    /// quando ela ainda não veio.
    fn toggle_lyrics(&mut self, cx: &mut Context<Self>) {
        let (aberto, seguindo) = alternar_painel_letras(self.lyrics_panel_open);
        self.lyrics_panel_open = aberto;
        self.lyrics_following = seguindo;
        self.lyrics_spring.release();
        if aberto {
            self.lyrics_snap = true;
        }
        if aberto && self.lyrics.is_none() && !self.lyrics_loading {
            self.fetch_lyrics_current(cx);
        }
        cx.notify();
    }

    /// Acorda a vista na borda da próxima linha (o tick de 250 ms é
    /// grosso demais para trocar a linha ativa no carimbo).
    fn agendar_wake_letra(&self, cx: &mut Context<Self>) {
        let Some(lyrics) = &self.lyrics else {
            return;
        };
        let aba = now_showing_lyrics(&self.view, self.now_tab);
        if !(self.lyrics_panel_open || aba) || !lyrics.synced || !self.playing {
            return;
        }
        let pos_ms = (self.position_secs.max(0.0) * 1000.0) as u32;
        let Some(ate) = lyrics.until_next_line(pos_ms) else {
            return;
        };
        // Só o miolo perto: o tick cobre o resto sem entulhar tarefas.
        if ate > 500 {
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(u64::from(ate) + 30))
                .await;
            let _ = this.update(cx, |_, cx| {
                cx.notify();
            });
        })
        .detach();
    }

    /// Bombeia o seguir uma vez por frame: com o seguir ligado, o
    /// painel/aba à mostra e a linha ativa medida, desliza a rolagem até
    /// o descanso dela (`passo_seguir_letra`); sem geometria (primeiro
    /// frame) ou antes da 1ª linha (topo), espera ou mira o topo. O snap
    /// pendente consome-se ao aplicar; o deslize em curso pede o próximo
    /// frame. Desligado ou sem letra sincronizada, nada aplica.
    fn bombear_seguir_letra(&mut self, cx: &mut Context<Self>) {
        let agora = std::time::Instant::now();
        let dt = self
            .lyrics_last_pump
            .map(|antes| agora.duration_since(antes).as_secs_f32())
            .unwrap_or(1.0 / 60.0);
        self.lyrics_last_pump = Some(agora);
        let aba = now_showing_lyrics(&self.view, self.now_tab);
        if !self.lyrics_following || !(self.lyrics_panel_open || aba) {
            return;
        }
        let pronta = self
            .lyrics
            .as_ref()
            .is_some_and(|letra| letra.synced && !letra.lines.is_empty());
        if !pronta {
            return;
        }
        let vista = self.lyrics_scroll.bounds();
        let altura = vista.size.height.as_f32();
        if altura <= 0.0 {
            return;
        }
        let pos_ms = (self.position_secs.max(0.0) * 1000.0) as u32;
        let ativa = self
            .lyrics
            .as_ref()
            .and_then(|letra| letra.active_line(pos_ms));
        // Antes da 1ª linha, o topo; senão o centro da ativa relativo à vista.
        let centro = match ativa {
            Some(i) => {
                let Some(faixa) = self.lyrics_scroll.bounds_for_item(i) else {
                    return;
                };
                (faixa.top().as_f32() + faixa.bottom().as_f32()) / 2.0 - vista.top().as_f32()
            }
            None => 0.0,
        };
        let atual = -self.lyrics_scroll.offset().y.as_f32();
        let maximo = self.lyrics_scroll.max_offset().y.as_f32();
        let alvo = lyrics_follow::target_offset(centro, altura, maximo);
        let imediato = self.lyrics_snap;
        self.lyrics_snap = false;
        if let Some(novo) =
            passo_seguir_letra(true, &mut self.lyrics_spring, atual, alvo, dt, imediato)
        {
            self.lyrics_scroll
                .set_offset(gpui_kit::point(px(0.0), px(-novo)));
            if self.lyrics_spring.animating() {
                cx.notify();
            }
        }
    }

    fn linha_origem(&self) -> Option<(String, Option<OrigemDestino>)> {
        let atual = self.current_track.as_ref()?;
        let ctx = self.current_context.as_str();
        if let Some(id) = ctx.strip_prefix("talune://album/") {
            let album_id: u64 = id.parse().ok()?;
            if atual.album_title.is_empty() {
                return None;
            }
            return Some((
                format!("◉ {}", atual.album_title),
                Some(OrigemDestino::Album(album_id)),
            ));
        }
        if ctx == "talune://detail" {
            let album_id = atual.album_id?;
            if atual.album_title.is_empty() {
                return None;
            }
            return Some((
                format!("◉ {}", atual.album_title),
                Some(OrigemDestino::Album(album_id)),
            ));
        }
        let artista_id = ctx
            .strip_prefix("talune://artist/")
            .or_else(|| ctx.strip_prefix("talune://artist-"))
            .and_then(|r| r.split('-').next())
            .and_then(|n| n.parse::<u64>().ok())
            .or_else(|| {
                ctx.strip_prefix("talune://radio/artist/")
                    .and_then(|n| n.parse::<u64>().ok())
            });
        if let Some(id) = artista_id {
            if atual.artist.is_empty() {
                return None;
            }
            return Some((
                format!("♪ {}", atual.artist),
                Some(OrigemDestino::Artist(id)),
            ));
        }
        if let Some(uuid) = ctx.strip_prefix("talune://playlist/") {
            let titulo = self
                .sidebar_playlists
                .iter()
                .find(|pl| pl.uuid == uuid)
                .map(|pl| pl.title.clone())
                .unwrap_or_else(|| "Playlist".into());
            return Some((
                format!("♪ {titulo}"),
                Some(OrigemDestino::Playlist(uuid.to_string())),
            ));
        }
        if ctx.starts_with("talune://search") {
            return Some((
                format!("♪ {}", self.strings.search_short),
                Some(OrigemDestino::Search),
            ));
        }
        if ctx.starts_with("talune://library") {
            return Some((
                format!("♪ {}", self.strings.tracks),
                Some(OrigemDestino::Library),
            ));
        }
        if ctx.starts_with("talune://radio/track/") && !atual.artist.is_empty() {
            return Some((format!("♪ {}", atual.artist), None));
        }
        None
    }

    fn abrir_origem(&mut self, destino: OrigemDestino, cx: &mut Context<Self>) {
        match destino {
            OrigemDestino::Album(_) => self.open_album_da_faixa(cx),
            OrigemDestino::Artist(id) => self.open_artist_by_id(id, cx),
            OrigemDestino::Playlist(uuid) => {
                if let Some(item) = self
                    .sidebar_playlists
                    .iter()
                    .find(|pl| pl.uuid == uuid)
                    .cloned()
                {
                    self.open_sidebar_playlist(&item, cx);
                }
            }
            OrigemDestino::Search => self.go_to(View::Search, cx),
            OrigemDestino::Library => self.go_to(View::Collection, cx),
        }
    }

    fn open_album_da_faixa(&mut self, cx: &mut Context<Self>) {
        let Some(atual) = self.current_track.clone() else {
            return;
        };
        let Some(album_id) = atual.album_id else {
            return;
        };
        let card = fake::Card {
            id: format!("album-{album_id}"),
            title: atual.album_title.clone(),
            subtitle: atual.artist.clone(),
            image: atual.cover.clone(),
            tipo: fake::CardTipo::Album,
            explicito: false,
            duration_secs: None,
            artists: Vec::new(),
        };
        self.open_detail(&card, cx);
        self.selected_track = Some(atual.id);
    }

    pub(crate) fn open_artist_by_id(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(api) = self.api.clone() else {
            return;
        };
        let load =
            crate::runtime::spawn(async move { api.artist(talune_model::ArtistId(id)).await });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(artist)) = load.await {
                let card = card_of_artist(&artist);
                let _ = this.update(cx, |shell, cx| {
                    shell.open_detail(&card, cx);
                });
            }
        })
        .detach();
    }

    /// Abre o banco local da conta uma vez (fora da thread de UI) e,
    /// ao chegar, restaura o retrato do now-playing gravado nele.
    fn abrir_library(&mut self, cx: &mut Context<Self>) {
        if self.library.is_some() {
            return;
        }
        let (Some(dirs), Some(uid)) = (
            self.dirs.clone(),
            crate::session::load_grant().map(|g| g.user_id.to_string()),
        ) else {
            return;
        };
        let load = crate::runtime::spawn(async move {
            talune_library_local::Library::open(&dirs.state, &uid).ok()
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Some(handle)) = load.await {
                let _ = this.update(cx, |shell, cx| {
                    if shell.library.is_none() {
                        shell.library = Some(handle);
                        shell.restaurar_agora_do_banco(cx);
                        shell.importar_settings_do_banco(cx);
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// Restaura a barra do banco: o retrato `now_playing` da última
    /// reprodução (faixa completa, posição, fila) ou, sem ele, a escuta
    /// mais recente. Sem autoplay — a posição volta para a barra e
    /// nada é enviado ao motor; o início da escuta salvo é preservado,
    /// nunca recarimbado. Só preenche o que falta — faixa já montada
    /// fica como está.
    fn restaurar_agora_do_banco(&mut self, cx: &mut Context<Self>) {
        let Some(handle) = self.library.clone() else {
            return;
        };
        let load = crate::runtime::spawn(async move {
            let info = match handle.now_playing().await {
                Ok(Some(info)) => Some(info),
                _ => handle
                    .latest_listen()
                    .await
                    .ok()
                    .flatten()
                    .map(|listen| talune_library_local::NowPlayingInfo::from(&listen)),
            };
            // O último tier salvo alimenta o selo até o primeiro stream.
            let tier = handle.last_quality_tier().await.ok().flatten();
            (info, tier)
        });
        cx.spawn(async move |this, cx| {
            if let Ok((info, tier)) = load.await {
                let _ = this.update(cx, |shell, cx| {
                    if shell.last_quality.is_none() {
                        shell.last_quality = tier;
                    }
                    let aplica = match (&info, &shell.current_track) {
                        (Some(info), None) => {
                            let _ = info;
                            true
                        }
                        (Some(info), Some(atual)) => atual.id.to_string() == info.track_id,
                        (None, _) => false,
                    };
                    if aplica
                        && let Some(info) = &info
                        && let Ok(id) = info.track_id.parse::<u64>()
                    {
                        let artist_ids: Vec<u64> = info
                            .artists
                            .iter()
                            .filter_map(|(aid, _)| aid.parse().ok())
                            .collect();
                        let artist = info
                            .artists
                            .iter()
                            .filter_map(|(_, nome)| {
                                if nome.is_empty() {
                                    None
                                } else {
                                    Some(nome.as_str())
                                }
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        shell.current_track = Some(CurrentNow {
                            id,
                            title: info.title.clone(),
                            artist,
                            duration_secs: info.duration_ms.div_ceil(1000),
                            cover: info.cover.clone(),
                            album_id: info.album_id.parse().ok(),
                            album_title: info.album_title.clone(),
                            artist_ids,
                        });
                        if !info.context.is_empty() {
                            shell.current_context = info.context.clone();
                        }
                        // A posição volta para a barra (sem autoplay:
                        // nada vai ao motor) e o início da escuta salvo
                        // é preservado — recarimbar apagaria o tempo já
                        // ouvido antes de fechar. Retrato antigo sem
                        // carimbo ganha o de agora.
                        let (posicao_secs, inicio_escuta) =
                            retrato_posicao_restaurada(info.position_ms, info.listen_started_ms);
                        shell.position_secs = posicao_secs;
                        if shell.listen_started_ms.is_none() {
                            shell.listen_started_ms = Some(inicio_escuta.unwrap_or_else(agora_ms));
                        }
                        shell.shuffle = info.shuffle;
                        shell.repeat_mode = repeat_de_texto(&info.repeat);
                        shell.restored_queue_ids = info.queue_track_ids.clone();
                        shell.restored_queue_index = info.queue_index;
                    }
                    // Ao fim da restauração, o retrato resultante fica
                    // gravado no banco — e o álbum (id+título) é
                    // completado via API quando a restauração veio
                    // degradada, religando a origem.
                    shell.persistir_agora();
                    shell.sync_player_cover(cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// Grava o retrato completo da última reprodução no banco (meta
    /// `now_playing`): faixa, posição, fila e escuta — é daqui que a
    /// barra volta sem "Nada tocando" nem origem perdida. Forçado:
    /// zera o throttle da gravação periódica.
    fn persistir_agora(&mut self) {
        let (Some(handle), Some(atual)) = (self.library.clone(), self.current_track.clone()) else {
            return;
        };
        self.now_playing_saved_at = Some(std::time::Instant::now());
        let duration_ms = atual.duration_secs.saturating_mul(1000);
        let mut position_ms = (self.position_secs.max(0.0) * 1000.0) as u32;
        if duration_ms > 0 {
            position_ms = position_ms.min(duration_ms);
        }
        let (queue_track_ids, queue_index) = fila_do_retrato(
            self.queue_view.as_ref(),
            atual.id,
            &self.restored_queue_ids,
            self.restored_queue_index,
        );
        // A fila do motor vira a conhecida (vale se o retrato dela sumir).
        self.restored_queue_ids = queue_track_ids.clone();
        self.restored_queue_index = queue_index;
        handle.set_now_playing_detached(talune_library_local::NowPlayingInfo {
            track_id: atual.id.to_string(),
            title: atual.title.clone(),
            artists: pares_artistas(&atual),
            album_id: atual.album_id.map(|id| id.to_string()).unwrap_or_default(),
            album_title: atual.album_title.clone(),
            cover: atual.cover.clone(),
            duration_ms,
            context: self.current_context.clone(),
            position_ms,
            queue_track_ids,
            queue_index,
            shuffle: self.shuffle,
            repeat: repeat_do_retrato(self.repeat_mode).into(),
            saved_ms: agora_ms(),
            listen_started_ms: self.listen_started_ms,
        });
    }

    /// A gravação periódica do retrato no tick de 250 ms (a posição
    /// andando), throttled a ~5 s; sem faixa corrente, nada.
    fn persistir_agora_throttled(&mut self) {
        if self.current_track.is_some()
            && deve_persistir_retrato(self.now_playing_saved_at, std::time::Instant::now())
        {
            self.persistir_agora();
        }
    }

    /// Fecha a escuta da faixa que está saindo e grava no banco
    /// (ouvido = posição atual; completo a partir de 90%). Chamar
    /// ANTES de trocar `current_track`/`current_context`.
    fn finalizar_escuta(&mut self) {
        let Some(prev) = self.current_track.clone() else {
            self.listen_started_ms = None;
            return;
        };
        let Some(started_ms) = self.listen_started_ms.take() else {
            return;
        };
        let Some(handle) = self.library.clone() else {
            return;
        };
        let duration_ms = prev.duration_secs.saturating_mul(1000);
        let listened_ms =
            ((self.position_secs.max(0.0) * 1000.0) as u64).min(u64::from(duration_ms).max(1));
        let completed = duration_ms > 0 && listened_ms * 10 >= u64::from(duration_ms) * 9;
        handle.record_listen_detached(talune_library_local::NewListen {
            track_id: prev.id.to_string(),
            title: prev.title.clone(),
            artists: pares_artistas(&prev),
            album_id: prev.album_id.map(|id| id.to_string()).unwrap_or_default(),
            album_title: prev.album_title.clone(),
            quality: None,
            duration_ms,
            listened_ms,
            completed,
            started_ms,
            ended_ms: agora_ms(),
            source: talune_library_local::ListenSource::Local,
            context: self.current_context.clone(),
        });
    }

    /// O único ponto de gravação das settings: o JSON (bootstrap + resto,
    /// para o pré-login abrir igual) e, com login, o espelho das linhas
    /// fora do bootstrap no banco da conta (sem esperar).
    fn persist_settings(&self) -> std::io::Result<()> {
        let Some(dirs) = self.dirs.clone() else {
            return Ok(());
        };
        self.settings.save(&dirs)?;
        if let Some(handle) = self.library.clone() {
            handle.set_settings_detached(self.settings.to_kv_rows());
        }
        Ok(())
    }

    /// Traz as settings da conta do banco para as correntes (importando o
    /// JSON uma vez, com marca); sem banco aberto, nada. Roda fora da UI
    /// e aplica de volta na entidade.
    fn importar_settings_do_banco(&self, cx: &mut Context<Self>) {
        let Some(handle) = self.library.clone() else {
            return;
        };
        let semente = self.settings.clone();
        let load = crate::runtime::spawn(async move {
            importar_settings_do_json_uma_vez(&handle, &semente).await
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(linhas)) = load.await
                && !linhas.is_empty()
            {
                let _ = this.update(cx, |shell, cx| {
                    shell.settings.apply_kv_rows(&linhas);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// O tick last.fm do poll de 250 ms: marca o now-playing uma vez
    /// por armação e o scrobble no limiar (metade ou 4 min, carimbo =
    /// início). O cofre e a rede correm fora da UI (`io_busy` não
    /// empilha); sem sessão ou credencial, espera o próximo tick.
    fn lastfm_tick(&mut self, cx: &mut Context<Self>) {
        if !self.settings.lastfm_enabled || self.lastfm.io_busy {
            return;
        }
        let Some((id, inicio_ms)) = self.lastfm.arm.armed() else {
            return;
        };
        let Some(faixa) = self.current_track.clone() else {
            return;
        };
        if faixa.id != id {
            return;
        }
        // Marcas puras (uma vez por armação); o trabalho pesado vai
        // para a task fora da UI.
        let quer_np = self.lastfm.arm.mark_now_playing();
        let tocado_secs = (agora_ms().saturating_sub(inicio_ms).max(0) as u64) / 1000;
        let quer_sc = talune_lastfm::should_scrobble(tocado_secs, u64::from(faixa.duration_secs))
            && self.lastfm.arm.mark_scrobbled();
        // A fila no disco com o backoff vencido também pede um giro
        // (o `exists` é um stat barato; o cofre só abre com trabalho).
        let tem_fila = self
            .dirs
            .as_ref()
            .is_some_and(|dirs| talune_lastfm::queue_path(dirs).exists());
        if !quer_np && !quer_sc && !(tem_fila && agora_ms() >= self.lastfm.retry_at_ms) {
            return;
        }
        self.lastfm.io_busy = true;
        let dirs = self.dirs.clone();
        let album = (!faixa.album_title.is_empty()).then(|| faixa.album_title.clone());
        let meta = talune_lastfm::TrackMeta {
            artist: faixa.artist.clone(),
            title: faixa.title.clone(),
            album: album.clone(),
        };
        let item = quer_sc.then(|| talune_lastfm::PendingScrobble {
            artist: faixa.artist.clone(),
            title: faixa.title.clone(),
            album,
            timestamp: inicio_ms / 1000,
        });
        let falhas_antes = self.lastfm.fails;
        let envio = crate::runtime::spawn(async move {
            let Some(dirs) = dirs else {
                return LastFmFeito::Espera;
            };
            let (Some(sessao), Some(client)) = (
                crate::lastfm_auth::load_session(),
                crate::lastfm_auth::embedded_client(),
            ) else {
                return LastFmFeito::Espera;
            };
            let chave = sessao.session_key().to_string();
            if quer_np && let Err(erro) = client.update_now_playing(&chave, &meta).await {
                log::warn!("last.fm: now-playing falhou: {erro}");
            }
            if let Some(novo) = item {
                talune_lastfm::push_scrobble(&talune_lastfm::queue_path(&dirs), novo);
            }
            let caminho = talune_lastfm::queue_path(&dirs);
            let mut falhas = 0;
            loop {
                let lote = talune_lastfm::take_batch(&caminho);
                if lote.is_empty() {
                    break;
                }
                let enviados = lote.len();
                match client.scrobble_batch(&chave, &lote).await {
                    Ok(()) => {
                        talune_lastfm::ack_batch(&caminho, enviados);
                        falhas = 0;
                    }
                    Err(erro) => {
                        log::warn!("last.fm: scrobble falhou: {erro}");
                        falhas = falhas_antes + 1;
                        break;
                    }
                }
            }
            let retry_ms = if falhas == 0 {
                0
            } else {
                agora_ms() + (talune_lastfm::retry_delay_secs(falhas).saturating_mul(1000) as i64)
            };
            LastFmFeito::Feito { falhas, retry_ms }
        });
        cx.spawn(async move |this, cx| match envio.await {
            Ok(LastFmFeito::Feito { falhas, retry_ms }) => {
                let _ = this.update(cx, |shell, cx| {
                    shell.lastfm.io_busy = false;
                    shell.lastfm.fails = falhas;
                    shell.lastfm.retry_at_ms = retry_ms;
                    cx.notify();
                });
            }
            Ok(LastFmFeito::Espera) | Err(_) => {
                let _ = this.update(cx, |shell, _| {
                    shell.lastfm.io_busy = false;
                });
            }
        })
        .detach();
    }

    /// Começa o login last.fm: pede o token, abre a página de
    /// autorização no navegador e sonda `get_session` a cada 5 s por
    /// até 300 s (`lastfm_login` → URL + poll).
    fn lastfm_login(&mut self, cx: &mut Context<Self>) {
        if self.lastfm.login_busy {
            return;
        }
        // Sem chave embutida a seção nem aparece; o guarda só
        // evita um login impossível se algo mudar no futuro.
        let Some(client) = crate::lastfm_auth::embedded_client() else {
            return;
        };
        self.lastfm.login_busy = true;
        self.lastfm.login_error = None;
        cx.notify();
        let envio = crate::runtime::spawn(async move {
            let (token, url) = crate::lastfm_auth::begin_login(&client).await?;
            log::info!("last.fm: abrindo autorização no navegador");
            let _ = open::that(&url);
            match tokio::time::timeout(
                std::time::Duration::from_secs(300),
                crate::lastfm_auth::wait_session(&client, &token),
            )
            .await
            {
                Ok(dentro) => dentro,
                Err(_) => Err(talune_lastfm::LastFmError::Network),
            }
        });
        cx.spawn(async move |this, cx| match envio.await {
            Ok(Ok(sessao)) => {
                let _ = this.update(cx, |shell, cx| {
                    crate::lastfm_auth::save_session(&sessao);
                    shell.lastfm.session_user = Some(sessao.name.clone());
                    shell.lastfm.login_busy = false;
                    shell.lastfm.login_error = None;
                    cx.notify();
                });
            }
            Ok(Err(erro)) => {
                let detalhe = erro.to_string();
                let _ = this.update(cx, |shell, cx| {
                    shell.lastfm.login_busy = false;
                    shell.lastfm.login_error =
                        Some(format!("{} ({detalhe})", shell.strings.lastfm_failed));
                    cx.notify();
                });
            }
            Err(_) => {
                let _ = this.update(cx, |shell, cx| {
                    shell.lastfm.login_busy = false;
                    shell.lastfm.login_error = Some(shell.strings.lastfm_failed.to_string());
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// Desconecta o last.fm e limpa tudo: sessão do cofre, armação,
    /// fila pendente e backoff (as credenciais embutidas ficam).
    fn lastfm_logout(&mut self) {
        crate::lastfm_auth::clear_session();
        self.lastfm.arm.disarm();
        self.lastfm.session_user = None;
        self.lastfm.login_busy = false;
        self.lastfm.login_error = None;
        self.lastfm.fails = 0;
        self.lastfm.retry_at_ms = 0;
        if let Some(dirs) = &self.dirs {
            let _ = std::fs::remove_file(talune_lastfm::queue_path(dirs));
        }
    }

    /// Envia o shuffle ao motor com coalescência de flood: cada clique
    /// rema a task; ao disparar (80 ms de silêncio), todas enviam o
    /// estado final — o motor ignora repetido sem emitir retrato novo.
    fn enviar_shuffle(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(80))
                .await;
            let _ = this.update(cx, |shell, _cx| {
                if let Some(handle) = &shell.engine {
                    handle.send(talune_engine::Command::Shuffle(shell.shuffle));
                }
            });
        })
        .detach();
    }

    fn play_context(
        &mut self,
        faixas: Vec<DetailTrack>,
        start: talune_engine::Start,
        contexto: String,
        cover: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if faixas.is_empty() || !self.ensure_engine(cx) {
            return;
        }
        self.finalizar_escuta();
        self.abrir_library(cx);
        for t in &faixas {
            if let Some(capa) = &t.album_cover {
                self.track_covers.insert(t.id, capa.clone());
            }
        }
        let primeira = match &start {
            talune_engine::Start::Index(i) => faixas.get(*i),
            talune_engine::Start::Track(t) => faixas.iter().find(|f| f.id == t.id),
            talune_engine::Start::Beginning => faixas.first(),
        };
        if let Some(t) = primeira {
            let cover_final = t.album_cover.clone().or_else(|| cover.clone());
            self.current_track = Some(CurrentNow {
                id: t.id,
                title: t.title.clone(),
                artist: t.artist.clone(),
                duration_secs: t.duration_secs,
                cover: cover_final,
                album_id: t.album_id,
                album_title: t.album_title.clone().unwrap_or_default(),
                artist_ids: t.artist_ids.clone(),
            });
        }
        self.current_context = contexto.clone();
        // A fila recém-carregada vale no retrato até o motor emitir o
        // `QueueChanged` dela (posição 0: faixa nova, escuta nova).
        self.restored_queue_ids = faixas.iter().map(|f| f.id.to_string()).collect();
        self.restored_queue_index = match &start {
            talune_engine::Start::Index(i) => *i,
            talune_engine::Start::Track(t) => faixas.iter().position(|f| f.id == t.id).unwrap_or(0),
            talune_engine::Start::Beginning => 0,
        };
        self.listen_started_ms = Some(agora_ms());
        self.position_secs = 0.0;
        self.persistir_agora();
        self.reset_lyrics();
        if let Some(handle) = &self.engine {
            handle.send(talune_engine::Command::Load {
                context_uri: contexto,
                tracks: faixas.iter().map(engine_track_of).collect(),
                start,
            });
        }
        self.fetch_lyrics_current(cx);
        self.sync_player_cover(cx);
        self.playing = true;
        cx.notify();
    }

    fn toggle_play(&mut self, cx: &mut Context<Self>) {
        // Com clipe aberto, o espaço alterna o clipe (nunca o motor junto).
        if let Some(vista) = &self.clipe {
            vista.update(cx, |vista, cx| {
                vista.alternar();
                cx.notify();
            });
            return;
        }
        if self.playing {
            if let Some(handle) = &self.engine {
                handle.send(talune_engine::Command::Pause);
            }
            return;
        }
        if self.engine.is_some() {
            if let Some(handle) = &self.engine {
                handle.send(talune_engine::Command::Resume);
            }
            return;
        }
        if !self.detail_tracks.is_empty() {
            let faixas = self.detail_tracks.clone();
            let cover = match &self.view {
                View::Detail { image, .. } => image.clone(),
                _ => None,
            };
            self.play_context(
                faixas,
                talune_engine::Start::Beginning,
                "talune://detail".into(),
                cover,
                cx,
            );
            return;
        }
        if matches!(self.view, View::Detail { .. }) && self.detail_tracks.is_empty() {
            return;
        }
        let Some(card) = self
            .rails
            .iter()
            .flat_map(|r| &r.cards)
            .find(|c| c.id.starts_with("track-"))
        else {
            return;
        };
        let Some(id) = card
            .id
            .strip_prefix("track-")
            .and_then(|n| n.parse::<u64>().ok())
        else {
            return;
        };
        let faixa = DetailTrack {
            id,
            title: card.title.clone(),
            artist: card.subtitle.clone(),
            duration_secs: 0,
            artist_ids: Vec::new(),
            album_id: None,
            album_title: None,
            album_year: None,
            album_cover: card.image.clone(),
            explicito: false,
            ai: false,
        };
        let cover = card.image.clone();
        self.play_context(
            vec![faixa],
            talune_engine::Start::Beginning,
            "talune://home".into(),
            cover,
            cx,
        );
    }

    /// O "Continuar" do hero: toca a coleção do cartão a partir do
    /// `continue_target`, pelo mesmo `play_context` do play do detail. Se
    /// as faixas do cartão já estão carregadas no detail, toca direto;
    /// senão busca primeiro (o mesmo carregador que o `open_detail` usa).
    fn tocar_hero(&mut self, card: &fake::Card, cx: &mut Context<Self>) {
        if self.detail_id.as_deref() == Some(card.id.as_str()) && !self.detail_tracks.is_empty() {
            let faixas = self.detail_tracks.clone();
            let ids: Vec<u64> = faixas.iter().map(|t| t.id).collect();
            let atual = self.current_track.as_ref().map(|c| c.id);
            let alvo = continue_target(&card.id, self.detail_id.as_deref(), atual, &ids)
                .and_then(|id| ids.iter().position(|t| *t == id))
                .unwrap_or(0);
            self.play_context(
                faixas,
                talune_engine::Start::Index(alvo),
                "talune://detail".into(),
                card.image.clone(),
                cx,
            );
            return;
        }
        let Some(api) = self.api.clone() else {
            return;
        };
        if let Some(id) = card
            .id
            .strip_prefix("track-")
            .and_then(|n| n.parse::<u64>().ok())
        {
            // Cartão de faixa avulsa: toca só ela (como o `toggle_play`
            // faz na Home sem detail aberto).
            let faixa = DetailTrack {
                id,
                title: card.title.clone(),
                artist: card.subtitle.clone(),
                duration_secs: 0,
                artist_ids: Vec::new(),
                album_id: None,
                album_title: None,
                album_year: None,
                album_cover: card.image.clone(),
                explicito: false,
                ai: false,
            };
            self.play_context(
                vec![faixa],
                talune_engine::Start::Beginning,
                "talune://home".into(),
                card.image.clone(),
                cx,
            );
            return;
        }
        let card = card.clone();
        let cover = card.image.clone();
        let id_cartao = card.id.clone();
        // O mesmo carregador por prefixo que o `open_detail` usa; só o
        // destino muda (tocar em vez de abrir o detail).
        let load = crate::runtime::spawn(async move {
            if let Some(id) = card
                .id
                .strip_prefix("album-")
                .and_then(|n| n.parse::<u64>().ok())
            {
                api.album_tracks(talune_model::AlbumId(id), 0, 100)
                    .await
                    .map(|p| p.items)
                    .unwrap_or_default()
            } else if let Some(uuid) = card.id.strip_prefix("playlist-") {
                api.playlist_items(&talune_model::PlaylistId(uuid.to_string()), 0, 100)
                    .await
                    .map(|p| p.items)
                    .unwrap_or_default()
            } else if let Some(uuid) = card.id.strip_prefix("mix-") {
                api.mix_items(&talune_model::MixId(uuid.to_string()), 0, 100)
                    .await
                    .map(|p| p.items)
                    .unwrap_or_default()
            } else if let Some(id) = card
                .id
                .strip_prefix("artist-")
                .and_then(|n| n.parse::<u64>().ok())
            {
                api.artist_top_tracks(talune_model::ArtistId(id), 0, 50)
                    .await
                    .map(|p| p.items)
                    .unwrap_or_default()
            } else {
                Vec::new()
            }
        });
        cx.spawn(async move |this, cx| {
            let resultado = load.await;
            let _ = this.update(cx, |shell, cx| {
                if let Ok(faixas) = resultado {
                    let faixas = rows_of(&faixas);
                    if !faixas.is_empty() {
                        let ids: Vec<u64> = faixas.iter().map(|t| t.id).collect();
                        // Coleção recém-carregada: não é a fila atual,
                        // então começa da primeira do cartão.
                        let alvo = continue_target(&id_cartao, None, None, &ids)
                            .and_then(|id| ids.iter().position(|t| *t == id))
                            .unwrap_or(0);
                        shell.play_context(
                            faixas,
                            talune_engine::Start::Index(alvo),
                            "talune://detail".into(),
                            cover,
                            cx,
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn queue_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut lista = v_flex().w_full().gap(px(12.0));
        let Some(visao) = &self.queue_view else {
            lista = lista.child(
                div()
                    .text_size(px(14.0))
                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                    .child(self.strings.queue_empty),
            );
            return self.queue_card(lista, cx);
        };
        if let Some(atual) = &visao.current {
            let dt = detailtrack_of_engine(atual);
            lista = lista
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                        .child(tracked_caps(self.strings.queue_now)),
                )
                .child(
                    div()
                        .id("queue-current")
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener({
                                let dt = dt.clone();
                                move |this, event: &MouseDownEvent, _, cx| {
                                    this.open_context_menu(
                                        MenuAlvo::Track(dt.clone()),
                                        event.position.x.as_f32(),
                                        event.position.y.as_f32(),
                                        cx,
                                    )
                                }
                            }),
                        )
                        .child(crate::ui::linha_faixa(
                            0,
                            &atual.title,
                            Some(&atual.artist),
                            true,
                            self.track_covers.get(&atual.id).map(|c| c.as_str()),
                            &fmt_mmss(f64::from(atual.duration_secs)),
                            true,
                            false,
                            self.liked_tracks.contains(&atual.id),
                            atual.id,
                            cx,
                        )),
                );
        }
        if !visao.queued.is_empty() {
            lista = lista.child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(11.0))
                            .font_weight(gpui_kit::FontWeight::MEDIUM)
                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                            .child(tracked_caps(self.strings.queue_next)),
                    )
                    .child(
                        div()
                            .id("queue-clear")
                            .cursor_pointer()
                            .text_size(px(12.0))
                            .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                if this.ensure_engine(cx)
                                    && let Some(handle) = &this.engine
                                {
                                    handle.send(talune_engine::Command::ClearQueue);
                                }
                                cx.notify();
                            }))
                            .child("Limpar fila"),
                    ),
            );
            for (i, t) in visao.queued.iter().enumerate() {
                let dt = detailtrack_of_engine(t);
                lista = lista.child(
                    div()
                        .id(format!("queue-manual-{i}"))
                        .cursor_pointer()
                        .on_click(cx.listener({
                            let indice = i;
                            move |this, _, _, cx| {
                                if this.ensure_engine(cx)
                                    && let Some(handle) = &this.engine
                                {
                                    handle.send(talune_engine::Command::ReorderQueued {
                                        from: indice,
                                        to: 0,
                                    });
                                    handle.send(talune_engine::Command::Next);
                                }
                            }
                        }))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener({
                                let dt = dt.clone();
                                move |this, event: &MouseDownEvent, _, cx| {
                                    this.open_context_menu(
                                        MenuAlvo::QueueItem {
                                            track: dt.clone(),
                                            origem: OrigemFila::Manual,
                                            ocorrencia: i,
                                        },
                                        event.position.x.as_f32(),
                                        event.position.y.as_f32(),
                                        cx,
                                    )
                                }
                            }),
                        )
                        .child(crate::ui::linha_faixa(
                            i,
                            &t.title,
                            Some(&t.artist),
                            true,
                            self.track_covers.get(&t.id).map(|c| c.as_str()),
                            &fmt_mmss(f64::from(t.duration_secs)),
                            false,
                            false,
                            self.liked_tracks.contains(&t.id),
                            t.id,
                            cx,
                        )),
                );
            }
        }
        if !visao.next_up.is_empty() {
            lista = lista.child(
                div()
                    .text_size(px(11.0))
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                    .child(tracked_caps("Depois")),
            );
            for (i, t) in visao.next_up.iter().enumerate() {
                let dt = detailtrack_of_engine(t);
                lista = lista.child(
                    div()
                        .id(format!("queue-next-{i}"))
                        .cursor_pointer()
                        .on_click(cx.listener({
                            let indice = i;
                            let id = t.id;
                            move |this, _, _, cx| {
                                if this.ensure_engine(cx)
                                    && let Some(handle) = &this.engine
                                {
                                    handle.send(talune_engine::Command::SkipToNextUp {
                                        id,
                                        occurrence: indice,
                                    });
                                }
                            }
                        }))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener({
                                let dt = dt.clone();
                                move |this, event: &MouseDownEvent, _, cx| {
                                    this.open_context_menu(
                                        MenuAlvo::QueueItem {
                                            track: dt.clone(),
                                            origem: OrigemFila::Contexto,
                                            ocorrencia: i,
                                        },
                                        event.position.x.as_f32(),
                                        event.position.y.as_f32(),
                                        cx,
                                    )
                                }
                            }),
                        )
                        .child(crate::ui::linha_faixa(
                            i,
                            &t.title,
                            Some(&t.artist),
                            true,
                            self.track_covers.get(&t.id).map(|c| c.as_str()),
                            &fmt_mmss(f64::from(t.duration_secs)),
                            false,
                            false,
                            self.liked_tracks.contains(&t.id),
                            t.id,
                            cx,
                        )),
                );
            }
        }
        if visao.current.is_none() && visao.queued.is_empty() && visao.next_up.is_empty() {
            lista = lista.child(
                div()
                    .text_size(px(14.0))
                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                    .child(self.strings.queue_empty),
            );
        }
        self.queue_card(lista, cx)
    }

    fn queue_card(&self, lista: impl IntoElement, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w(px(size::QUEUE_PANEL))
            .h_full()
            .rounded(px(size::RADIUS_LG))
            .border_1()
            .border_color(gpui_kit::rgba(color::BORDER))
            .bg(gpui_kit::rgba(if self.settings.transparency {
                color::FILA_FUNDO
            } else {
                color::BACKGROUND
            }))
            .p(px(16.0))
            .gap(px(12.0))
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(18.0))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                            .child(self.strings.queue_title),
                    )
                    .child(
                        div()
                            .id("queue-close")
                            .cursor_pointer()
                            .text_size(px(12.0))
                            .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.queue_open = false;
                                cx.notify();
                            }))
                            .child(self.strings.close_label),
                    ),
            )
            .child(
                div()
                    .id("queue-scroll")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.queue_scroll)
                    .child(lista),
            )
            .into_any_element()
    }

    /// O painel lateral de letras (irmão do `queue_panel`).
    fn lyrics_panel(&self, cx: &Context<Self>, largura: f32) -> impl IntoElement {
        let conteudo = self.lyrics_content(cx, false, largura);
        let rolagem = self.lyrics_scroll_view(conteudo, cx, false);
        v_flex()
            .w(px(size::LYRICS_PANEL))
            .h_full()
            .relative()
            .rounded(px(size::RADIUS_LG))
            .border_1()
            .border_color(gpui_kit::rgba(color::BORDER))
            .bg(gpui_kit::rgba(if self.settings.transparency {
                color::FILA_FUNDO
            } else {
                color::BACKGROUND
            }))
            .p(px(16.0))
            .gap(px(12.0))
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(18.0))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                            .child(self.strings.lyrics_title),
                    )
                    .child(
                        h_flex()
                            .gap(px(12.0))
                            .items_center()
                            .child(
                                div()
                                    .id("lyrics-expand")
                                    .cursor_pointer()
                                    .text_size(px(12.0))
                                    .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.set_now_tab(Some(NowPlayingTab::Lyrics), cx);
                                        this.go_to(View::NowPlaying, cx);
                                    }))
                                    .child(self.strings.lyrics_expand),
                            )
                            .child(
                                div()
                                    .id("lyrics-close")
                                    .cursor_pointer()
                                    .text_size(px(12.0))
                                    .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.lyrics_panel_open = false;
                                        cx.notify();
                                    }))
                                    .child(self.strings.close_label),
                            ),
                    ),
            )
            .child(rolagem)
            .when(
                !self.lyrics_following
                    && self.lyrics.is_some()
                    && largura >= lyrics_follow::SYNC_MIN_WIDTH,
                |d| d.child(self.lyrics_sync_pill(cx, false)),
            )
            .into_any_element()
    }

    /// A rolagem das letras: o gesto do leitor pausa o seguir. Cada
    /// fileira é filha direta da vista para o seguir medir a linha ativa
    /// (`bounds_for_item`).
    fn lyrics_scroll_view(
        &self,
        dentro: Vec<gpui_kit::AnyElement>,
        cx: &Context<Self>,
        fullscreen: bool,
    ) -> impl IntoElement {
        let id = if fullscreen {
            "lyrics-full-scroll"
        } else {
            "lyrics-panel-scroll"
        };
        div()
            .id(id)
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .gap(px(if fullscreen { 16.0 } else { 10.0 }))
            .overflow_y_scroll()
            .track_scroll(&self.lyrics_scroll)
            .on_scroll(cx.listener(|this, _: &gpui_kit::ScrollEvent, _, cx| {
                if this.lyrics_following {
                    this.lyrics_following = false;
                    this.lyrics_spring.release();
                    cx.notify();
                }
            }))
            .children(dentro)
    }

    /// O botão que retoma o seguir ("Sincronizar letras").
    fn lyrics_sync_pill(&self, cx: &Context<Self>, fullscreen: bool) -> impl IntoElement {
        let id = if fullscreen {
            "lyrics-full-sync"
        } else {
            "lyrics-sync"
        };
        div()
            .id(id)
            .absolute()
            .bottom(px(32.0))
            .right(px(16.0))
            .px(px(20.0))
            .h(px(44.0))
            .flex()
            .items_center()
            .rounded(px(999.0))
            .bg(gpui_kit::rgba(color::TEXT_PRIMARY))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.lyrics_following = true;
                this.lyrics_spring.release();
                cx.notify();
            }))
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(gpui_kit::rgba(color::BACKGROUND))
                    .child(self.strings.lyrics_sync),
            )
    }

    /// O miolo das letras: esqueleto, vazia, instrumental, erro+retry
    /// ou as linhas (clicável busca a posição; ♪ é a pausa). Cada fileira
    /// sai avulsa para a vista rolável a adotar como filha direta.
    fn lyrics_content(
        &self,
        cx: &Context<Self>,
        fullscreen: bool,
        largura: f32,
    ) -> Vec<gpui_kit::AnyElement> {
        let prefixo = if fullscreen { "f" } else { "p" };
        let tamanho = if fullscreen {
            lyrics_follow::fullscreen_lyrics_size(largura)
        } else {
            lyrics_follow::PANEL_FONT_SIZE
        };
        let mut fileiras: Vec<gpui_kit::AnyElement> = Vec::new();
        if self.lyrics_loading {
            for (i, w) in [300.0, 240.0, 280.0, 200.0, 260.0, 220.0, 290.0, 180.0]
                .iter()
                .enumerate()
            {
                fileiras.push(
                    div()
                        .id(format!("lyrics-{prefixo}-skeleton-{i}"))
                        .child(skeleton_block(*w, tamanho))
                        .into_any_element(),
                );
            }
            return fileiras;
        }
        if let Some(falha) = &self.lyrics_failed {
            fileiras.push(
                div()
                    .text_size(px(14.0))
                    .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                    .child(falha.clone())
                    .into_any_element(),
            );
            fileiras.push(
                div()
                    .id(format!("lyrics-{prefixo}-retry"))
                    .cursor_pointer()
                    .text_size(px(12.0))
                    .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.fetch_lyrics_current(cx);
                    }))
                    .child(self.strings.search_retry)
                    .into_any_element(),
            );
            return fileiras;
        }
        let Some(letra) = &self.lyrics else {
            fileiras.push(
                div()
                    .text_size(px(14.0))
                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                    .child(self.strings.lyrics_empty)
                    .into_any_element(),
            );
            return fileiras;
        };
        if letra.instrumental {
            fileiras.push(
                div()
                    .text_size(px(14.0))
                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                    .child(self.strings.lyrics_instrumental)
                    .into_any_element(),
            );
            return fileiras;
        }
        if letra.lines.is_empty() {
            fileiras.push(
                div()
                    .text_size(px(14.0))
                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                    .child(self.strings.lyrics_empty)
                    .into_any_element(),
            );
            return fileiras;
        }
        let pos_ms = (self.position_secs.max(0.0) * 1000.0) as u32;
        let ativa = letra.active_line(pos_ms);
        for (i, linha) in letra.lines.iter().enumerate() {
            let atual = self.lyrics_following && ativa == Some(i);
            let texto = linha_letra_texto(letra.synced, &linha.text);
            let mut vista = div()
                .id(format!("lyrics-{prefixo}-line-{i}"))
                .text_size(px(tamanho))
                .font_weight(if atual {
                    gpui_kit::FontWeight::BOLD
                } else {
                    gpui_kit::FontWeight::MEDIUM
                })
                .text_color(gpui_kit::rgba(if atual {
                    color::TEXT_PRIMARY
                } else {
                    color::LYRICS_INACTIVE
                }))
                .child(texto.to_string());
            if letra.synced
                && let Some(at) = linha.at_ms
            {
                let segundos = f64::from(at) / 1000.0;
                vista = vista
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(handle) = &this.engine {
                            handle.send(talune_engine::Command::Seek(segundos));
                        }
                        this.position_secs = segundos;
                        this.lyrics_following = true;
                        cx.notify();
                    }));
            }
            fileiras.push(
                h_flex()
                    .w_full()
                    .when(letra.rtl, |d| d.justify_end())
                    .child(vista)
                    .into_any_element(),
            );
        }
        // A provedora, quando a fonte nomeia (ex. MUSIXMATCH).
        if let Some(provedora) = letra.provider.as_deref()
            && !provedora.trim().is_empty()
        {
            fileiras.push(
                div()
                    .text_size(px(12.0))
                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                    .child(provedora.to_string())
                    .into_any_element(),
            );
        }
        fileiras
    }

    /// As abas que a faixa oferece: Similar e Credits sempre; Lyrics com
    /// palavras, a caminho ou falha (a instrumental some com a aba).
    fn now_tabs(&self) -> Vec<NowPlayingTab> {
        let mut tabs = vec![NowPlayingTab::Similar, NowPlayingTab::Credits];
        let palavras = aba_letras_visivel(
            self.lyrics.as_ref(),
            self.lyrics_loading,
            self.lyrics_failed.is_some(),
        ) && !self.lyrics.as_ref().is_some_and(|l| l.instrumental);
        if palavras {
            tabs.push(NowPlayingTab::Lyrics);
        }
        tabs
    }

    /// Troca a aba do now-playing (o header alterna sozinho); abrir Lyrics
    /// liga o seguir e pede a letra quando ela ainda não veio.
    fn set_now_tab(&mut self, tab: Option<NowPlayingTab>, cx: &mut Context<Self>) {
        self.now_tab = tab;
        if tab == Some(NowPlayingTab::Lyrics) {
            self.lyrics_following = true;
            self.lyrics_spring.release();
            self.lyrics_snap = true;
            if self.lyrics.is_none() && !self.lyrics_loading {
                self.fetch_lyrics_current(cx);
            }
        }
        cx.notify();
    }

    /// Pede as sugeridas da faixa corrente para a aba Similar; a resposta
    /// de outra faixa some, não sobrescreve.
    fn fetch_now_similar(&mut self, cx: &mut Context<Self>) {
        let (Some(api), Some(id)) = (self.api.clone(), self.current_track.as_ref().map(|c| c.id))
        else {
            return;
        };
        if self.now_similar_loading || self.now_similar_for == Some(id) {
            return;
        }
        self.now_similar_for = Some(id);
        self.now_similar_loading = true;
        self.now_similar_failed = None;
        cx.notify();
        let load =
            crate::runtime::spawn(
                async move { api.track_radio(talune_model::TrackId(id), 25).await },
            );
        cx.spawn(async move |this, cx| match load.await {
            Ok(Ok(faixas)) => {
                let _ = this.update(cx, |shell, cx| {
                    if shell.now_similar_for == Some(id)
                        && shell.current_track.as_ref().is_some_and(|c| c.id == id)
                    {
                        shell.now_similar = faixas;
                        shell.now_similar_loading = false;
                        cx.notify();
                    }
                });
            }
            Ok(Err(error)) => {
                let mensagem = error.to_string();
                let _ = this.update(cx, |shell, cx| {
                    if shell.now_similar_for == Some(id)
                        && shell.current_track.as_ref().is_some_and(|c| c.id == id)
                    {
                        shell.now_similar_loading = false;
                        shell.now_similar_failed = Some(mensagem);
                        cx.notify();
                    }
                });
            }
            Err(_) => {
                let _ = this.update(cx, |shell, cx| {
                    if shell.now_similar_for == Some(id) {
                        shell.now_similar_loading = false;
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    /// Pede os créditos da faixa corrente para a aba Credits; a resposta
    /// de outra faixa some, não sobrescreve.
    fn fetch_now_credits(&mut self, cx: &mut Context<Self>) {
        let (Some(api), Some(id)) = (self.api.clone(), self.current_track.as_ref().map(|c| c.id))
        else {
            return;
        };
        if self.now_credits_loading || self.now_credits_for == Some(id) {
            return;
        }
        self.now_credits_for = Some(id);
        self.now_credits_loading = true;
        self.now_credits_failed = None;
        cx.notify();
        let load =
            crate::runtime::spawn(
                async move { api.track_credits(talune_model::TrackId(id)).await },
            );
        cx.spawn(async move |this, cx| match load.await {
            Ok(Ok(creditos)) => {
                let _ = this.update(cx, |shell, cx| {
                    if shell.now_credits_for == Some(id)
                        && shell.current_track.as_ref().is_some_and(|c| c.id == id)
                    {
                        shell.now_credits = creditos;
                        shell.now_credits_loading = false;
                        cx.notify();
                    }
                });
            }
            Ok(Err(error)) => {
                let mensagem = error.to_string();
                let _ = this.update(cx, |shell, cx| {
                    if shell.now_credits_for == Some(id)
                        && shell.current_track.as_ref().is_some_and(|c| c.id == id)
                    {
                        shell.now_credits_loading = false;
                        shell.now_credits_failed = Some(mensagem);
                        cx.notify();
                    }
                });
            }
            Err(_) => {
                let _ = this.update(cx, |shell, cx| {
                    if shell.now_credits_for == Some(id) {
                        shell.now_credits_loading = false;
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    /// Pede a rádio do artista para o card da Similar (colagem + play
    /// direto); falha silenciosa, o card segura com a arte corrente.
    fn fetch_now_artist_radio(&mut self, artist_id: u64, cx: &mut Context<Self>) {
        if self.now_artist_radio_for == Some(artist_id) {
            return;
        }
        self.now_artist_radio_for = Some(artist_id);
        let Some(api) = self.api.clone() else {
            return;
        };
        let load = crate::runtime::spawn(async move {
            api.artist_radio(talune_model::ArtistId(artist_id), 25)
                .await
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(faixas)) = load.await {
                let _ = this.update(cx, |shell, cx| {
                    let atual = shell
                        .current_track
                        .as_ref()
                        .and_then(|c| c.artist_ids.first().copied());
                    if shell.now_artist_radio_for == Some(artist_id) && atual == Some(artist_id) {
                        shell.now_artist_radio = faixas;
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    /// A aba Similar: os cards das rádios (faixa e artista) e as faixas
    /// sugeridas; clicar toca no contexto da rádio.
    fn now_similar_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let coluna = v_flex()
            .w_full()
            .pb(px(24.0))
            .child(
                div()
                    .text_size(px(18.0))
                    .font_weight(gpui_kit::FontWeight::BOLD)
                    .text_color(gpui_kit::rgba(0xFFFFFFFF))
                    .child(self.strings.mixes_radio),
            )
            .child(div().h(px(14.0)))
            .child(self.np_radio_cards(cx))
            .child(div().h(px(40.0)))
            .child(
                div()
                    .text_size(px(16.0))
                    .font_weight(gpui_kit::FontWeight::BOLD)
                    .text_color(gpui_kit::rgba(0xFFFFFFFF))
                    .child(self.strings.suggested_tracks),
            )
            .child(div().h(px(12.0)));
        if self.now_similar_loading && self.now_similar.is_empty() {
            let mut esqueleto = v_flex().w_full().gap(px(8.0));
            for i in 0..6 {
                esqueleto = esqueleto.child(
                    div()
                        .id(format!("np-similar-skel-{i}"))
                        .child(skeleton_block(260.0, 52.0)),
                );
            }
            return coluna.child(esqueleto).into_any_element();
        }
        if let Some(falha) = &self.now_similar_failed {
            let pedida = self.current_track.as_ref().map(|c| c.id);
            return coluna
                .child(
                    v_flex()
                        .w_full()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_size(px(14.0))
                                .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                                .child(falha.clone()),
                        )
                        .child(
                            div()
                                .id("np-similar-retry")
                                .cursor_pointer()
                                .text_size(px(12.0))
                                .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if this.current_track.as_ref().map(|c| c.id) == pedida {
                                        this.now_similar_for = None;
                                        this.now_similar_failed = None;
                                        this.fetch_now_similar(cx);
                                    }
                                }))
                                .child(self.strings.search_retry),
                        ),
                )
                .into_any_element();
        }
        if self.now_similar.is_empty() {
            return coluna
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                        .child(self.strings.tracks_empty),
                )
                .into_any_element();
        }
        let faixas = self.now_similar.clone();
        let contexto = format!(
            "talune://radio/track/{}",
            self.current_track.as_ref().map(|c| c.id).unwrap_or(0)
        );
        let capa = self.current_track.as_ref().and_then(|c| c.cover.clone());
        let mut lista = v_flex().w_full();
        for (i, track) in faixas.iter().enumerate() {
            let titulo = track.title.clone();
            let artista = track
                .artists
                .first()
                .map(|a| a.name.clone())
                .unwrap_or_default();
            let capa_faixa = track
                .album
                .as_ref()
                .and_then(|a| a.cover.as_ref())
                .map(|img| img.url(160, 160));
            let explicita = track.explicit;
            let detalhe = rows_of(std::slice::from_ref(track))[0].clone();
            let faixas = faixas.clone();
            let contexto = contexto.clone();
            let capa = capa.clone();
            let detalhe_fila = detalhe.clone();
            let detalhe_menu = detalhe.clone();
            lista = lista.child(
                h_flex()
                    .id(format!("np-similar-{i}"))
                    .w_full()
                    .h(px(60.0))
                    .items_center()
                    .gap(px(12.0))
                    .px(px(8.0))
                    .rounded(px(8.0))
                    .cursor_pointer()
                    .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.play_context(
                            rows_of(&faixas),
                            talune_engine::Start::Index(i),
                            contexto.clone(),
                            capa.clone(),
                            cx,
                        );
                    }))
                    .child(
                        div()
                            .w(px(52.0))
                            .h(px(52.0))
                            .flex_shrink_0()
                            .rounded(px(4.0))
                            .overflow_hidden()
                            .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                            .when_some(capa_faixa, |d, url| {
                                d.child(img(url).size_full().object_fit(ObjectFit::Cover))
                            }),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(
                                h_flex()
                                    .gap(px(6.0))
                                    .items_center()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .truncate()
                                            .text_size(px(14.0))
                                            .font_weight(gpui_kit::FontWeight::MEDIUM)
                                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                            .child(titulo),
                                    )
                                    .when(explicita, |d| {
                                        d.child(
                                            div()
                                                .px(px(3.0))
                                                .rounded(px(2.0))
                                                .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                                                .text_size(px(9.0))
                                                .font_weight(gpui_kit::FontWeight::BOLD)
                                                .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                                .child("E"),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(12.0))
                                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                    .child(artista),
                            ),
                    )
                    .child(
                        div()
                            .id(format!("np-similar-queue-{i}"))
                            .w(px(28.0))
                            .h(px(28.0))
                            .flex()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .cursor_pointer()
                            .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                if this.ensure_engine(cx)
                                    && let Some(handle) = &this.engine
                                {
                                    handle.send(talune_engine::Command::QueueMany {
                                        tracks: vec![engine_track_of(&detalhe_fila)],
                                        front: false,
                                    });
                                }
                            }))
                            .child(icon_sized("bx-list-music", NP_GREY, 16.0)),
                    )
                    .child(
                        div()
                            .id(format!("np-similar-menu-{i}"))
                            .w(px(28.0))
                            .h(px(28.0))
                            .flex()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .cursor_pointer()
                            .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                                cx.stop_propagation();
                                let pos = event.position();
                                this.open_context_menu(
                                    MenuAlvo::Track(detalhe_menu.clone()),
                                    f32::from(pos.x),
                                    f32::from(pos.y),
                                    cx,
                                );
                            }))
                            .child(icon_sized("bx-dots-horizontal", NP_GREY, 16.0)),
                    ),
            );
        }
        coluna.child(lista).into_any_element()
    }

    /// As três primeiras capas de uma lista, para a colagem do card.
    fn np_card_covers(tracks: &[talune_model::Track]) -> Vec<String> {
        tracks
            .iter()
            .filter_map(|t| {
                t.album
                    .as_ref()
                    .and_then(|a| a.cover.as_ref())
                    .map(|img| img.url(160, 160))
            })
            .take(3)
            .collect()
    }

    /// Os dois cards de rádio da Similar: colagem das capas de cada rádio
    /// (a arte corrente segura enquanto carrega). Sem artista conhecido,
    /// só o da faixa sai. O tipo sobre a arte fica em inglês, como no
    /// TIDAL; a legenda embaixo traduz.
    fn np_radio_cards(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let reserva = self
            .current_track
            .as_ref()
            .and_then(|c| c.cover.clone())
            .map(|url| crate::ui::url_redimensionada(&url, 160));
        let mut fileira = h_flex().gap(px(15.0)).items_start();
        if let Some(artist_id) = self
            .current_track
            .as_ref()
            .and_then(|c| c.artist_ids.first().copied())
        {
            let nome = self
                .current_track
                .as_ref()
                .map(|c| c.artist.clone())
                .unwrap_or_default();
            let mut artes = Self::np_card_covers(&self.now_artist_radio);
            if artes.is_empty() {
                artes = reserva.clone().into_iter().collect();
            }
            fileira = fileira.child(self.np_radio_card(
                cx,
                "np-radio-artist",
                "Artist Radio",
                self.strings.radio_artist,
                nome,
                artes,
                NpRadio::Artist(artist_id),
            ));
        }
        if let Some(track) = self.current_track.as_ref() {
            let mut artes = Self::np_card_covers(&self.now_similar);
            if artes.is_empty() {
                artes = reserva.into_iter().collect();
            }
            fileira = fileira.child(self.np_radio_card(
                cx,
                "np-radio-track",
                "Track Radio",
                self.strings.radio_track,
                track.title.clone(),
                artes,
                NpRadio::Track(track.id),
            ));
        }
        fileira
    }

    /// Um card de rádio de 134: a colagem com o tipo e o nome sobre o pé
    /// escuro, e embaixo o nome e a legenda. Clicar toca a rádio.
    // 8 args espelham os campos do card; agrupar em struct não paga (P00b).
    #[allow(clippy::too_many_arguments)]
    fn np_radio_card(
        &self,
        cx: &mut Context<Self>,
        id: &str,
        kind: &'static str,
        caption: &'static str,
        name: String,
        arts: Vec<String>,
        seed: NpRadio,
    ) -> impl IntoElement {
        let colagem: Vec<gpui_kit::AnyElement> = if arts.len() >= 2 {
            arts.into_iter()
                .take(3)
                .map(|url| {
                    img(url)
                        .flex_1()
                        .h_full()
                        .min_w_0()
                        .object_fit(ObjectFit::Cover)
                        .into_any_element()
                })
                .collect()
        } else {
            arts.into_iter()
                .map(|url| {
                    img(url)
                        .size_full()
                        .object_fit(ObjectFit::Cover)
                        .into_any_element()
                })
                .collect()
        };
        v_flex()
            .id(id.to_string())
            .w(px(134.0))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.play_np_radio(seed, cx);
            }))
            .child(
                div()
                    .relative()
                    .w(px(134.0))
                    .h(px(134.0))
                    .rounded(px(2.0))
                    .overflow_hidden()
                    .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                    .child(h_flex().size_full().children(colagem))
                    .child(
                        div()
                            .absolute()
                            .left(px(0.0))
                            .right(px(0.0))
                            .bottom(px(0.0))
                            .h(px(52.0))
                            .bg(linear_gradient(
                                180.0,
                                linear_color_stop(gpui_kit::rgba(0x00000000), 0.0),
                                linear_color_stop(gpui_kit::rgba(0x000000C8), 1.0),
                            )),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(10.0))
                            .right(px(10.0))
                            .bottom(px(8.0))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .text_color(gpui_kit::rgba(0xFFFFFFD2))
                                    .child(kind),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(gpui_kit::FontWeight::BOLD)
                                    .text_color(gpui_kit::rgba(0xFFFFFFFF))
                                    .child(name.clone()),
                            ),
                    ),
            )
            .child(div().h(px(10.0)))
            .child(
                div()
                    .truncate()
                    .text_size(px(14.0))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(gpui_kit::rgba(0xFFFFFFFF))
                    .child(name),
            )
            .child(
                div()
                    .truncate()
                    .text_size(px(14.0))
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(gpui_kit::rgba(NP_GREY))
                    .child(caption),
            )
    }

    /// Toca a rádio do card: usa as listas já vindas, senão baixa
    /// antes (o padrão do menu).
    fn play_np_radio(&mut self, seed: NpRadio, cx: &mut Context<Self>) {
        let capa = self.current_track.as_ref().and_then(|c| c.cover.clone());
        match seed {
            NpRadio::Track(id)
                if self.now_similar_for == Some(id) && !self.now_similar.is_empty() =>
            {
                let faixas = self.now_similar.clone();
                self.tocar_radio(faixas, format!("talune://radio/track/{id}"), capa, cx);
            }
            NpRadio::Track(id) => {
                let Some(api) = self.api.clone() else {
                    return;
                };
                let load = crate::runtime::spawn(async move {
                    api.track_radio(talune_model::TrackId(id), 25).await
                });
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(faixas)) = load.await {
                        let _ = this.update(cx, |shell, cx| {
                            shell.tocar_radio(
                                faixas,
                                format!("talune://radio/track/{id}"),
                                capa,
                                cx,
                            );
                        });
                    }
                })
                .detach();
            }
            NpRadio::Artist(id)
                if self.now_artist_radio_for == Some(id) && !self.now_artist_radio.is_empty() =>
            {
                let faixas = self.now_artist_radio.clone();
                self.tocar_radio(faixas, format!("talune://radio/artist/{id}"), capa, cx);
            }
            NpRadio::Artist(id) => {
                let Some(api) = self.api.clone() else {
                    return;
                };
                let load = crate::runtime::spawn(async move {
                    api.artist_radio(talune_model::ArtistId(id), 25).await
                });
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(faixas)) = load.await {
                        let _ = this.update(cx, |shell, cx| {
                            shell.tocar_radio(
                                faixas,
                                format!("talune://radio/artist/{id}"),
                                capa,
                                cx,
                            );
                        });
                    }
                })
                .detach();
            }
        }
    }

    /// A aba Credits: cada papel em branco acima dos nomes em cinza, os
    /// artistas do TIDAL como links para a página deles.
    fn now_credits_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        if self.now_credits_loading && self.now_credits.is_empty() {
            let mut esqueleto = v_flex().w_full().gap(px(16.0));
            for i in 0..8 {
                esqueleto = esqueleto.child(
                    div()
                        .id(format!("np-credits-skel-{i}"))
                        .child(skeleton_block(240.0, 32.0)),
                );
            }
            return esqueleto.into_any_element();
        }
        if let Some(falha) = &self.now_credits_failed {
            let pedida = self.current_track.as_ref().map(|c| c.id);
            return v_flex()
                .w_full()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(gpui_kit::rgba(color::TEXT_SECONDARY))
                        .child(falha.clone()),
                )
                .child(
                    div()
                        .id("np-credits-retry")
                        .cursor_pointer()
                        .text_size(px(12.0))
                        .text_color(gpui_kit::rgba(crate::theme::accent_or_brand(cx)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.current_track.as_ref().map(|c| c.id) == pedida {
                                this.now_credits_for = None;
                                this.now_credits_failed = None;
                                this.fetch_now_credits(cx);
                            }
                        }))
                        .child(self.strings.search_retry),
                )
                .into_any_element();
        }
        if self.now_credits.is_empty() {
            return div()
                .text_size(px(14.0))
                .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                .child("Nada para mostrar.")
                .into_any_element();
        }
        let mut grupos: Vec<(String, Vec<talune_model::Credit>)> = Vec::new();
        for credito in &self.now_credits {
            let papel = credito
                .role
                .clone()
                .unwrap_or_else(|| self.strings.credits_label.to_string());
            match grupos.iter_mut().find(|(r, _)| r == &papel) {
                Some((_, nomes)) => nomes.push(credito.clone()),
                None => grupos.push((papel, vec![credito.clone()])),
            }
        }
        let mut coluna = v_flex().w_full().gap(px(22.0));
        for (g, (papel, nomes)) in grupos.iter().enumerate() {
            let mut linha = h_flex().flex_wrap().gap(px(4.0));
            for (i, credito) in nomes.iter().enumerate() {
                if i > 0 {
                    linha = linha.child(
                        div()
                            .text_size(px(14.0))
                            .text_color(gpui_kit::rgba(NP_GREY))
                            .child(", "),
                    );
                }
                let nome = credito.name.clone();
                match credito.artist_id {
                    Some(id) => {
                        let titulo = nome.clone();
                        // O seguido é ciano, como no TIDAL; o resto é cinza.
                        let cor = if self.liked_artists.contains(&id.0) {
                            NP_CYAN
                        } else {
                            NP_GREY
                        };
                        linha = linha.child(
                            div()
                                .id(format!("np-credit-{g}-{i}"))
                                .cursor_pointer()
                                .hover(|st| st.underline())
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.go_to(
                                        View::ArtistTopTracks {
                                            artist_id: id.0,
                                            artist_title: titulo.clone(),
                                            image: None,
                                        },
                                        cx,
                                    );
                                }))
                                .text_size(px(14.0))
                                .font_weight(gpui_kit::FontWeight::MEDIUM)
                                .text_color(gpui_kit::rgba(cor))
                                .child(nome),
                        );
                    }
                    None => {
                        linha = linha.child(
                            div()
                                .text_size(px(14.0))
                                .font_weight(gpui_kit::FontWeight::MEDIUM)
                                .text_color(gpui_kit::rgba(NP_GREY))
                                .child(nome),
                        );
                    }
                }
            }
            coluna = coluna.child(
                v_flex()
                    .gap(px(3.0))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .text_color(gpui_kit::rgba(0xFFFFFFFF))
                            .child(papel.clone()),
                    )
                    .child(linha),
            );
        }
        coluna.into_any_element()
    }

    /// A aba Lyrics (e o fullscreen): as linhas sincronizadas com seguir,
    /// sync pill e os estados de carregar/erro/vazia/instrumental.
    fn now_lyrics_panel(&self, cx: &mut Context<Self>, largura: f32) -> impl IntoElement {
        div()
            .w_full()
            .h_full()
            .relative()
            .flex()
            .flex_col()
            .child(self.lyrics_scroll_view(self.lyrics_content(cx, true, largura), cx, true))
            .when(
                !self.lyrics_following
                    && self.lyrics.is_some()
                    && largura >= lyrics_follow::SYNC_MIN_WIDTH,
                |d| d.child(self.lyrics_sync_pill(cx, true)),
            )
    }

    /// Avança o fundo giratório pelo relógio: 30 passos por segundo
    /// tocando, costa de 30° na pausa, escala até o alvo em 1,2 s e fim do
    /// fade. Roda no render; quem agenda os renders é a task de 30 Hz
    /// (ver `spawn_np_anim_timer`), nunca daqui.
    fn np_advance(&mut self, cx: &mut Context<Self>) {
        let agora = std::time::Instant::now();
        let tocando = self.playing && self.current_track.is_some();
        if cx.reduce_motion() {
            self.np_last_frame = Some(agora);
            self.np_coast = None;
            self.np_scale = if tocando {
                NP_SCALE_PLAYING
            } else {
                NP_SCALE_PAUSED
            };
            self.np_scale_playing = tocando;
            self.np_scale_t0 = None;
            self.take_np_fade(cx);
            return;
        }
        let dt = self
            .np_last_frame
            .map(|antes| agora.duration_since(antes).as_secs_f32())
            .unwrap_or(1.0 / 60.0)
            .min(0.25);
        if tocando {
            self.np_coast = None;
            if dt >= 1.0 / 30.0 {
                self.np_angle = (self.np_angle + NP_SPIN_DPS * dt).rem_euclid(360.0);
                self.np_last_frame = Some(agora);
            }
        } else {
            if self.np_was_playing {
                self.np_coast = Some(NpCoast {
                    from: self.np_angle,
                    started: agora,
                });
            }
            if let Some(coast) = &self.np_coast {
                let t = (agora - coast.started).as_secs_f32() / NP_COAST_SECS;
                self.np_angle = coast.from + NP_COAST_DEGREES * np_ease_out_cubic(t.min(1.0));
                if t >= 1.0 {
                    self.np_coast = None;
                }
            }
            self.np_last_frame = Some(agora);
        }
        self.np_was_playing = tocando;
        // A escala desliza até o alvo em 1,2 s a partir do valor da troca.
        if tocando != self.np_scale_playing {
            self.np_scale_from = self.np_scale;
            self.np_scale_t0 = Some(agora);
            self.np_scale_playing = tocando;
        }
        let alvo = if tocando {
            NP_SCALE_PLAYING
        } else {
            NP_SCALE_PAUSED
        };
        if let Some(t0) = self.np_scale_t0 {
            let t = (agora - t0).as_secs_f32() / NP_SCALE_SECS;
            self.np_scale = self.np_scale_from + (alvo - self.np_scale_from) * np_ease_out_cubic(t);
            if t >= 1.0 {
                self.np_scale = alvo;
                self.np_scale_t0 = None;
            }
        }
        let fade_pronto = self
            .np_fade_started
            .is_some_and(|t0| agora.duration_since(t0).as_secs_f32() >= NP_FADE_SECS);
        if fade_pronto {
            self.take_np_fade(cx);
        }
    }

    /// Encerra o crossfade: solta as texturas da tira anterior do atlas.
    fn take_np_fade(&mut self, cx: &mut Context<Self>) {
        if let Some(prev) = self.np_strip_prev.take() {
            for frame in prev.frames() {
                cx.drop_image(frame.clone(), None);
            }
        }
        self.np_fade_started = None;
    }

    /// A opacidade da tira atual no crossfade (0→1 em 0,65 s).
    fn np_fade_opacity(&self) -> f32 {
        match self.np_fade_started {
            None => 1.0,
            Some(t0) => {
                let t = t0.elapsed().as_secs_f32() / NP_FADE_SECS;
                np_ease_out_cubic(t)
            }
        }
    }

    /// Monta a tira do fundo para `url`: a desfocada sai do disco quando
    /// há, senão a capa de 256 baixa uma vez e a desfocada é guardada. O
    /// blur e a montagem rodam em `spawn_blocking`; a resposta de outra
    /// capa é descartada.
    fn np_load_strip(&mut self, url: String, cx: &mut Context<Self>) {
        if self.np_strip_for.as_ref() == Some(&url) {
            return;
        }
        self.np_strip_for = Some(url.clone());
        let np_dir = self.dirs.as_ref().map(|d| d.np_backdrop_cache_dir());
        let still_dir = self.dirs.as_ref().map(|d| d.still_cover_cache_dir());
        cx.spawn(async move |this, cx| {
            let dentro = url.clone();
            let prepared = crate::runtime::spawn(async move {
                let baixada = crate::ui::url_redimensionada(&dentro, 256);
                let disco = still_dir
                    .as_ref()
                    .and_then(|dir| crate::still_cover_cache::ler(&dentro, dir));
                let bytes = match disco {
                    Some(bytes) => bytes,
                    None => reqwest::get(&baixada)
                        .await
                        .ok()?
                        .bytes()
                        .await
                        .ok()?
                        .to_vec(),
                };
                if bytes.is_empty() {
                    return None;
                }
                let tint = crate::np_backdrop::accent_tint(&bytes).unwrap_or(0x2A2A2E);
                if let Some(dir) = np_dir.as_ref()
                    && let Some(pequena) = crate::np_backdrop::cached_blurred(&dentro, dir)
                {
                    return tokio::task::spawn_blocking(move || {
                        crate::np_backdrop::assemble(pequena, tint)
                    })
                    .await
                    .ok();
                }
                let (jpeg, strip) = tokio::task::spawn_blocking(move || {
                    let strip = crate::np_backdrop::prepare(&bytes)?;
                    let jpeg = crate::np_backdrop::desfocada_jpeg(&bytes)?;
                    Some((jpeg, strip))
                })
                .await
                .ok()??;
                if let Some(dir) = np_dir.as_ref() {
                    crate::np_backdrop::store_blurred(&dentro, dir, &jpeg);
                }
                Some(strip)
            })
            .await
            .ok()
            .flatten();
            let _ = this.update(cx, |shell, cx| {
                let atual = shell.current_track.as_ref().and_then(|c| c.cover.clone());
                if atual.as_ref() != Some(&url) {
                    return;
                }
                if let Some(prepared) = prepared {
                    shell.take_np_fade(cx);
                    shell.np_strip_prev = shell.np_strip.take();
                    shell.np_fade_started = Some(std::time::Instant::now());
                    shell.np_strip = Some(prepared);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// O fundo do now-playing na raiz: o quadrado giratório de 160 vmax
    /// (tira pré-blurada e saturada, crossfade na troca) sob o scrim duplo
    /// do TIDAL, da titlebar ao pé da janela. Sem tira pronta, a capa
    /// borrada na hora segura a cena.
    fn now_playing_backdrop(&self, titulo_h: f32, largura: f32, altura: f32) -> impl IntoElement {
        let capa = self.current_track.as_ref().and_then(|c| c.cover.clone());
        let regiao_h = (altura - titulo_h).max(0.0);
        let lado = NP_SIDE_VMAX * largura.max(regiao_h) * self.np_scale;
        let x = largura / 2.0 - lado / 2.0;
        let y = regiao_h / 2.0 - lado / 2.0;
        let mut fundo = div()
            .absolute()
            .top(px(titulo_h))
            .left(px(0.0))
            .right(px(0.0))
            .bottom(px(0.0))
            .overflow_hidden()
            .bg(gpui_kit::rgba(0x121214FF));
        // Sem tira (carregando ou sem capa): o blur na hora segura a cena.
        if self.np_strip.is_none() {
            fundo = fundo
                .when_some(capa, |d, url| {
                    d.child(
                        div()
                            .absolute()
                            .inset_0()
                            .child(img(url).size_full().object_fit(ObjectFit::Cover)),
                    )
                })
                .child(div().absolute().inset_0().backdrop_blur(px(28.0)));
        }
        // A tira anterior embaixo e a atual em cima, entrando no fade.
        if let Some(prev) = &self.np_strip_prev {
            let quadro = prev.frame(self.np_angle).clone();
            fundo = fundo.child(
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(lado))
                    .h(px(lado))
                    .child(img(quadro).size_full()),
            );
        }
        if let Some(atual) = &self.np_strip {
            let quadro = atual.frame(self.np_angle).clone();
            fundo = fundo.child(
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(lado))
                    .h(px(lado))
                    .opacity(self.np_fade_opacity())
                    .child(img(quadro).size_full()),
            );
        }
        fundo
            .child(div().absolute().inset_0().bg(linear_gradient(
                180.0,
                linear_color_stop(gpui_kit::rgba(0x000000D9), 0.0),
                linear_color_stop(gpui_kit::rgba(0x00000000), 0.55),
            )))
            .child(div().absolute().inset_0().bg(linear_gradient(
                0.0,
                linear_color_stop(gpui_kit::rgba(0x000000A6), 0.0),
                linear_color_stop(gpui_kit::rgba(0x00000000), 0.5),
            )))
    }

    /// O now-playing em tela cheia do TIDAL: a capa sobre o blur dela,
    /// com as pills no topo direito e a coluna da aba ao lado. Só pinta o
    /// miolo (acima da barra, ou a janela toda em fullscreen); o fundo vai
    /// na raiz, atrás da barra.
    fn now_playing(&mut self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        // As buscas da aba pedem ao mostrar, como no TidalFast.
        match self.now_tab {
            Some(NowPlayingTab::Similar) => {
                self.fetch_now_similar(cx);
                if let Some(artist_id) = self
                    .current_track
                    .as_ref()
                    .and_then(|c| c.artist_ids.first().copied())
                {
                    self.fetch_now_artist_radio(artist_id, cx);
                }
            }
            Some(NowPlayingTab::Credits) => self.fetch_now_credits(cx),
            Some(NowPlayingTab::Lyrics) if self.lyrics.is_none() && !self.lyrics_loading => {
                self.fetch_lyrics_current(cx);
            }
            _ => {}
        }
        let capa_url = self.current_track.as_ref().and_then(|c| c.cover.clone());
        let loop_frame = self.cover_frame();
        let viewport = window.viewport_size();
        let largura_janela = viewport.width.as_f32();
        let titulo_cliente = !cfg!(target_os = "linux")
            || matches!(
                window.window_decorations(),
                gpui_kit::Decorations::Client { .. }
            );
        let titulo_h = if titulo_cliente {
            size::PLAYER_ACTION
        } else {
            0.0
        };
        // A fila flutuante rouba a direita; a capa centraliza no resto.
        let mut largura_area = largura_janela;
        if self.queue_open {
            largura_area -= 12.0 + size::QUEUE_PANEL + 8.0;
        }
        // Em fullscreen (F11) a vista é a janela toda: sem titlebar, sem barra.
        let tela_cheia = window.is_fullscreen();
        let altura_area = if tela_cheia {
            viewport.height.as_f32()
        } else {
            (viewport.height.as_f32() - titulo_h).max(0.0)
        };
        let fundo = if tela_cheia {
            altura_area
        } else {
            (altura_area - size::PLAYER_BAR).max(0.0)
        };
        let abas = self.now_tabs();
        let aba = self.now_tab.filter(|tab| abas.contains(tab));
        let placement = now_playing_place(largura_area, altura_area, 0.0, fundo, aba.is_some());
        // A fileira do topo, da direita para a esquerda: fechar, expandir
        // e as pills (a aberta branca com texto preto, as outras cinza).
        let mut fileira = h_flex().gap(px(6.0)).items_center();
        for tab in &abas {
            let tab = *tab;
            let (slug, rotulo) = match tab {
                NowPlayingTab::Similar => ("similar", self.strings.similar_tracks),
                NowPlayingTab::Credits => ("credits", self.strings.credits_label),
                NowPlayingTab::Lyrics => ("lyrics", self.strings.lyrics_tab),
            };
            let selecionada = aba == Some(tab);
            fileira = fileira.child(
                div()
                    .id(format!("np-tab-{slug}"))
                    .h(px(30.0))
                    .px(px(11.0))
                    .flex()
                    .items_center()
                    .rounded_full()
                    .cursor_pointer()
                    .bg(gpui_kit::rgba(if selecionada {
                        0xFFFFFFFF
                    } else {
                        0x00000000
                    }))
                    .text_size(px(14.0))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(gpui_kit::rgba(if selecionada {
                        0x101010FF
                    } else {
                        NP_GREY
                    }))
                    .hover(|st| {
                        if selecionada {
                            st
                        } else {
                            st.text_color(gpui_kit::rgba(0xFFFFFFFF))
                        }
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let atual = this.now_tab;
                        this.set_now_tab(if atual == Some(tab) { None } else { Some(tab) }, cx);
                    }))
                    .child(rotulo),
            );
        }
        // O expandir é o F11: a janela cheia sem titlebar nem barra.
        let simbolo_expandir = if tela_cheia {
            "bx-collapse"
        } else {
            "bx-expand"
        };
        fileira = fileira
            .child(
                div()
                    .id("np-expand")
                    .w(px(30.0))
                    .h(px(30.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .cursor_pointer()
                    .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                    .on_click(cx.listener(|_this, _, window, _cx| {
                        window.toggle_fullscreen();
                    }))
                    .child(icon_sized(simbolo_expandir, NP_GREY, 16.0)),
            )
            .child(
                div()
                    .id("np-close")
                    .w(px(30.0))
                    .h(px(30.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .cursor_pointer()
                    .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                    .on_click(cx.listener(|this, _, _, cx| this.go_back(cx)))
                    .child(icon_sized("bx-chevron-down", NP_GREY, 16.0)),
            );
        let mut miolo = div().w_full().h_full().relative().overflow_hidden().child(
            div()
                .absolute()
                .top(px(15.0))
                .left(px(24.0))
                .right(px(22.0))
                .h(px(30.0))
                .flex()
                .justify_end()
                .child(fileira),
        );
        // A capa, quadrada e sem cantos, com sombra e um fio claro na
        // borda (o loop animado pinta sobre a fixa, quando há).
        if let Some(rect) = placement.cover {
            let mut capa = div()
                .id("np-cover")
                .absolute()
                .left(px(rect.x))
                .top(px(rect.y))
                .w(px(rect.w))
                .h(px(rect.h))
                .rounded(px(0.0))
                .shadow_lg()
                .overflow_hidden()
                .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                .border_1()
                .border_color(gpui_kit::rgba(0xFFFFFF12));
            match capa_url.clone() {
                Some(url) => {
                    capa = capa.child(img(url).size_full().object_fit(ObjectFit::Cover));
                }
                None => {
                    capa = capa
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon("bx-music", color::TEXT_MUTED));
                }
            }
            if let Some(frame) = loop_frame {
                capa = capa.child(
                    div()
                        .id("now-playing-cover-loop")
                        .absolute()
                        .left(px(0.0))
                        .top(px(0.0))
                        .size_full()
                        .child(img(frame).size_full().object_fit(ObjectFit::Cover)),
                );
            }
            miolo = miolo.child(capa);
        }
        // A coluna da aba ao lado da capa (as letras rolam por conta
        // própria; Similar e Credits rolam na coluna).
        if let Some(rect) = placement.content
            && let Some(aba) = aba
        {
            let (id, rola) = match aba {
                NowPlayingTab::Similar => ("np-panel-similar", true),
                NowPlayingTab::Credits => ("np-panel-credits", true),
                NowPlayingTab::Lyrics => ("np-panel-lyrics", false),
            };
            let painel = match aba {
                NowPlayingTab::Similar => self.now_similar_panel(cx).into_any_element(),
                NowPlayingTab::Credits => self.now_credits_panel(cx).into_any_element(),
                NowPlayingTab::Lyrics => {
                    self.now_lyrics_panel(cx, largura_janela).into_any_element()
                }
            };
            miolo = miolo.child(
                div()
                    .id(id)
                    .absolute()
                    .left(px(rect.x))
                    .top(px(rect.y))
                    .w(px(rect.w))
                    .h(px(rect.h))
                    .when(rola, |d| d.overflow_y_scroll())
                    .child(painel),
            );
        }
        miolo
    }

    fn player_pill(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let titulo = self
            .current_track
            .as_ref()
            .map(|c| c.title.clone())
            .unwrap_or_else(|| "Nada tocando".into());
        let artista = self
            .current_track
            .as_ref()
            .map(|c| c.artist.clone())
            .unwrap_or_else(|| "Escolha uma faixa".into());
        let origem_atual = self.linha_origem();
        let capa = self
            .current_track
            .as_ref()
            .and_then(|c| c.cover.clone())
            .map(|u| crate::ui::url_redimensionada(&u, 160));
        let duracao = self
            .current_track
            .as_ref()
            .map(|c| f64::from(c.duration_secs))
            .unwrap_or(0.0);
        let fracao: f32 = self.fracao_posicao(duracao);
        let weak_seek = cx.entity().downgrade();
        let weak_vol = cx.entity().downgrade();
        div()
            .w_full()
            .flex()
            .justify_center()
            .px(px(16.0))
            .pt(px(12.0))
            .pb(px(12.0))
            .child(
                div()
                    .id("player-pill")
                    .block_mouse_except_scroll()
                    .relative()
                    .w_full()
                    .max_w(px(960.0))
                    .rounded(px(size::RADIUS_XL))
                    .border_1()
                    .border_color(gpui_kit::rgba(color::BORDER))
                    .when(self.settings.transparency, |d| {
                        d.backdrop_blur(px(24.0))
                            .backdrop_tint(gpui_kit::rgba(color::PLAYER_TINT), 0.78)
                    })
                    .when(!self.settings.transparency, |d| {
                        d.bg(gpui_kit::rgba(color::SURFACE))
                    })
                    .px(px(12.0))
                    .py(px(4.0))
                    .overflow_hidden()
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .gap(px(16.0))
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .id("pill-shuffle")
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.shuffle = !this.shuffle;
                                                this.enviar_shuffle(cx);
                                                cx.notify();
                                            }))
                                            .child(icon_sized(
                                                "bx-shuffle",
                                                if self.shuffle {
                                                    crate::theme::accent_or_brand(cx)
                                                } else {
                                                    color::TEXT_SECONDARY
                                                },
                                                size::PLAYER_ICON,
                                            )),
                                    )
                                    .child(
                                        div()
                                            .id("pill-prev")
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                if let Some(handle) = &this.engine {
                                                    handle.send(talune_engine::Command::Prev);
                                                }
                                                cx.notify();
                                            }))
                                            .child(icon_sized(
                                                "bx-skip-previous",
                                                color::TEXT_PRIMARY,
                                                size::PLAYER_ICON,
                                            )),
                                    )
                                    .child(
                                        div()
                                            .id("pill-toggle")
                                            .w(px(40.0))
                                            .h(px(40.0))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded(px(999.0))
                                            .bg(gpui_kit::rgba(color::TEXT_PRIMARY))
                                            .cursor_pointer()
                                            .on_click(
                                                cx.listener(|this, _, _, cx| this.toggle_play(cx)),
                                            )
                                            .child(icon_sized(
                                                if self.playing { "bx-pause" } else { "bx-play" },
                                                color::BACKGROUND,
                                                size::PLAYER_ICON,
                                            )),
                                    )
                                    .child(
                                        div()
                                            .id("pill-next")
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                if let Some(handle) = &this.engine {
                                                    handle.send(talune_engine::Command::Next);
                                                }
                                                cx.notify();
                                            }))
                                            .child(icon_sized(
                                                "bx-skip-next",
                                                color::TEXT_PRIMARY,
                                                size::PLAYER_ICON,
                                            )),
                                    )
                                    .child(
                                        div()
                                            .id("pill-repeat")
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.repeat_mode = match this.repeat_mode {
                                                    talune_engine::RepeatMode::Off => {
                                                        talune_engine::RepeatMode::Context
                                                    }
                                                    talune_engine::RepeatMode::Context => {
                                                        talune_engine::RepeatMode::Track
                                                    }
                                                    talune_engine::RepeatMode::Track => {
                                                        talune_engine::RepeatMode::Off
                                                    }
                                                };
                                                if let Some(handle) = &this.engine {
                                                    handle.send(talune_engine::Command::Repeat(
                                                        this.repeat_mode,
                                                    ));
                                                }
                                                cx.notify();
                                            }))
                                            .child(icon_sized(
                                                "bx-repeat",
                                                if self.repeat_mode
                                                    != talune_engine::RepeatMode::Off
                                                {
                                                    crate::theme::accent_or_brand(cx)
                                                } else {
                                                    color::TEXT_SECONDARY
                                                },
                                                size::PLAYER_ICON,
                                            )),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .items_center()
                                    .gap(px(12.0))
                                    // No fullscreen a capa grande já ocupa a tela: só a
                                    // miniatura some (título, transporte e seek ficam).
                                    .when(cover_shown(&self.view), |d| {
                                        d.child(match capa {
                                            Some(url) => div()
                                                .id("pill-cover")
                                                .w(px(size::COVER_PLAYER))
                                                .h(px(size::COVER_PLAYER))
                                                .flex_shrink_0()
                                                .relative()
                                                .rounded(px(size::RADIUS_ART))
                                                .overflow_hidden()
                                                .cursor_pointer()
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    if this.current_track.is_some() {
                                                        this.go_to(View::NowPlaying, cx);
                                                    }
                                                }))
                                                .child(
                                                    img(url)
                                                        .size_full()
                                                        .object_fit(ObjectFit::Cover)
                                                        .rounded(px(size::RADIUS_ART)),
                                                )
                                                .into_any_element(),
                                            None => div()
                                                .w(px(size::COVER_PLAYER))
                                                .h(px(size::COVER_PLAYER))
                                                .flex_shrink_0()
                                                .rounded(px(size::RADIUS_ART))
                                                .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                                                .into_any_element(),
                                        })
                                    })
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap(px(2.0))
                                            .child(
                                                h_flex()
                                                    .min_w_0()
                                                    .items_center()
                                                    .gap(px(12.0))
                                                    .child(
                                                        v_flex()
                                                            .min_w_0()
                                                            .gap(px(2.0))
                                                            .child(
                                                                div()
                                                                    .id("pill-title")
                                                    .cursor_pointer()
                                                    .hover(|st| st.underline())
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.open_album_da_faixa(cx);
                                                    }))
                                                    .min_w_0()
                                                    .line_clamp(1)
                                                    .overflow_hidden()
                                                    .text_size(px(14.0))
                                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                                    .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                                    .child(titulo),
                                            )
                                            .child(
                                                div()
                                                    .id("pill-artist")
                                                    .cursor_pointer()
                                                    .hover(|st| st.underline())
                                                    .when(self.current_track.is_none(), |d| {
                                                        d.w(px(80.0))
                                                            .h(px(12.0))
                                                            .rounded(px(4.0))
                                                            .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                                                    })
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        if let Some(id) = this
                                                            .current_track
                                                            .as_ref()
                                                            .and_then(|c| c.artist_ids.first().copied())
                                                        {
                                                            this.open_artist_by_id(id, cx);
                                                        }
                                                    }))
                                                    .min_w_0()
                                                    .line_clamp(1)
                                                    .overflow_hidden()
                                                    .text_size(px(12.0))
                                                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                                    .when(self.current_track.is_some(), |d| d.child(artista)),
                                            )
                                            .when(origem_atual.is_some(), |d| {
                                                let (texto, destino) = origem_atual.clone().unwrap();
                                                d.child(
                                                    div()
                                                        .id("pill-origin")
                                                        .min_w_0()
                                                        .line_clamp(1)
                                                        .text_size(px(12.0))
                                                        .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                                        .when(destino.is_some(), |d| {
                                                            d.cursor_pointer()
                                                                .hover(|st| {
                                                                    st.text_color(gpui_kit::rgba(color::TEXT_PRIMARY)).underline()
                                                                })
                                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                                    if let Some(destino) = destino.clone() {
                                                                        this.abrir_origem(destino, cx);
                                                                    }
                                                                }))
                                                        })
                                                        .child(texto),
                                                )
                                            })
                                            .when(self.current_track.is_none(), |d| {
                                                d.child(
                                                    div()
                                                        .w(px(56.0))
                                                        .h(px(12.0))
                                                        .rounded(px(4.0))
                                                        .bg(gpui_kit::rgba(color::SURFACE_RAISED)),
                                                )
                                            })
                                            )
                                            .child(
                                                div()
                                                    .id("pill-heart")
                                                    .w(px(36.0))
                                                    .h(px(36.0))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .cursor_pointer()
                                                    .rounded(px(999.0))
                                                    .hover(|st| {
                                                        st.bg(gpui_kit::rgba(color::OVERLAY_HOVER))
                                                    })
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        if let Some(track_id) =
                                                            this.current_track.as_ref().map(|c| c.id)
                                                        {
                                                            this.alternar_favorito(
                                                                talune_model::FavoriteItem::Track(
                                                                    talune_model::TrackId(track_id),
                                                                ),
                                                                cx,
                                                            );
                                                        }
                                                    }))
                                                    .child(icon(
                                                        if self.current_track.as_ref().is_some_and(|c| {
                                                            self.liked_tracks.contains(&c.id)
                                                        }) {
                                                            "bx-heart-filled"
                                                        } else {
                                                            "bx-heart"
                                                        },
                                                        if self.current_track.as_ref().is_some_and(|c| {
                                                            self.liked_tracks.contains(&c.id)
                                                        }) {
                                                            crate::theme::accent_or_brand(cx)
                                                        } else {
                                                            color::TEXT_SECONDARY
                                                        },
                                                    )),
                                            )
                                            .child(
                                                div()
                                                    .id("pill-dots")
                                                    .w(px(36.0))
                                                    .h(px(36.0))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .cursor_pointer()
                                                    .rounded(px(999.0))
                                                    .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                                            if let Some(dt) = this.detail_track_atual() {
                                                                this.open_context_menu(
                                                                    MenuAlvo::Track(dt),
                                                                    event.position.x.as_f32(),
                                                                    event.position.y.as_f32(),
                                                                    cx,
                                                                );
                                                            }
                                                        }),
                                                    )
                                                    .child(icon(
                                                        "bx-dots-horizontal",
                                                        color::TEXT_SECONDARY,
                                                    )),
                                            )
                                            )
                                                                                        .child(
                                                div()
                                                    .id("pill-seek-track")
                                                    .w_full()
                                                    .h(px(16.0))
                                                    .flex()
                                                    .items_center()
                                                    .cursor_pointer()
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                                            this.seek_dragging = true;
                                                            if let (Some(bounds), Some(dur)) = (
                                                                this.seek_bounds,
                                                                this.current_track.as_ref().map(|c| f64::from(c.duration_secs)),
                                                            ) && dur > 0.0
                                                                && bounds.size.width.as_f32() > 0.0
                                                            {
                                                                this.preview_seek(fraction_at(
                                                                    bounds,
                                                                    event.position,
                                                                    Axis::Horizontal,
                                                                ));
                                                            }
                                                            cx.notify();
                                                        }),
                                                    )
                                                    .on_drag(SeekDrag, |_, _, _, cx| {
                                                        cx.new(|_| SliderDragGhost)
                                                    })
                                                    .on_drag_move(cx.listener(
                                                        |this, event: &DragMoveEvent<SeekDrag>, _, cx| {
                                                            if this.seek_dragging
                                                                && let Some(bounds) = this.seek_bounds
                                                                && let Some(dur) = this
                                                                    .current_track
                                                                    .as_ref()
                                                                    .map(|c| f64::from(c.duration_secs))
                                                                && dur > 0.0
                                                                && bounds.size.width.as_f32() > 0.0
                                                            {
                                                                this.preview_seek(fraction_at(
                                                                    bounds,
                                                                    event.event.position,
                                                                    Axis::Horizontal,
                                                                ));
                                                            }
                                                            cx.notify();
                                                        },
                                                    ))
                                                    .on_mouse_up(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _: &MouseUpEvent, _, cx| {
                                                            this.commit_seek_preview(cx);
                                                        }),
                                                    )
                                                    .on_mouse_up_out(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _: &MouseUpEvent, _, cx| {
                                                            this.commit_seek_preview(cx);
                                                        }),
                                                    )
                                                    .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                                                        this.seek_hover = *hovered;
                                                        cx.notify();
                                                    }))
                                                    .on_prepaint(move |bounds, _, cx| {
                                                        let _ = weak_seek.update(cx, |shell, _| {
                                                            shell.seek_bounds = Some(bounds);
                                                        });
                                                    })
                                                    .child(
                                                    div()
                                                        .relative()
                                                        .w_full()
                                                        .h(px(4.0))
                                                        .rounded(px(999.0))
                                                        .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                                                        .child(
                                                            div()
                                                                .w(relative(fracao))
                                                                .h(px(4.0))
                                                                .rounded(px(999.0))
                                                                .bg(gpui_kit::rgba(crate::theme::accent_or_brand(cx))),
                                                        )
                                                        .when(self.seek_hover || self.seek_dragging, |d| {
                                                            d.child(
                                                                div()
                                                                    .id("pill-seek-thumb")
                                                                    .absolute()
                                                                    .left(relative(fracao))
                                                                    .top(px(-4.0))
                                                                    .ml(px(-6.0))
                                                                    .w(px(12.0))
                                                                    .h(px(12.0))
                                                                    .rounded(px(999.0))
                                                                    .border_2()
                                                                    .border_color(gpui_kit::rgba(color::accent_tint(crate::theme::accent_or_brand(cx))))
                                                                    .bg(gpui_kit::rgba(color::TEXT_PRIMARY)),
                                                            )
                                                        }),
                                                ),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .id("pill-volume")
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if this.volume > 0.0 {
                                            this.prev_volume = this.volume;
                                            this.volume = 0.0;
                                        } else {
                                            this.volume = this.prev_volume.max(0.01);
                                        }
                                        if let Some(handle) = &this.engine {
                                            handle.send(talune_engine::Command::SetVolume(
                                                this.volume,
                                            ));
                                        }
                                        cx.notify();
                                    }))
                                    .child(icon_sized(
                                        if self.volume <= 0.0 {
                                            "bx-volume-mute"
                                        } else {
                                            "bx-volume-full"
                                        },
                                        color::TEXT_SECONDARY,
                                        size::PLAYER_ICON,
                                    )),
                            )
                                                        .child(
                                div()
                                    .id("pill-volume-track")
                                    .w(px(64.0))
                                    .h(px(16.0))
                                    .flex()
                                    .items_center()
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                            if let Some(bounds) = this.volume_bounds
                                                && bounds.size.width.as_f32() > 0.0
                                            {
                                                this.apply_volume(
                                                    fraction_at(
                                                        bounds,
                                                        event.position,
                                                        Axis::Horizontal,
                                                    ),
                                                    cx,
                                                );
                                            } else {
                                                this.volume_dragging = true;
                                                cx.notify();
                                            }
                                        }),
                                    )
                                    .on_drag(VolumeDrag, |_, _, _, cx| {
                                        cx.new(|_| SliderDragGhost)
                                    })
                                    .on_drag_move(cx.listener(
                                        |this, event: &DragMoveEvent<VolumeDrag>, _, cx| {
                                            if this.volume_dragging
                                                && let Some(bounds) = this.volume_bounds
                                                && bounds.size.width.as_f32() > 0.0
                                            {
                                                this.apply_volume(
                                                    fraction_at(
                                                        bounds,
                                                        event.event.position,
                                                        Axis::Horizontal,
                                                    ),
                                                    cx,
                                                );
                                            }
                                        },
                                    ))
                                    .on_mouse_up(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseUpEvent, _, cx| {
                                            this.end_volume_drag(cx);
                                        }),
                                    )
                                    .on_mouse_up_out(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseUpEvent, _, cx| {
                                            this.end_volume_drag(cx);
                                        }),
                                    )
                                    .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                                        this.volume_hover = *hovered;
                                        cx.notify();
                                    }))
                                    .on_prepaint(move |bounds, _, cx| {
                                        let _ = weak_vol.update(cx, |shell, _| {
                                            shell.volume_bounds = Some(bounds);
                                        });
                                    })
                                    .child(
                                    div()
                                        .relative()
                                        .w_full()
                                        .h(px(4.0))
                                        .rounded(px(999.0))
                                        .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                                        .child(
                                            div()
                                                .w(relative(self.volume.clamp(0.0, 1.0)))
                                                .h(px(4.0))
                                                .rounded(px(999.0))
                                                .bg(gpui_kit::rgba(color::TEXT_SECONDARY)),
                                        )
                                        .when(self.volume_hover || self.volume_dragging, |d| {
                                            d.child(
                                                div()
                                                    .id("pill-volume-track-thumb")
                                                    .absolute()
                                                    .left(relative(self.volume.clamp(0.0, 1.0)))
                                                    .top(px(-4.0))
                                                    .ml(px(-6.0))
                                                    .w(px(12.0))
                                                    .h(px(12.0))
                                                    .rounded(px(999.0))
                                                    .border_2()
                                                    .border_color(gpui_kit::rgba(color::accent_tint(crate::theme::accent_or_brand(cx))))
                                                    .bg(gpui_kit::rgba(color::TEXT_PRIMARY)),
                                            )
                                        }),
                                ),
                            )
                            .child(
                                div()
                                    .id("pill-lyrics")
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.toggle_lyrics(cx);
                                    }))
                                    .child(icon_sized(
                                        "bx-captions",
                                        if self.lyrics_panel_open {
                                            crate::theme::accent_or_brand(cx)
                                        } else {
                                            color::TEXT_SECONDARY
                                        },
                                        size::PLAYER_ICON,
                                    )),
                            )
                            .child(
                                div()
                                    .id("pill-queue")
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.queue_open = !this.queue_open;
                                        cx.notify();
                                    }))
                                    .child(icon_sized(
                                        "bx-queue",
                                        if self.queue_open {
                                            crate::theme::accent_or_brand(cx)
                                        } else {
                                            color::TEXT_SECONDARY
                                        },
                                        size::PLAYER_ICON,
                                    )),
                            )
                            .when(self.settings.quality_badge, |d| {
                                d.child(
                                    div()
                                        .id("pill-quality")
                                        .px(px(8.0))
                                        .py(px(2.0))
                                        .rounded(px(999.0))
                                        .when(self.quality_bordered(), |d| {
                                            d.border_1().border_color(gpui_kit::rgba(
                                                self.quality_color(),
                                            ))
                                        })
                                        .text_size(px(10.0))
                                        .font_weight(gpui_kit::FontWeight::BOLD)
                                        .text_color(gpui_kit::rgba(self.quality_color()))
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.quality_popover_open =
                                                !this.quality_popover_open;
                                            cx.notify();
                                        }))
                                        .child(self.quality_label()),
                                )
                            }),
                    ),
            )
    }

    fn seek_track(
        &self,
        cx: &mut Context<Self>,
        weak_seek: gpui_kit::WeakEntity<Self>,
        fracao: f32,
    ) -> impl IntoElement {
        div()
            .id("seek-track")
            .flex_1()
            .h(px(16.0))
            .flex()
            .items_center()
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.seek_dragging = true;
                    if let (Some(bounds), Some(dur)) = (
                        this.seek_bounds,
                        this.current_track
                            .as_ref()
                            .map(|c| f64::from(c.duration_secs)),
                    ) && dur > 0.0
                        && bounds.size.width.as_f32() > 0.0
                    {
                        this.preview_seek(fraction_at(bounds, event.position, Axis::Horizontal));
                    }
                    cx.notify();
                }),
            )
            .on_drag(SeekDrag, |_, _, _, cx| cx.new(|_| SliderDragGhost))
            .on_drag_move(cx.listener(|this, event: &DragMoveEvent<SeekDrag>, _, cx| {
                if this.seek_dragging
                    && let Some(bounds) = this.seek_bounds
                    && let Some(dur) = this
                        .current_track
                        .as_ref()
                        .map(|c| f64::from(c.duration_secs))
                    && dur > 0.0
                    && bounds.size.width.as_f32() > 0.0
                {
                    this.preview_seek(fraction_at(bounds, event.event.position, Axis::Horizontal));
                }
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, cx| {
                    this.commit_seek_preview(cx);
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, cx| {
                    this.commit_seek_preview(cx);
                }),
            )
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                this.seek_hover = *hovered;
                cx.notify();
            }))
            .on_prepaint(move |bounds, _, cx| {
                let _ = weak_seek.update(cx, |shell, _| {
                    shell.seek_bounds = Some(bounds);
                });
            })
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(4.0))
                    .rounded(px(999.0))
                    .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                    .child(
                        div()
                            .w(relative(fracao))
                            .h(px(4.0))
                            .rounded(px(999.0))
                            .bg(gpui_kit::rgba(crate::theme::accent_or_brand(cx))),
                    )
                    .when(self.seek_hover || self.seek_dragging, |d| {
                        d.child(
                            div()
                                .id("seek-thumb")
                                .absolute()
                                .left(relative(fracao))
                                .top(px(-4.0))
                                .ml(px(-6.0))
                                .w(px(12.0))
                                .h(px(12.0))
                                .rounded(px(999.0))
                                .border_2()
                                .border_color(gpui_kit::rgba(color::accent_tint(
                                    crate::theme::accent_or_brand(cx),
                                )))
                                .bg(gpui_kit::rgba(color::TEXT_PRIMARY)),
                        )
                    }),
            )
    }

    fn transport_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .items_center()
            .gap(px(16.0))
            .child(
                div()
                    .id("toggle-shuffle")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.shuffle = !this.shuffle;
                        this.enviar_shuffle(cx);
                        cx.notify();
                    }))
                    .child(icon_sized(
                        "bx-shuffle",
                        if self.shuffle {
                            crate::theme::accent_or_brand(cx)
                        } else {
                            color::TEXT_SECONDARY
                        },
                        size::PLAYER_ICON,
                    )),
            )
            .child(
                div()
                    .id("player-prev")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(handle) = &this.engine {
                            handle.send(talune_engine::Command::Prev);
                        }
                        cx.notify();
                    }))
                    .child(icon_sized(
                        "bx-skip-previous",
                        color::TEXT_PRIMARY,
                        size::PLAYER_ICON,
                    )),
            )
            .child(
                div()
                    .id("toggle-play")
                    .w(px(40.0))
                    .h(px(40.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(999.0))
                    .bg(gpui_kit::rgba(color::TEXT_PRIMARY))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_play(cx)))
                    .child(icon_sized(
                        if self.playing { "bx-pause" } else { "bx-play" },
                        color::BACKGROUND,
                        size::PLAYER_ICON,
                    )),
            )
            .child(
                div()
                    .id("player-next")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(handle) = &this.engine {
                            handle.send(talune_engine::Command::Next);
                        }
                        cx.notify();
                    }))
                    .child(icon_sized(
                        "bx-skip-next",
                        color::TEXT_PRIMARY,
                        size::PLAYER_ICON,
                    )),
            )
            .child(
                div()
                    .id("toggle-repeat")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.repeat_mode = match this.repeat_mode {
                            talune_engine::RepeatMode::Off => talune_engine::RepeatMode::Context,
                            talune_engine::RepeatMode::Context => talune_engine::RepeatMode::Track,
                            talune_engine::RepeatMode::Track => talune_engine::RepeatMode::Off,
                        };
                        if let Some(handle) = &this.engine {
                            handle.send(talune_engine::Command::Repeat(this.repeat_mode));
                        }
                        cx.notify();
                    }))
                    .child(icon_sized(
                        "bx-repeat",
                        if self.repeat_mode != talune_engine::RepeatMode::Off {
                            crate::theme::accent_or_brand(cx)
                        } else {
                            color::TEXT_SECONDARY
                        },
                        size::PLAYER_ICON,
                    )),
            )
    }

    fn player_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let ctrl = |name: &str, tint: u32| icon(name, tint);
        let capa_atual = self
            .current_track
            .as_ref()
            .and_then(|c| c.cover.clone())
            .map(|u| crate::ui::url_redimensionada(&u, 160));
        let titulo_atual = self
            .current_track
            .as_ref()
            .map(|c| c.title.clone())
            .unwrap_or_else(|| "Nada tocando".into());
        let artista_atual = self
            .current_track
            .as_ref()
            .map(|c| c.artist.clone())
            .unwrap_or_else(|| "Escolha uma faixa".into());
        let origem_atual = self.linha_origem();
        let duracao = self
            .current_track
            .as_ref()
            .map(|c| f64::from(c.duration_secs))
            .unwrap_or(0.0);
        let fracao: f32 = self.fracao_posicao(duracao);
        let posicao_txt = fmt_mmss(self.position_secs);
        let duracao_txt = fmt_mmss(duracao);
        let weak_seek = cx.entity().downgrade();
        h_flex()
            .id("player-bar")
            .block_mouse_except_scroll()
            .h(px(size::PLAYER_BAR))
            .w_full()
            .flex_shrink_0()
            .items_center()
            .px(px(16.0))
            .py(px(8.0))
            .gap(px(16.0))
            .when(self.view != View::NowPlaying, |d| {
                d.border_t_1().border_color(gpui_kit::rgba(color::BORDER))
            })
            .when(self.settings.transparency, |d| {
                d.backdrop_blur(px(24.0))
                    .backdrop_tint(gpui_kit::rgba(color::PLAYER_TINT), 0.78)
            })
            .when(!self.settings.transparency, |d| {
                d.bg(gpui_kit::rgba(color::SURFACE))
            })
            // Sobre o now-playing o fundo some: a barra flutua transparente
            // sobre o blur da capa, como no TIDAL.
            .when(
                self.view == View::NowPlaying && !self.settings.transparency,
                |d| d.bg(gpui_kit::rgba(0x00000000)),
            )
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(px(12.0))
                    // No fullscreen a capa grande já ocupa a tela: só a
                    // miniatura some (título, transporte e seek ficam).
                    .when(cover_shown(&self.view), |d| {
                        d.child(
                            div()
                                .id("open-now-playing")
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.go_to(View::NowPlaying, cx);
                                    cx.notify();
                                }))
                                .child(match capa_atual {
                                    Some(url) => div()
                                        .w(px(size::COVER_PLAYER))
                                        .h(px(size::COVER_PLAYER))
                                        .flex_shrink_0()
                                        .relative()
                                        .rounded(px(8.0))
                                        .overflow_hidden()
                                        .child(
                                            img(url)
                                                .size_full()
                                                .object_fit(ObjectFit::Cover)
                                                .rounded(px(8.0)),
                                        )
                                        .into_any_element(),
                                    None => div()
                                        .w(px(size::COVER_PLAYER))
                                        .h(px(size::COVER_PLAYER))
                                        .flex_shrink_0()
                                        .rounded(px(8.0))
                                        .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                                        .into_any_element(),
                                }),
                        )
                    })
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w_0()
                            .items_center()
                            .gap(px(12.0))
                            .child(
                                v_flex()
                                    .min_w_0()
                                    .gap(px(2.0))
                                    .child(
                                        div()
                                            .id("player-title")
                                            .cursor_pointer()
                                            .hover(|st| st.underline())
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.open_album_da_faixa(cx);
                                            }))
                                            .min_w_0()
                                            .line_clamp(1)
                                            .text_size(px(14.0))
                                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                            .text_color(gpui_kit::rgba(color::TEXT_PRIMARY))
                                            .child(titulo_atual),
                                    )
                                    .child(
                                        div()
                                            .id("player-artist")
                                            .cursor_pointer()
                                            .hover(|st| st.underline())
                                            .when(self.current_track.is_none(), |d| {
                                                d.w(px(88.0))
                                                    .h(px(12.0))
                                                    .rounded(px(4.0))
                                                    .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                                            })
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                if let Some(id) = this
                                                    .current_track
                                                    .as_ref()
                                                    .and_then(|c| c.artist_ids.first().copied())
                                                {
                                                    this.open_artist_by_id(id, cx);
                                                }
                                            }))
                                            .min_w_0()
                                            .line_clamp(1)
                                            .text_size(px(12.0))
                                            .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                            .when(self.current_track.is_some(), |d| {
                                                d.child(artista_atual)
                                            }),
                                    )
                                    .when(origem_atual.is_some(), |d| {
                                        let (texto, destino) = origem_atual.clone().unwrap();
                                        d.child(
                                            div()
                                                .id("player-origin")
                                                .min_w_0()
                                                .line_clamp(1)
                                                .text_size(px(12.0))
                                                .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                                .when(destino.is_some(), |d| {
                                                    d.cursor_pointer()
                                                        .hover(|st| {
                                                            st.text_color(gpui_kit::rgba(
                                                                color::TEXT_PRIMARY,
                                                            ))
                                                            .underline()
                                                        })
                                                        .on_click(cx.listener(
                                                            move |this, _, _, cx| {
                                                                if let Some(destino) =
                                                                    destino.clone()
                                                                {
                                                                    this.abrir_origem(destino, cx);
                                                                }
                                                            },
                                                        ))
                                                })
                                                .child(texto),
                                        )
                                    })
                                    .when(self.current_track.is_none(), |d| {
                                        d.child(
                                            div()
                                                .w(px(64.0))
                                                .h(px(12.0))
                                                .rounded(px(4.0))
                                                .bg(gpui_kit::rgba(color::SURFACE_RAISED)),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .id("player-heart")
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if let Some(track_id) =
                                            this.current_track.as_ref().map(|c| c.id)
                                        {
                                            this.alternar_favorito(
                                                talune_model::FavoriteItem::Track(
                                                    talune_model::TrackId(track_id),
                                                ),
                                                cx,
                                            );
                                        }
                                    }))
                                    .child(ctrl(
                                        if self
                                            .current_track
                                            .as_ref()
                                            .is_some_and(|c| self.liked_tracks.contains(&c.id))
                                        {
                                            "bx-heart-filled"
                                        } else {
                                            "bx-heart"
                                        },
                                        if self
                                            .current_track
                                            .as_ref()
                                            .is_some_and(|c| self.liked_tracks.contains(&c.id))
                                        {
                                            crate::theme::accent_or_brand(cx)
                                        } else {
                                            color::TEXT_SECONDARY
                                        },
                                    )),
                            )
                            .child(
                                div()
                                    .id("player-dots")
                                    .w(px(36.0))
                                    .h(px(36.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .rounded(px(999.0))
                                    .hover(|st| st.bg(gpui_kit::rgba(color::OVERLAY_HOVER)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                            if let Some(dt) = this.detail_track_atual() {
                                                this.open_context_menu(
                                                    MenuAlvo::Track(dt),
                                                    event.position.x.as_f32(),
                                                    event.position.y.as_f32(),
                                                    cx,
                                                );
                                            }
                                        }),
                                    )
                                    .child(ctrl("bx-dots-horizontal", color::TEXT_SECONDARY)),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(16.0))
                            .child(self.transport_row(cx)),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                    .child(posicao_txt),
                            )
                            .child(self.seek_track(cx, weak_seek, fracao))
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(gpui_kit::rgba(color::TEXT_MUTED))
                                    .child(duracao_txt),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .flex_1()
                    .justify_end()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id("toggle-lyrics")
                            .w(px(40.0))
                            .h(px(56.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_lyrics(cx);
                            }))
                            .child(ctrl(
                                "bx-captions",
                                if self.lyrics_panel_open {
                                    crate::theme::accent_or_brand(cx)
                                } else {
                                    color::TEXT_SECONDARY
                                },
                            )),
                    )
                    .child(
                        div()
                            .w(px(40.0))
                            .h(px(56.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(ctrl("bx-speaker", color::TEXT_SECONDARY)),
                    )
                    .child(
                        div()
                            .id("bar-volume-wrap")
                            .relative()
                            .child(
                                div()
                                    .id("toggle-mute")
                                    .w(px(40.0))
                                    .h(px(56.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                                        this.volume_icon_hovered = *hovered;
                                        let novo = volume_popup_should_stay_open(
                                            *hovered,
                                            this.volume_popup_hovered,
                                            this.volume_dragging,
                                        );
                                        if novo != this.volume_popup_open {
                                            this.volume_popup_open = novo;
                                        }
                                        cx.notify();
                                    }))
                                    .on_scroll(cx.listener(
                                        |this, event: &gpui_kit::ScrollEvent, _, cx| {
                                            let passo = match event.delta {
                                                gpui_kit::ScrollDelta::Pixels(p) => {
                                                    (-p.y.as_f32() / 200.0).clamp(-0.1, 0.1)
                                                }
                                                gpui_kit::ScrollDelta::Lines(p) => {
                                                    -p.y.signum() * 0.05
                                                }
                                            };
                                            if passo != 0.0 {
                                                this.volume = (this.volume + passo).clamp(0.0, 1.0);
                                                if this.volume > 0.0 {
                                                    this.prev_volume = this.volume;
                                                }
                                                if let Some(handle) = &this.engine {
                                                    handle.send(talune_engine::Command::SetVolume(
                                                        this.volume,
                                                    ));
                                                }
                                                this.volume_popup_open = true;
                                                cx.notify();
                                            }
                                        },
                                    ))
                                    .on_prepaint({
                                        let w = cx.entity().downgrade();
                                        move |bounds, _, cx| {
                                            let _ = w.update(cx, |shell, _| {
                                                shell.volume_icon_bounds = Some(bounds);
                                            });
                                        }
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if this.volume > 0.0 {
                                            this.prev_volume = this.volume;
                                            this.volume = 0.0;
                                        } else {
                                            this.volume = this.prev_volume.max(0.01);
                                        }
                                        if let Some(handle) = &this.engine {
                                            handle.send(talune_engine::Command::SetVolume(
                                                this.volume,
                                            ));
                                        }
                                        cx.notify();
                                    }))
                                    .child(ctrl(
                                        if self.volume <= 0.0 {
                                            "bx-volume-mute"
                                        } else {
                                            "bx-volume-full"
                                        },
                                        color::TEXT_SECONDARY,
                                    )),
                            )
                            .child(div().absolute().left(px(0.0)).bottom(px(56.0)).when(
                                self.volume_popup_open,
                                |d| {
                                    d.child(
                                        div()
                                            .id("volume-popup")
                                            .w(px(40.0))
                                            .h(px(136.0))
                                            // Ponte transparente sobre o vão de 8px até o
                                            // ícone: fica dentro do elemento com hover, sem
                                            // mudar o visual da pílula.
                                            .pb(px(8.0))
                                            .rounded(px(999.0))
                                            .border_1()
                                            .border_color(gpui_kit::rgba(color::BORDER))
                                            .bg(gpui_kit::rgba(color::SURFACE_RAISED))
                                            .block_mouse_except_scroll()
                                            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                                                this.volume_popup_hovered = *hovered;
                                                let novo = volume_popup_should_stay_open(
                                                    this.volume_icon_hovered,
                                                    *hovered,
                                                    this.volume_dragging,
                                                );
                                                if novo != this.volume_popup_open {
                                                    this.volume_popup_open = novo;
                                                }
                                                cx.notify();
                                            }))
                                            .on_scroll(cx.listener(
                                                |this, event: &gpui_kit::ScrollEvent, _, cx| {
                                                    let passo = match event.delta {
                                                        gpui_kit::ScrollDelta::Pixels(p) => {
                                                            (-p.y.as_f32() / 200.0).clamp(-0.1, 0.1)
                                                        }
                                                        gpui_kit::ScrollDelta::Lines(p) => {
                                                            -p.y.signum() * 0.05
                                                        }
                                                    };
                                                    if passo != 0.0 {
                                                        this.volume =
                                                            (this.volume + passo).clamp(0.0, 1.0);
                                                        if this.volume > 0.0 {
                                                            this.prev_volume = this.volume;
                                                        }
                                                        if let Some(handle) = &this.engine {
                                                            handle.send(
                                                                talune_engine::Command::SetVolume(
                                                                    this.volume,
                                                                ),
                                                            );
                                                        }
                                                        this.volume_popup_open = true;
                                                        cx.notify();
                                                    }
                                                },
                                            ))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(
                                                    |this, event: &MouseDownEvent, _, cx| {
                                                        if let Some(bounds) = this
                                                            .volume_track_bounds
                                                            .or(this.volume_popup_bounds)
                                                            && bounds.size.height.as_f32() > 0.0
                                                        {
                                                            this.apply_volume(
                                                                fraction_at(
                                                                    bounds,
                                                                    event.position,
                                                                    Axis::Vertical,
                                                                ),
                                                                cx,
                                                            );
                                                        } else {
                                                            this.volume_dragging = true;
                                                            cx.notify();
                                                        }
                                                    },
                                                ),
                                            )
                                            .on_drag(VolumeDrag, |_, _, _, cx| {
                                                cx.new(|_| SliderDragGhost)
                                            })
                                            .on_drag_move(cx.listener(
                                                |this, event: &DragMoveEvent<VolumeDrag>, _, cx| {
                                                    if this.volume_dragging
                                                        && let Some(bounds) = this
                                                            .volume_track_bounds
                                                            .or(this.volume_popup_bounds)
                                                        && bounds.size.height.as_f32() > 0.0
                                                    {
                                                        this.apply_volume(
                                                            fraction_at(
                                                                bounds,
                                                                event.event.position,
                                                                Axis::Vertical,
                                                            ),
                                                            cx,
                                                        );
                                                    }
                                                },
                                            ))
                                            .on_mouse_up(
                                                MouseButton::Left,
                                                cx.listener(|this, _: &MouseUpEvent, _, cx| {
                                                    this.end_volume_drag(cx);
                                                }),
                                            )
                                            .on_mouse_up_out(
                                                MouseButton::Left,
                                                cx.listener(|this, _: &MouseUpEvent, _, cx| {
                                                    this.end_volume_drag(cx);
                                                }),
                                            )
                                            .on_prepaint({
                                                let w = cx.entity().downgrade();
                                                move |bounds, _, cx| {
                                                    let _ = w.update(cx, |shell, _| {
                                                        shell.volume_popup_bounds = Some(bounds);
                                                    });
                                                }
                                            })
                                            .child(
                                                div()
                                                    .relative()
                                                    .w(px(4.0))
                                                    .h(px(104.0))
                                                    .on_prepaint({
                                                        let w = cx.entity().downgrade();
                                                        move |bounds, _, cx| {
                                                            let _ = w.update(cx, |shell, _| {
                                                                shell.volume_track_bounds =
                                                                    Some(bounds);
                                                            });
                                                        }
                                                    })
                                                    .rounded(px(999.0))
                                                    .bg(gpui_kit::rgba(color::SURFACE))
                                                    .child(
                                                        div()
                                                            .absolute()
                                                            .left(px(0.0))
                                                            .bottom(px(0.0))
                                                            .w(px(4.0))
                                                            .h(relative(
                                                                self.volume.clamp(0.0, 1.0),
                                                            ))
                                                            .rounded(px(999.0))
                                                            .bg(gpui_kit::rgba(
                                                                color::TEXT_PRIMARY,
                                                            )),
                                                    )
                                                    .child(
                                                        div()
                                                            .id("volume-popup-thumb")
                                                            .absolute()
                                                            .left(px(-4.0))
                                                            .bottom(relative(
                                                                self.volume.clamp(0.0, 1.0),
                                                            ))
                                                            .mb(px(-6.0))
                                                            .w(px(12.0))
                                                            .h(px(12.0))
                                                            .rounded(px(999.0))
                                                            .border_2()
                                                            .border_color(gpui_kit::rgba(
                                                                color::accent_tint(
                                                                    crate::theme::accent_or_brand(
                                                                        cx,
                                                                    ),
                                                                ),
                                                            ))
                                                            .bg(gpui_kit::rgba(
                                                                color::TEXT_PRIMARY,
                                                            )),
                                                    ),
                                            ),
                                    )
                                },
                            )),
                    )
                    .when(self.settings.quality_badge, |d| {
                        d.child(
                            div()
                                .id("quality-pill")
                                .px(px(8.0))
                                .py(px(2.0))
                                .rounded(px(999.0))
                                .when(self.quality_bordered(), |d| {
                                    d.border_1()
                                        .border_color(gpui_kit::rgba(self.quality_color()))
                                })
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.quality_popover_open = !this.quality_popover_open;
                                    cx.notify();
                                }))
                                .text_size(px(10.0))
                                .font_weight(gpui_kit::FontWeight::BOLD)
                                .text_color(gpui_kit::rgba(self.quality_color()))
                                .child(self.quality_label()),
                        )
                    })
                    .child(
                        div()
                            .id("toggle-queue")
                            .w(px(40.0))
                            .h(px(56.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.queue_open = !this.queue_open;
                                cx.notify();
                            }))
                            .child(ctrl("bx-queue", color::TEXT_SECONDARY)),
                    ),
            )
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pb_conteudo = 104.0;

        {
            let novo_estado = crate::globalmenu::EstadoMenuGlobal {
                logada: self.logada(),
                tocando: self.playing,
                tem_faixa: self.current_track.is_some(),
                recolhida: self.settings.sidebar_recolhida || self.sidebar_auto,
            };
            if let Ok(mut g) = self.menu_global_estado.lock()
                && *g != novo_estado
            {
                *g = novo_estado;
            }
            // Espelho da bandeja: o menu nativo lê este global ao
            // (re)construir; só grava quando muda.
            let espelho = crate::tray::EspelhoBandeja {
                estado: novo_estado,
                strings: self.strings,
            };
            let mut espelho_mudou = false;
            cx.update_default_global::<crate::tray::EspelhoBandeja, _>(|atual, _| {
                if *atual != espelho {
                    *atual = espelho;
                    espelho_mudou = true;
                }
            });
            // O menu nativo congela no instalar: reaplica quando o espelho muda.
            if espelho_mudou {
                crate::tray::refrescar_menu(cx);
            }
        }
        let titulo_cliente = !cfg!(target_os = "linux")
            || matches!(
                window.window_decorations(),
                gpui_kit::Decorations::Client { .. }
            );
        self.sidebar_auto = window.viewport_size().width.as_f32() < 900.0;
        // O seguir bombeia a rolagem até a linha ativa (ou o topo antes
        // da 1ª); o deslize em curso pede o próximo frame sozinho.
        self.bombear_seguir_letra(cx);
        // F6: troca de vista volta ao topo.
        let view_key = match &self.view {
            View::Detail { title, .. } => format!("detail-{title}"),
            View::All(title) => format!("all-{title}"),
            View::ShelfPage { path, .. } => format!("shelf-{path}"),
            View::ArtistTopTracks { artist_id, .. } => format!("artist-top-{artist_id}"),
            View::Home => "home".to_string(),
            View::Explore => "explore".to_string(),
            View::Feed => "feed".to_string(),
            View::Collection => "collection".to_string(),
            View::Search => "search".to_string(),
            View::Settings => "settings".to_string(),
            View::NowPlaying => "now".to_string(),
            View::Auth => "auth".to_string(),
            View::Mixes => "mixes".to_string(),
            View::Uploads => "uploads".to_string(),
            View::Videos => "videos".to_string(),
            View::Activity => "activity".to_string(),
            View::Profile => "profile".to_string(),
            View::Credits => "credits".to_string(),
            View::Clip { video_id, .. } => format!("clip-{video_id}"),
        };
        if view_key != self.last_view_key {
            self.last_view_key = view_key;
            self.scroll.set_offset(gpui_kit::point(px(0.0), px(0.0)));
        }
        // Transparência: reaplica o fundo da janela quando o toggle muda
        // o valor (o closure do toggle não tem `Window` à mão).
        if self.fundo_transparencia_aplicado != self.settings.transparency {
            window.set_background_appearance(crate::theme::background_appearance(
                self.settings.transparency,
            ));
            self.fundo_transparencia_aplicado = self.settings.transparency;
        }
        if (self.ui_scale - 1.0).abs() > f32::EPSILON {
            let rem = px(16.0 * self.ui_scale);
            if window.rem_size() != rem {
                window.set_rem_size(rem);
            }
        }
        // O now-playing em tela cheia: fundo opaco e miolo prontos antes
        // da raiz (a fila e a barra pintam por cima deles). Em fullscreen
        // (F11) a vista é a janela toda: sem titlebar, sem barra.
        let tela_cheia = window.is_fullscreen();
        let titulo_np = if titulo_cliente && !tela_cheia {
            size::PLAYER_ACTION
        } else {
            0.0
        };
        let rodape_np = if tela_cheia { 0.0 } else { size::PLAYER_BAR };
        let overlay_np = if self.view == View::NowPlaying {
            if let Some(url) = self.current_track.as_ref().and_then(|c| c.cover.clone()) {
                self.np_load_strip(url, cx);
            }
            self.np_advance(cx);
            let viewport = window.viewport_size();
            Some((
                self.now_playing_backdrop(
                    titulo_np,
                    viewport.width.as_f32(),
                    viewport.height.as_f32(),
                )
                .into_any_element(),
                div()
                    .absolute()
                    .top(px(titulo_np))
                    .left(px(0.0))
                    .right(px(0.0))
                    .bottom(px(rodape_np))
                    .child(self.now_playing(window, cx))
                    .into_any_element(),
            ))
        } else {
            None
        };
        v_flex()
            .size_full()
            .relative()
            .track_focus(&self.focus)
            .on_key_down(
                cx.listener(|this, event: &gpui_kit::KeyDownEvent, window, cx| {
                    if event.keystroke.key.as_str() == "escape" && this.app_menu_open {
                        this.app_menu_open = false;
                        cx.notify();
                        return;
                    }
                    if event.keystroke.key.as_str() == "escape" && this.context_menu.is_some() {
                        this.context_menu = None;
                        cx.notify();
                        return;
                    }
                    if event.keystroke.key.as_str() == "escape" && this.quality_popover_open {
                        this.quality_popover_open = false;
                        cx.notify();
                        return;
                    }
                    if event.keystroke.key.as_str() == "escape" && window.is_fullscreen() {
                        window.toggle_fullscreen();
                        return;
                    }
                    if event.keystroke.key.as_str() == "escape" && this.view == View::NowPlaying {
                        this.go_back(cx);
                        return;
                    }
                    if event.keystroke.key.as_str() == "escape"
                        && matches!(this.view, View::Clip { .. })
                    {
                        this.go_back(cx);
                        return;
                    }
                    if this
                        .context_menu
                        .as_ref()
                        .is_some_and(|m| m.prompt.is_some())
                    {
                        if event.keystroke.key.as_str() == "backspace" {
                            if let Some(m) = &mut this.context_menu {
                                m.prompt_text.pop();
                            }
                        } else if event.keystroke.key.as_str() == "enter" {
                            this.submit_prompt(cx);
                            return;
                        } else if !event.keystroke.modifiers.modified() {
                            let tecla = event.keystroke.key.as_str();
                            let chars: Option<String> = if tecla == "space" {
                                Some(" ".into())
                            } else if tecla.chars().count() == 1 {
                                Some(if event.keystroke.modifiers.shift {
                                    tecla.to_uppercase()
                                } else {
                                    tecla.to_string()
                                })
                            } else {
                                None
                            };
                            if let Some(chars) = chars
                                && let Some(m) = &mut this.context_menu
                            {
                                m.prompt_text.push_str(&chars);
                            }
                        }
                        cx.notify();
                        return;
                    }
                    if this.search_focused || event.keystroke.modifiers.modified() {
                        return;
                    }
                    match event.keystroke.key.as_str() {
                        "space" => this.toggle_play(cx),
                        "m" => {
                            this.muted = !this.muted;
                            cx.notify();
                        }
                        "l" => this.toggle_lyrics(cx),
                        _ => {}
                    }
                }),
            )
            .on_mouse_move(
                cx.listener(|this, event: &gpui_kit::MouseMoveEvent, _, cx| {
                    let sobre_icone = this
                        .volume_icon_bounds
                        .is_some_and(|b| b.contains(&event.position));
                    let sobre_popup = this.volume_popup_open
                        && this.volume_popup_bounds.is_some_and(|b| {
                            event.position.x >= b.origin.x
                                && event.position.x <= b.origin.x + b.size.width
                                && event.position.y >= b.origin.y
                                && event.position.y <= b.origin.y + b.size.height + px(64.0)
                        });
                    let novo_popup = this.volume_dragging || sobre_icone || sobre_popup;
                    if novo_popup != this.volume_popup_open {
                        this.volume_popup_open = novo_popup;
                        if !novo_popup {
                            this.volume_icon_hovered = false;
                            this.volume_popup_hovered = false;
                        }
                        cx.notify();
                    }
                }),
            )
            .bg(
                if (cfg!(target_os = "macos") || cfg!(target_os = "windows"))
                    && self.settings.transparency
                {
                    gpui_kit::rgba(0x00000000)
                } else {
                    gpui_kit::rgba(color::BACKGROUND)
                },
            )
            .when(titulo_cliente && !tela_cheia, |d| {
                d.child(self.titlebar(window, cx))
            })
            .child(
                h_flex()
                    .flex_1()
                    .w_full()
                    .min_h_0()
                    .child(self.sidebar(cx))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .relative()
                            .bg(gpui_kit::rgba(color::BACKGROUND))
                            .child(
                                div()
                                    .id("content-scroll")
                                    .flex_1()
                                    .min_h_0()
                                    .w_full()
                                    .overflow_y_scroll()
                                    .track_scroll(&self.scroll)
                                    .px(px(size::PAGE_PADDING))
                                    .pt(px(88.0))
                                    .pb(px(pb_conteudo))
                                    .when(self.queue_open, |d| d.pr(px(size::QUEUE_PANEL + 24.0)))
                                    .child({
                                        let pagina = match &self.view {
                                            View::Settings => {
                                                self.settings_view(cx).into_any_element()
                                            }
                                            View::Explore => self.explore(cx).into_any_element(),
                                            View::Feed => self.feed(cx).into_any_element(),
                                            View::Collection => {
                                                self.collection(cx).into_any_element()
                                            }
                                            View::Search => self.search(cx).into_any_element(),
                                            // O now-playing pinta como overlay na raiz
                                            // (fundo + miolo acima); aqui sob a página
                                            // fica só o respiro vazio.
                                            View::NowPlaying => {
                                                div().w_full().h_full().into_any_element()
                                            }
                                            View::Auth => self.auth(cx).into_any_element(),
                                            View::Mixes => self.mixes(cx).into_any_element(),
                                            View::Uploads => self.uploads().into_any_element(),
                                            View::Videos => self.videos(cx).into_any_element(),
                                            View::Activity => self.activity(cx).into_any_element(),
                                            View::Profile => self.profile().into_any_element(),
                                            View::Credits => self.credits().into_any_element(),
                                            View::All(title) => {
                                                let title = title.clone();
                                                self.all_grid(&title, cx).into_any_element()
                                            }
                                            View::ShelfPage { title, path } => {
                                                let (titulo, caminho) =
                                                    (title.clone(), path.clone());
                                                self.shelf_page(&titulo, &caminho, cx)
                                                    .into_any_element()
                                            }
                                            View::Detail {
                                                title,
                                                subtitle,
                                                image,
                                                tipo,
                                            } => {
                                                let (title, subtitle, image) = (
                                                    title.clone(),
                                                    subtitle.clone(),
                                                    image.clone(),
                                                );
                                                self.detail(&title, &subtitle, &image, *tipo, cx)
                                                    .into_any_element()
                                            }
                                            View::ArtistTopTracks {
                                                artist_id,
                                                artist_title,
                                                image,
                                            } => {
                                                let (id, titulo, imagem) = (
                                                    *artist_id,
                                                    artist_title.clone(),
                                                    image.clone(),
                                                );
                                                self.artist_top_tracks(&titulo, &imagem, id, cx)
                                                    .into_any_element()
                                            }
                                            View::Home => self.home(cx).into_any_element(),
                                            View::Clip { titulo, .. } => {
                                                let titulo = titulo.clone();
                                                self.tela_clipe(&titulo, cx).into_any_element()
                                            }
                                        };
                                        if self.view == View::NowPlaying {
                                            pagina
                                        } else {
                                            div()
                                                .w_full()
                                                .flex()
                                                .justify_center()
                                                .child(
                                                    v_flex()
                                                        .w_full()
                                                        .max_w(px(size::CONTENT_MAX))
                                                        .child(pagina),
                                                )
                                                .into_any_element()
                                        }
                                    }),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .right_0()
                                    .child(self.top_bar(cx)),
                            )
                            .when(self.queue_open && self.view != View::NowPlaying, |d| {
                                d.child(
                                    div()
                                        .absolute()
                                        .top(px(size::TOP_BAR + 12.0))
                                        .bottom(queue_bottom_offset(
                                            self.settings.player_mode.as_str(),
                                        ))
                                        .right(px(12.0))
                                        .child(self.queue_panel(cx)),
                                )
                            })
                            .when(
                                self.lyrics_panel_open && self.view != View::NowPlaying,
                                |d| {
                                    d.child(
                                        div()
                                            .absolute()
                                            .top(px(size::TOP_BAR + 12.0))
                                            .bottom(queue_bottom_offset(
                                                self.settings.player_mode.as_str(),
                                            ))
                                            .right(px(if self.queue_open {
                                                size::QUEUE_PANEL + 24.0
                                            } else {
                                                12.0
                                            }))
                                            .child(self.lyrics_panel(
                                                cx,
                                                window.viewport_size().width.as_f32(),
                                            )),
                                    )
                                },
                            ),
                    ),
            )
            // O now-playing cobre sidebar e página (só a titlebar fica):
            // fundo opaco da titlebar ao pé e miolo acima da barra.
            .when_some(overlay_np, |d, (fundo, corpo)| d.child(fundo).child(corpo))
            // A fila flutua sobre a vista, como no TIDAL.
            .when(self.queue_open && self.view == View::NowPlaying, |d| {
                d.child(
                    div()
                        .absolute()
                        .top(px(titulo_np + 12.0))
                        .bottom(px(rodape_np + 12.0))
                        .right(px(12.0))
                        .child(self.queue_panel(cx)),
                )
            })
            // Barra full-bleed na raiz: ocupa a largura total, inclusive
            // sob a sidebar (que termina acima dela); a pill flutua
            // centralizada com margens laterais, overlay sem empurrar o
            // layout — mesma altura de hit atual.
            .when(
                self.settings.player_mode == "completa"
                    && self.view != View::NowPlaying
                    && !tela_cheia,
                |d| {
                    d.child(
                        div()
                            .absolute()
                            .left(px(space::PAGE))
                            .right(px(space::PAGE))
                            .bottom(px(space::MD))
                            .flex()
                            .justify_center()
                            .child(self.player_pill(cx)),
                    )
                },
            )
            .when(
                (self.settings.player_mode != "completa" || self.view == View::NowPlaying)
                    && !tela_cheia,
                |d| {
                    d.child(
                        div()
                            .absolute()
                            .left(px(0.0))
                            .right(px(0.0))
                            .bottom(px(0.0))
                            .child(self.player_bar(cx)),
                    )
                },
            )
            .when(self.app_menu_open, |d| d.child(self.app_menu_popup(cx)))
            .when(self.quality_popover_open, |d| {
                d.child(self.quality_popover(cx))
            })
            .when(self.context_menu.is_some(), |d| {
                d.child(self.context_menu_overlay(window, cx))
            })
            .when(self.share_open.is_some(), |d| {
                d.child(self.share_overlay(cx))
            })
    }
}

#[cfg(test)]
#[cfg(test)]
mod tests_dispositivos_audio {
    use super::dispositivos_audio;

    #[test]
    fn dispositivos_por_plataforma() {
        let dispositivos = dispositivos_audio();
        #[cfg(target_os = "linux")]
        assert_eq!(
            dispositivos.first().map(|d| d.0.as_str()),
            Some("default"),
            "o compartilhado vem primeiro no Linux"
        );
        #[cfg(target_os = "windows")]
        assert_eq!(
            dispositivos.first().map(|d| d.0.as_str()),
            Some("default"),
            "o padrão do sistema vem primeiro no Windows"
        );
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        assert!(
            dispositivos.is_empty(),
            "fora do Linux/Windows nada enumera"
        );
    }
}

#[cfg(test)]
mod tests_titlebar {
    use super::{color, menu_a_direita};

    #[test]
    fn menu_oposto_aos_botoes() {
        // Windows/GNOME (botões à direita): ☰ à esquerda.
        assert!(!menu_a_direita(false, false));
        // Plasma com botões à esquerda: ☰ à direita.
        assert!(menu_a_direita(true, false));
        // Botões nos dois lados: o ponto de chamada passa
        // `!esq.is_empty()`, logo cai no mesmo caso (☰ à direita).
        assert!(menu_a_direita(true, true));
        // macOS (traffic lights à esquerda): ☰ à direita.
        assert!(menu_a_direita(false, true));
    }

    #[test]
    fn fechar_breeze_tem_glifo_branco() {
        // Req 3: Fechar com círculo DANGER e glifo branco — o glifo
        // usa TEXT_PRIMARY, que é branco puro (#FFFFFF), distinto do
        // DANGER e do OVERLAY_PRESSED do estado ativo.
        assert_eq!(color::TEXT_PRIMARY, 0xFFFFFFFF);
        assert_eq!(color::DANGER, 0xFF5A5FFF);
        assert_eq!(color::OVERLAY_PRESSED, 0xFFFFFF1F);
    }
}

#[cfg(test)]
mod tests_origem {
    use super::{DetailTrack, album_da_faixa};

    fn linha(id: u64, album_id: Option<u64>) -> DetailTrack {
        DetailTrack {
            id,
            title: format!("Faixa {id}"),
            artist: "Artista".into(),
            duration_secs: 200,
            artist_ids: vec![10],
            album_id,
            album_title: album_id.map(|_| "O Álbum".into()),
            album_year: None,
            album_cover: Some("https://img/capa.jpg".into()),
            explicito: false,
            ai: false,
        }
    }

    #[test]
    fn album_da_faixa_repõe_o_album_da_linha_do_detail() {
        let rows = vec![linha(7, Some(90)), linha(8, None)];
        assert_eq!(
            album_da_faixa(&rows, 7),
            Some((90, "O Álbum".into(), Some("https://img/capa.jpg".into())))
        );
        // Linha sem álbum conhecido e faixa fora do detail: nada a repor.
        assert_eq!(album_da_faixa(&rows, 8), None);
        assert_eq!(album_da_faixa(&rows, 99), None);
        assert_eq!(album_da_faixa(&[], 7), None);
    }
}

#[cfg(test)]
mod tests_contagens {
    use super::{contagens_de_stats, formatar_contagem};
    use crate::settings::Locale;

    #[test]
    fn formatar_contagem_usa_ponto_como_separador_de_milhar() {
        assert_eq!(formatar_contagem(1234567, Locale::PtBr), "1.234.567");
        assert_eq!(formatar_contagem(0, Locale::PtBr), "0");
        assert_eq!(formatar_contagem(999, Locale::PtBr), "999");
        assert_eq!(formatar_contagem(1000, Locale::PtBr), "1.000");
        assert_eq!(formatar_contagem(12345678, Locale::PtBr), "12.345.678");
    }

    #[test]
    fn formatar_contagem_usa_separador_do_locale() {
        assert_eq!(formatar_contagem(1234567, Locale::PtBr), "1.234.567");
        assert_eq!(formatar_contagem(1234567, Locale::En), "1,234,567");
        assert_eq!(formatar_contagem(1234567, Locale::Es), "1,234,567");
        assert_eq!(formatar_contagem(1000, Locale::En), "1,000");
    }

    #[test]
    fn contagens_de_stats_formata_cada_campo() {
        let stats = talune_library_core::Stats {
            tracks: 1234567,
            albums: 1000,
            artists: 42,
            playlists: 0,
            downloads: 9999,
            labels_pending: 5,
            history: 7654321,
        };
        let contagens = contagens_de_stats(&stats, Locale::PtBr);
        assert_eq!(contagens.tracks, "1.234.567");
        assert_eq!(contagens.albums, "1.000");
        assert_eq!(contagens.artists, "42");
        assert_eq!(contagens.playlists, "0");
        assert_eq!(contagens.history, "7.654.321");
    }
}

#[cfg(test)]
mod tests_selo_master {
    use super::selo_master_do_album;

    fn album(tags: &[&str]) -> talune_model::Album {
        talune_model::Album {
            id: talune_model::AlbumId(1),
            title: "Álbum".into(),
            artists: Vec::new(),
            cover: None,
            release_date: None,
            number_of_tracks: 8,
            duration_secs: 2000,
            explicit: false,
            quality: None,
            copyright: None,
            copyrights: Vec::new(),
            quality_tags: tags.iter().map(|tag| tag.to_string()).collect(),
            video_cover: None,
        }
    }

    #[test]
    fn selo_master_so_para_hi_res() {
        assert!(selo_master_do_album(&album(&[
            "LOSSLESS",
            "HIRES_LOSSLESS"
        ])));
        assert!(!selo_master_do_album(&album(&["LOSSLESS"])));
        assert!(!selo_master_do_album(&album(&[])));
        assert!(!selo_master_do_album(&album(&["DOLBY_ATMOS"])));
    }
}

#[cfg(test)]
mod tests_sidebar_header {
    use super::mostrar_expandir;

    #[test]
    fn mostrar_expandir_tabela_verdade() {
        // Expandida: nunca mostra o chevron de expandir (logo + chevron-left).
        assert!(!mostrar_expandir(false, false));
        assert!(!mostrar_expandir(false, true));
        // Recolhida sem hover: logo visível, sem chevron.
        assert!(!mostrar_expandir(true, false));
        // Recolhida com hover: chevron-right substitui o logo.
        assert!(mostrar_expandir(true, true));
    }
}

#[cfg(test)]
mod tests_volume_popup {
    use super::volume_popup_should_stay_open;

    #[test]
    fn volume_popup_should_stay_open_tabela() {
        // Nenhum sinal ativo: o popover fecha.
        assert!(!volume_popup_should_stay_open(false, false, false));
        // Cada sinal sozinho mantém o popover aberto.
        assert!(volume_popup_should_stay_open(true, false, false));
        assert!(volume_popup_should_stay_open(false, true, false));
        assert!(volume_popup_should_stay_open(false, false, true));
        // Combinações: basta um sinal ativo para ficar aberto.
        assert!(volume_popup_should_stay_open(true, true, false));
        assert!(volume_popup_should_stay_open(true, false, true));
        assert!(volume_popup_should_stay_open(false, true, true));
        assert!(volume_popup_should_stay_open(true, true, true));
    }
}

#[cfg(test)]
mod tests_lyrics {
    use super::lyrics_follow::{self, Spring};
    use super::{
        aba_letras_visivel, alternar_painel_letras, linha_letra_texto, mensagem_erro_letra,
        passo_seguir_letra, resposta_letra_valida,
    };

    #[test]
    fn resposta_antiga_da_faixa_trocada_nao_sobrescreve() {
        // Pedida para a 7 e a 7 ainda toca: vale.
        assert!(resposta_letra_valida(Some(7), Some(7), 7));
        // A resposta da 7 com a 9 tocando: some, não sobrescreve.
        assert!(!resposta_letra_valida(Some(7), Some(9), 7));
        // Sem faixa atual ou sem pedido: nunca vale.
        assert!(!resposta_letra_valida(Some(7), None, 7));
        assert!(!resposta_letra_valida(None, Some(7), 7));
    }

    #[test]
    fn alternar_abre_seguindo_e_fecha() {
        // Fechado: abre e liga o seguir.
        assert_eq!(alternar_painel_letras(false), (true, true));
        // Aberto: fecha (o seguir religa na próxima abertura).
        assert_eq!(alternar_painel_letras(true), (false, true));
    }

    #[test]
    fn linha_sincronizada_vazia_rende_pausa() {
        assert_eq!(linha_letra_texto(true, ""), "♪");
        assert_eq!(linha_letra_texto(true, "   "), "♪");
        assert_eq!(linha_letra_texto(true, "oi"), "oi");
        // Sem carimbo, vazia é só vazia.
        assert_eq!(linha_letra_texto(false, ""), "");
    }

    #[test]
    fn aba_mostra_carregando_erro_e_instrumental() {
        // Nada, sem carregar: a aba some.
        assert!(!aba_letras_visivel(None, false, false));
        // Carregando ou erro: a aba fica, com esqueleto ou retry.
        assert!(aba_letras_visivel(None, true, false));
        assert!(aba_letras_visivel(None, false, true));
        // Instrumental mostra o estado vazio dela, não some.
        let instrumental = talune_model::Lyrics {
            instrumental: true,
            ..talune_model::Lyrics::default()
        };
        assert!(aba_letras_visivel(Some(&instrumental), false, false));
    }

    #[test]
    fn seguir_ligado_desliza_ate_o_alvo_da_linha() {
        // A linha N descansa a um quarto da vista: o bombear aproxima o
        // aplicado desse alvo, num deslize (vários quadros), não num pulo.
        let centro = 500.0;
        let altura = 800.0;
        let maximo = 2000.0;
        let alvo = lyrics_follow::target_offset(centro, altura, maximo);
        assert_eq!(alvo, 300.0);
        let mut mola = Spring::default();
        let mut atual = 0.0;
        let mut quadros = 0;
        while let Some(proximo) =
            passo_seguir_letra(true, &mut mola, atual, alvo, 1.0 / 60.0, false)
        {
            atual = proximo;
            quadros += 1;
            assert!(quadros < 600, "o deslize nunca assenta");
        }
        assert!(
            (atual - alvo).abs() < 0.01,
            "atual={atual} devia mirar o alvo={alvo}"
        );
        assert!(quadros > 1, "um deslize, não um pulo: {quadros} quadros");
    }

    #[test]
    fn seguir_desligado_nao_aplica() {
        let mut mola = Spring::default();
        assert_eq!(
            passo_seguir_letra(false, &mut mola, 0.0, 300.0, 1.0 / 60.0, false),
            None
        );
        assert!(!mola.animating());
    }

    #[test]
    fn abrir_painel_ou_trocar_de_faixa_pula_de_uma_vez() {
        let mut mola = Spring::default();
        let alvo = lyrics_follow::target_offset(500.0, 800.0, 2000.0);
        assert_eq!(
            passo_seguir_letra(true, &mut mola, 0.0, alvo, 1.0 / 60.0, true),
            Some(alvo)
        );
        assert!(!mola.animating());
    }

    #[test]
    fn erro_ocupado_vira_convite_e_rede_passa_direto() {
        let strings = crate::i18n::rail(crate::settings::Locale::PtBr);
        assert_eq!(
            mensagem_erro_letra(&strings, &talune_tidal::error::ApiError::RateLimited(None)),
            strings.lyrics_busy
        );
        assert_eq!(
            mensagem_erro_letra(
                &strings,
                &talune_tidal::error::ApiError::Network("caiu".into())
            ),
            "caiu"
        );
    }
}

#[cfg(test)]
mod tests_eyebrow {
    use super::eyebrow_do_detail;
    use crate::fake::CardTipo;

    #[test]
    fn eyebrow_do_detail_sem_rotulo_para_playlist() {
        for tipo in [
            CardTipo::Playlist,
            CardTipo::Album,
            CardTipo::Mix,
            CardTipo::Track,
            CardTipo::Video,
        ] {
            assert!(
                eyebrow_do_detail(tipo).is_none(),
                "{tipo:?} não tem eyebrow"
            );
        }
        assert!(eyebrow_do_detail(CardTipo::Artist).is_some());
    }
}

#[cfg(test)]
mod tests_secoes_artista {
    use super::{SecaoArtista, secoes_do_artista};

    #[test]
    fn ordem_bio_por_ultimo() {
        let secoes = secoes_do_artista(true, true, true);
        let pos = |s: SecaoArtista| secoes.iter().position(|x| *x == s).unwrap();
        assert!(pos(SecaoArtista::Discografia) < pos(SecaoArtista::Bio));
        assert!(pos(SecaoArtista::Similares) < pos(SecaoArtista::Bio));
        assert_eq!(
            secoes,
            vec![
                SecaoArtista::Discografia,
                SecaoArtista::Similares,
                SecaoArtista::Bio,
            ]
        );
    }

    #[test]
    fn secoes_ausentes_somem_mas_bio_continua_por_ultimo() {
        assert_eq!(secoes_do_artista(false, false, false), vec![]);
        assert_eq!(
            secoes_do_artista(false, false, true),
            vec![SecaoArtista::Bio]
        );
        assert_eq!(
            secoes_do_artista(true, false, true),
            vec![SecaoArtista::Discografia, SecaoArtista::Bio]
        );
        assert_eq!(
            secoes_do_artista(false, true, true),
            vec![SecaoArtista::Similares, SecaoArtista::Bio]
        );
    }
}

#[cfg(test)]
mod tests_discografia {
    use super::{DiscografiaSecao, SecaoDiscografia, secoes_discografia, ver_tudo_visivel};
    use crate::i18n;
    use crate::settings::Locale;

    fn card(id: &str) -> crate::fake::Card {
        crate::fake::Card {
            id: id.to_string(),
            title: id.to_string(),
            subtitle: String::new(),
            image: None,
            tipo: crate::fake::CardTipo::Album,
            explicito: false,
            duration_secs: None,
            artists: Vec::new(),
        }
    }

    #[test]
    fn ver_tudo_visivel_so_com_overflow() {
        assert!(!ver_tudo_visivel(0.0));
        assert!(!ver_tudo_visivel(1.0));
        assert!(ver_tudo_visivel(188.0));
    }

    #[test]
    fn secoes_discografia_omitem_vazias_e_separam_filtros() {
        let strings = i18n::rail(Locale::PtBr);
        let secoes = secoes_discografia(
            vec![card("album-1")],
            vec![],
            vec![card("album-9")],
            &strings,
        );
        assert_eq!(secoes.len(), 2);
        assert_eq!(secoes[0].kind, SecaoDiscografia::Albums);
        assert_eq!(secoes[0].titulo, strings.albums);
        assert_eq!(
            secoes[0]
                .cards
                .iter()
                .map(|c| c.id.clone())
                .collect::<Vec<_>>(),
            vec!["album-1".to_string()]
        );
        assert_eq!(secoes[1].kind, SecaoDiscografia::Compilations);
        assert_eq!(secoes[1].titulo, strings.compilations);
        assert_eq!(
            secoes[1]
                .cards
                .iter()
                .map(|c| c.id.clone())
                .collect::<Vec<_>>(),
            vec!["album-9".to_string()]
        );
        let todas_vazias: Vec<DiscografiaSecao> =
            secoes_discografia(Vec::new(), Vec::new(), Vec::new(), &strings);
        assert!(todas_vazias.is_empty());
        let so_eps = secoes_discografia(Vec::new(), vec![card("album-2")], Vec::new(), &strings);
        assert_eq!(so_eps.len(), 1);
        assert_eq!(so_eps[0].kind, SecaoDiscografia::SinglesEps);
        assert_eq!(so_eps[0].titulo, strings.singles_eps);
    }
}

#[cfg(test)]
mod tests_d_pages {
    use super::{fmt_mmss, meta_album};
    use crate::i18n;
    use crate::settings::Locale;

    fn album_de(data: Option<&str>, faixas: u32, duracao_secs: u32) -> talune_model::Album {
        talune_model::Album {
            id: talune_model::AlbumId(7),
            title: "T".into(),
            artists: Vec::new(),
            cover: None,
            release_date: data.map(str::to_string),
            number_of_tracks: faixas,
            duration_secs: duracao_secs,
            explicit: false,
            quality: None,
            copyright: None,
            copyrights: Vec::new(),
            quality_tags: Vec::new(),
            video_cover: None,
        }
    }

    #[test]
    fn meta_album_monta_ano_faixas_e_duracao() {
        let strings = i18n::rail(Locale::PtBr);
        let com_data = meta_album(&album_de(Some("2026-03-14"), 8, 1920), &strings);
        assert_eq!(
            com_data,
            format!("2026 · 8 {} · {}", strings.tracks_many, fmt_mmss(1920.0))
        );
        let sem_data = meta_album(&album_de(None, 8, 1920), &strings);
        assert_eq!(
            sem_data,
            format!("8 {} · {}", strings.tracks_many, fmt_mmss(1920.0))
        );
        let singular = meta_album(&album_de(Some("2026-03-14"), 1, 200), &strings);
        assert_eq!(
            singular,
            format!("2026 · 1 {} · {}", strings.tracks_one, fmt_mmss(200.0))
        );
    }
}

#[cfg(test)]
mod tests_search_rails {
    use super::{ordenacoes_da_especie, search_rails_v2, search_rails_v2_com_slugs};
    use crate::i18n;
    use crate::settings::Locale;

    fn faixa(id: u64, titulo: &str) -> talune_model::Track {
        talune_model::Track {
            id: talune_model::TrackId(id),
            title: titulo.into(),
            version: None,
            duration_secs: 200,
            track_number: 1,
            volume_number: 1,
            explicit: false,
            ai: false,
            artists: vec![talune_model::ArtistRef {
                id: talune_model::ArtistId(10),
                name: "Artista".into(),
                picture: None,
            }],
            album: None,
            quality: None,
            streamable: true,
            isrc: None,
            date_added: None,
            added_by: None,
        }
    }

    fn pagina<T>(itens: Vec<T>) -> talune_model::Page<T> {
        talune_model::Page {
            items: itens,
            offset: 0,
            limit: 20,
            total: 1,
            scanned: 1,
        }
    }

    fn v2_fixture() -> talune_model::SearchResultsV2 {
        talune_model::SearchResultsV2 {
            top_hits: None,
            tracks: pagina(vec![faixa(1, "Faixa")]),
            albums: pagina(vec![talune_model::Album {
                id: talune_model::AlbumId(2),
                title: "Álbum".into(),
                artists: Vec::new(),
                cover: None,
                release_date: None,
                number_of_tracks: 10,
                duration_secs: 2000,
                explicit: false,
                quality: None,
                copyright: None,
                copyrights: Vec::new(),
                quality_tags: Vec::new(),
                video_cover: None,
            }]),
            artists: pagina(vec![talune_model::Artist {
                id: talune_model::ArtistId(3),
                name: "Artista".into(),
                picture: None,
            }]),
            playlists: pagina(vec![talune_model::Playlist {
                id: talune_model::PlaylistId("pl-1".into()),
                title: "Playlist".into(),
                description: None,
                creator_name: Some("Eu".into()),
                image: None,
                square_image: None,
                number_of_tracks: 5,
                duration_secs: 1000,
                last_updated: None,
                public: None,
                followers: None,
            }]),
            videos: pagina(vec![talune_model::Video {
                id: talune_model::VideoId(7),
                title: "Clipe".into(),
                artists: Vec::new(),
                cover: None,
                duration_secs: 240,
                release_date: None,
            }]),
            uploads: pagina(vec![faixa(9, "Upload")]),
            did_you_mean: None,
        }
    }

    #[test]
    fn search_rails_v2_traz_videos_e_uploads() {
        let v2 = v2_fixture();
        let strings = i18n::rail(Locale::PtBr);
        let titulos = |filtro: &str| {
            search_rails_v2(&v2, filtro, &strings)
                .iter()
                .map(|r| r.title.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            titulos("tudo"),
            vec![
                "Músicas",
                "Álbuns",
                "Artistas",
                "Playlists",
                "Vídeos",
                "Uploads"
            ]
        );
        let videos = search_rails_v2(&v2, "videos", &strings);
        assert_eq!(videos.len(), 1);
        assert_eq!(videos[0].title, "Vídeos");
        assert_eq!(
            videos[0]
                .cards
                .iter()
                .map(|c| c.id.clone())
                .collect::<Vec<_>>(),
            vec!["video-7".to_string()]
        );
        let uploads = search_rails_v2(&v2, "uploads", &strings);
        assert_eq!(uploads.len(), 1);
        assert_eq!(uploads[0].title, "Uploads");
        assert_eq!(
            uploads[0]
                .cards
                .iter()
                .map(|c| c.id.clone())
                .collect::<Vec<_>>(),
            vec!["track-9".to_string()]
        );
    }

    #[test]
    fn search_rails_v2_usa_titulos_do_locale() {
        let strings = i18n::rail(Locale::En);
        let titulos = search_rails_v2(&v2_fixture(), "tudo", &strings)
            .iter()
            .map(|r| r.title.clone())
            .collect::<Vec<_>>();
        assert_eq!(
            titulos,
            vec![
                strings.tracks,
                strings.albums,
                strings.artists,
                strings.playlists,
                strings.search_videos,
                strings.search_uploads,
            ]
        );
    }

    #[test]
    fn ordenacoes_da_especie_usam_strings_do_locale() {
        let strings = i18n::rail(Locale::En);
        assert_eq!(
            ordenacoes_da_especie("albuns", &strings),
            vec![
                strings.sort_added,
                strings.sort_az,
                strings.sort_artist,
                strings.sort_release
            ]
        );
        assert_eq!(
            ordenacoes_da_especie("faixas", &strings),
            vec![strings.sort_added, strings.sort_az, strings.sort_artist]
        );
    }

    #[test]
    fn trilho_de_faixas_filtrado_por_slug_com_titulos_em_en() {
        let strings = i18n::rail(Locale::En);
        let rails = search_rails_v2_com_slugs(&v2_fixture(), "tudo", &strings);
        assert_eq!(rails.len(), 6);
        let sem_faixas: Vec<_> = rails
            .into_iter()
            .filter(|(slug, _)| *slug != "faixas")
            .collect();
        assert_eq!(sem_faixas.len(), 5);
        assert!(
            sem_faixas
                .iter()
                .all(|(_, rail)| rail.title != strings.tracks)
        );
    }
}

#[cfg(test)]
mod tests_home_tabs {
    use super::{HomeTab, rails_da_aba};
    use crate::fake;

    fn trilho(titulo: &str) -> fake::Rail {
        fake::Rail {
            title: titulo.into(),
            cards: Vec::new(),
        }
    }

    #[test]
    fn rails_da_aba_escolhe_o_feed_da_aba() {
        let para_voce = vec![trilho("Você")];
        let editorial = vec![trilho("Editorial")];
        let uploads = vec![trilho("Uploads")];
        assert_eq!(
            rails_da_aba(
                HomeTab::ForYou,
                &para_voce,
                Some(editorial.as_slice()),
                Some(uploads.as_slice())
            ),
            para_voce.as_slice()
        );
        assert_eq!(
            rails_da_aba(
                HomeTab::StaffPicks,
                &para_voce,
                Some(editorial.as_slice()),
                Some(uploads.as_slice())
            ),
            editorial.as_slice()
        );
        assert_eq!(
            rails_da_aba(
                HomeTab::Uploads,
                &para_voce,
                Some(editorial.as_slice()),
                Some(uploads.as_slice())
            ),
            uploads.as_slice()
        );
        let vazia: &[fake::Rail] = &[];
        assert_eq!(
            rails_da_aba(
                HomeTab::StaffPicks,
                &para_voce,
                None,
                Some(uploads.as_slice())
            ),
            vazia
        );
        assert_eq!(
            rails_da_aba(
                HomeTab::Uploads,
                &para_voce,
                Some(editorial.as_slice()),
                None
            ),
            vazia
        );
    }
}

#[cfg(test)]
mod tests_feed_p04 {
    use super::{cards_de_adicoes_recentes, feed_group_of};

    fn album_fixture(id: u64, titulo: &str) -> talune_model::Album {
        talune_model::Album {
            id: talune_model::AlbumId(id),
            title: titulo.into(),
            artists: vec![talune_model::ArtistRef {
                id: talune_model::ArtistId(7),
                name: "Artista".into(),
                picture: None,
            }],
            cover: None,
            release_date: None,
            number_of_tracks: 10,
            duration_secs: 2400,
            explicit: false,
            quality: None,
            copyright: None,
            copyrights: Vec::new(),
            quality_tags: Vec::new(),
            video_cover: None,
        }
    }

    #[test]
    fn feed_group_usa_semana_local() {
        // `2026-11-30T01:00:00Z` é domingo 29/11 às 22:00 em São Paulo:
        // com `today` na segunda 30/11, cai na semana passada (1).
        let zona = jiff::tz::TimeZone::get("America/Sao_Paulo").expect("a zona de teste existe");
        let segunda: jiff::civil::Date = "2026-11-30".parse().expect("segunda de referência");
        assert_eq!(segunda.weekday(), jiff::civil::Weekday::Monday);
        assert_eq!(
            feed_group_of("2026-11-30T01:00:00Z", segunda, zona.clone()),
            1,
            "a data civil é a local, não o prefixo UTC"
        );
        assert_eq!(
            feed_group_of("2026-11-30T05:00:00Z", segunda, zona),
            0,
            "segunda 02:00 local ainda é esta semana"
        );
    }

    #[test]
    fn cards_de_adicoes_recentes_mapeia_favoritos() {
        let pagina = talune_model::Page {
            items: vec![album_fixture(11, "Um"), album_fixture(22, "Dois")],
            offset: 0,
            limit: 100,
            total: 2,
            scanned: 2,
        };
        let cards = cards_de_adicoes_recentes(&pagina);
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].id, "album-11");
        assert_eq!(cards[0].title, "Um");
        assert_eq!(cards[0].tipo, crate::fake::CardTipo::Album);
        assert_eq!(cards[1].id, "album-22");
    }
}

#[cfg(test)]
mod tests_feed_p04_grupos {
    use super::{Shell, feed_group_of};

    #[test]
    fn feed_group_cobre_mes_e_antigos_e_invalidos() {
        let zona = jiff::tz::TimeZone::UTC;
        let hoje: jiff::civil::Date = "2026-10-14".parse().expect("quarta de referência");
        // A semana passada termina no domingo 11/10: 01/10 cai no mesmo
        // mês (grupo 2), com data nua ou RFC 3339.
        assert_eq!(feed_group_of("2026-10-01", hoje, zona.clone()), 2);
        assert_eq!(feed_group_of("2026-10-01T00:00:00Z", hoje, zona.clone()), 2);
        assert_eq!(feed_group_of("2026-09-30", hoje, zona.clone()), 3);
        assert_eq!(feed_group_of("", hoje, zona.clone()), 3);
        assert_eq!(feed_group_of("sem-data", hoje, zona), 3);
    }

    #[test]
    fn cartao_de_feed_roteia_album_e_mix() {
        // Os ids carregam os prefixos que `open_detail` resolve.
        let album = talune_model::Album {
            id: talune_model::AlbumId(11),
            title: "Um".into(),
            artists: Vec::new(),
            cover: None,
            release_date: None,
            number_of_tracks: 10,
            duration_secs: 2400,
            explicit: false,
            quality: None,
            copyright: None,
            copyrights: Vec::new(),
            quality_tags: Vec::new(),
            video_cover: None,
        };
        let cartao = Shell::cartao_de_feed(&talune_model::FeedItem::Release {
            album,
            kind: talune_model::ReleaseKind::Album,
        });
        assert_eq!(cartao.id, "album-11");
        assert_eq!(cartao.tipo, crate::fake::CardTipo::Album);
        let mix = talune_model::Mix {
            id: talune_model::MixId("abc".into()),
            title: "Mix".into(),
            subtitle: None,
            image_url: None,
            mix_type: None,
            title_color: None,
        };
        let cartao = Shell::cartao_de_feed(&talune_model::FeedItem::Mix(mix));
        assert_eq!(cartao.id, "mix-abc");
        assert_eq!(cartao.tipo, crate::fake::CardTipo::Mix);
    }
}

#[cfg(test)]
mod tests_explore {
    use super::{is_module_page, link_icon, links_da_shelf};

    fn prateleira_de_links(
        titulo: &str,
        itens: Vec<(&str, &str, Option<&str>)>,
    ) -> talune_model::Shelf {
        talune_model::Shelf {
            title: Some(titulo.into()),
            layout: talune_model::ShelfLayout::Links,
            items: itens
                .into_iter()
                .map(|(titulo, caminho, icone)| talune_model::ShelfCard {
                    item: talune_model::ShelfItem::PageLink {
                        title: titulo.into(),
                        path: caminho.into(),
                        icon: icone.map(str::to_string),
                    },
                    marks: Vec::new(),
                })
                .collect(),
            more: None,
            header_title: None,
            header_cover: None,
        }
    }

    #[test]
    fn links_do_explorar_e_icones() {
        for (titulo, caminho, icone) in [
            ("New", "pages/new", "bx-plus"),
            ("Top Hits", "pages/top", "bx-list-music"),
            ("Videos", "pages/videos", "bx-play"),
            ("HiRes", "pages/hires", "bx-speaker"),
            ("Clean Content", "pages/clean_content", "bx-captions"),
            ("Mood", "pages/mood", "bx-heart"),
            ("Pop", "pages/genre_pop", "bx-globe"),
        ] {
            assert_eq!(link_icon(titulo, caminho, None), icone, "{titulo}");
        }
        assert_eq!(link_icon("Masters", "pages/masters", None), "bx-speaker");
        assert_eq!(link_icon("Charts", "pages/charts", None), "bx-list-music");
        assert_eq!(
            link_icon("Qualquer", "pages/x", Some("Explicit")),
            "bx-captions"
        );
        let mut prateleira = prateleira_de_links("Generos", vec![("Pop", "pages/genre_pop", None)]);
        prateleira.items.push(talune_model::ShelfCard {
            item: talune_model::ShelfItem::Unknown,
            marks: Vec::new(),
        });
        let pares: Vec<(&str, &str, Option<&str>)> = links_da_shelf(&prateleira).collect();
        assert_eq!(pares, vec![("Pop", "pages/genre_pop", None)]);
    }

    #[test]
    fn paginas_de_modulos_acendem_o_explorar() {
        assert!(is_module_page("pages/genre_pop"));
        assert!(!is_module_page(
            "pages/data/aaaaaaaa-0000-4000-8000-000000000001"
        ));
        assert!(!is_module_page("pages/single-module-page/x/1?albumId=1"));
        assert!(!is_module_page("v2/home/pages/x"));
    }
}

#[cfg(test)]
mod tests_p28_rows_truncate {
    fn secao<'a>(fonte: &'a str, inicio: &str, fim: &str) -> &'a str {
        let comeco = fonte.find(inicio).expect("início da seção existe");
        let resto = &fonte[comeco..];
        match resto.find(fim) {
            Some(fim_idx) => &resto[..fim_idx],
            None => resto,
        }
    }

    #[test]
    fn feed_row_trunca_titulo_e_subtitulo() {
        let fonte = include_str!("mod.rs");
        let trecho = secao(fonte, "fn feed_row(", "fn titulo_grupo_feed");
        assert_eq!(
            trecho.matches(".truncate()").count(),
            2,
            "título e subtítulo do feed em 1 linha com ellipsis (P28)"
        );
    }

    #[test]
    fn linha_faixa_trunca_titulo_e_artista() {
        // As rows da Fila (`queue_panel`) são `crate::ui::linha_faixa`, o
        // último item de ui.rs — o trecho vai até o fim do arquivo.
        let fonte = include_str!("../ui.rs");
        let trecho = secao(fonte, "pub fn linha_faixa(", "\0");
        assert!(
            trecho.matches(".truncate()").count() >= 2,
            "título e artista da linha de faixa em 1 linha com ellipsis (P28)"
        );
    }
}

#[cfg(test)]
mod tests_queue_layout {
    use super::{px, queue_bottom_offset, size};

    #[test]
    fn fila_acima_da_barra_nos_dois_modos() {
        assert!(queue_bottom_offset("compacta") > px(size::PLAYER_BAR));
        assert!(queue_bottom_offset("completa") > px(size::PLAYER_BAR));
    }
}

#[cfg(test)]
mod tests_p27_ajustes_barra {
    use super::{View, destino_foto, px, queue_bottom_offset, sidebar_bottom_offset, size, space};

    #[test]
    fn foto_abre_ajustes_quando_logada() {
        assert!(destino_foto(true) == View::Settings);
    }

    #[test]
    fn pill_entrar_abre_auth_deslogada() {
        assert!(destino_foto(false) == View::Auth);
    }

    #[test]
    fn sidebar_termina_acima_da_barra() {
        assert_eq!(
            sidebar_bottom_offset("compacta"),
            queue_bottom_offset("compacta")
        );
        assert_eq!(
            sidebar_bottom_offset("completa"),
            queue_bottom_offset("completa")
        );
        assert!(sidebar_bottom_offset("compacta") > px(size::PLAYER_BAR));
    }

    #[test]
    fn pill_flutua_sem_cortar_a_fila() {
        assert_eq!(
            queue_bottom_offset("completa"),
            px(super::ALTURA_PILL + space::MD),
            "pill + acima da borda = folga da fila (P27)"
        );
    }

    fn secao<'a>(fonte: &'a str, inicio: &str, fim: &str) -> &'a str {
        let comeco = fonte.find(inicio).expect("início da seção existe");
        let resto = &fonte[comeco..];
        match resto.find(fim) {
            Some(fim_idx) => &resto[..fim_idx],
            None => resto,
        }
    }

    #[test]
    fn ajustes_saiu_da_sidebar() {
        let fonte = include_str!("mod.rs");
        let trecho = secao(fonte, "fn sidebar(", "fn top_bar(");
        assert!(
            !trecho.contains("nav-settings"),
            "Ajustes fora da sidebar (P27)"
        );
    }

    #[test]
    fn foto_abre_ajustes_na_topbar() {
        let fonte = include_str!("mod.rs");
        let trecho = secao(fonte, "fn top_bar(", "fn convite(");
        assert!(
            trecho.contains("user-menu-settings"),
            "foto/iniciais com id user-menu-settings (P27)"
        );
        assert!(
            trecho.contains("destino_foto"),
            "foto/iniciais via destino_foto -> Ajustes (P27)"
        );
    }
}

#[cfg(test)]
mod tests_sliders {
    use super::{Axis, Bounds, Pixels, Point, fraction_at, px};
    use gpui_kit::Size;

    fn faixa(x: f32, w: f32) -> Bounds<Pixels> {
        Bounds {
            origin: Point {
                x: px(x),
                y: px(0.0),
            },
            size: Size {
                width: px(w),
                height: px(8.0),
            },
        }
    }

    fn trilho(y: f32, h: f32) -> Bounds<Pixels> {
        Bounds {
            origin: Point {
                x: px(0.0),
                y: px(y),
            },
            size: Size {
                width: px(8.0),
                height: px(h),
            },
        }
    }

    fn ponto(x: f32, y: f32) -> Point<Pixels> {
        Point { x: px(x), y: px(y) }
    }

    #[test]
    fn fraction_at_bordas_horizontal() {
        let b = faixa(10.0, 100.0);
        assert_eq!(fraction_at(b, ponto(10.0, 4.0), Axis::Horizontal), 0.0);
        assert_eq!(fraction_at(b, ponto(110.0, 4.0), Axis::Horizontal), 1.0);
    }

    #[test]
    fn fraction_at_meio_horizontal() {
        let b = faixa(10.0, 100.0);
        assert_eq!(fraction_at(b, ponto(60.0, 4.0), Axis::Horizontal), 0.5);
    }

    #[test]
    fn fraction_at_limites_horizontal() {
        let b = faixa(10.0, 100.0);
        assert_eq!(fraction_at(b, ponto(-50.0, 4.0), Axis::Horizontal), 0.0);
        assert_eq!(fraction_at(b, ponto(500.0, 4.0), Axis::Horizontal), 1.0);
    }

    #[test]
    fn fraction_at_tamanho_zero() {
        let sem_largura = faixa(10.0, 0.0);
        assert_eq!(
            fraction_at(sem_largura, ponto(10.0, 4.0), Axis::Horizontal),
            0.0
        );
        let sem_altura = trilho(20.0, 0.0);
        assert_eq!(
            fraction_at(sem_altura, ponto(4.0, 20.0), Axis::Vertical),
            0.0
        );
    }

    #[test]
    fn fraction_at_bordas_e_meio_vertical() {
        let t = trilho(20.0, 100.0);
        assert_eq!(fraction_at(t, ponto(4.0, 20.0), Axis::Vertical), 1.0);
        assert_eq!(fraction_at(t, ponto(4.0, 70.0), Axis::Vertical), 0.5);
        assert_eq!(fraction_at(t, ponto(4.0, 120.0), Axis::Vertical), 0.0);
        assert_eq!(fraction_at(t, ponto(4.0, -30.0), Axis::Vertical), 1.0);
        assert_eq!(fraction_at(t, ponto(4.0, 500.0), Axis::Vertical), 0.0);
    }

    #[test]
    fn fraction_at_eixo_por_elemento() {
        // Barra horizontal lê x e ignora y.
        let b = faixa(10.0, 100.0);
        assert_eq!(fraction_at(b, ponto(60.0, -400.0), Axis::Horizontal), 0.5);
        assert_eq!(fraction_at(b, ponto(60.0, 900.0), Axis::Horizontal), 0.5);
        // Trilho vertical lê y e ignora x.
        let t = trilho(20.0, 100.0);
        assert_eq!(fraction_at(t, ponto(-300.0, 70.0), Axis::Vertical), 0.5);
        assert_eq!(fraction_at(t, ponto(700.0, 70.0), Axis::Vertical), 0.5);
    }
}

#[cfg(test)]
mod tests_quality {
    use super::{quality_color_of, quality_has_border, quality_label_of};
    use crate::theme::tokens::color;
    use talune_model::AudioQuality;

    #[test]
    fn formato_vence_o_real() {
        // Com formato de stream, o rótulo é o PCM — mesmo com real menor.
        assert_eq!(
            quality_label_of(Some(AudioQuality::High), None, Some((16, 44_100))),
            "16-BIT 44.1 KHZ"
        );
    }

    #[test]
    fn real_high_com_pedido_lossless_mostra_high() {
        // Sem formato, vale a qualidade REAL (menor que a pedida).
        assert_eq!(
            quality_label_of(Some(AudioQuality::High), None, None),
            "HIGH"
        );
    }

    #[test]
    fn salva_high_sem_stream_mostra_high() {
        // Boot/sem stream: vale o tier salvo no banco (round-trip do P25:
        // gravou HIGH, reiniciou o estado, o rótulo volta a mostrar HIGH).
        assert_eq!(
            quality_label_of(None, Some(AudioQuality::High), None),
            "HIGH"
        );
    }

    #[test]
    fn atual_vence_salva() {
        assert_eq!(
            quality_label_of(Some(AudioQuality::Lossless), Some(AudioQuality::High), None),
            "LOSSLESS"
        );
    }

    #[test]
    fn sem_nada_vazio() {
        // Sem real, salva nem formato, o slot fica vazio.
        assert_eq!(quality_label_of(None, None, None), "");
    }

    #[test]
    fn sem_nada_sem_borda() {
        // Sem nada salvo e sem stream, o selo não renderiza borda (o slot
        // só reserva o espaço); qualquer fonte presente volta a bordar.
        assert!(!quality_has_border(None, None, None));
        assert!(quality_has_border(None, Some(AudioQuality::High), None));
        assert!(quality_has_border(Some(AudioQuality::High), None, None));
        assert!(quality_has_border(None, None, Some((16, 44_100))));
    }

    #[test]
    fn formato_pcm_simples_e_teal_mesmo_sem_real() {
        // PCM 16/44.1 sem tier conhecido: teal, nunca dourado.
        assert_eq!(
            quality_color_of(None, None, Some((16, 44_100))),
            color::QUALITY_LOSSLESS
        );
    }

    #[test]
    fn formato_vence_tier_hires_na_cor() {
        // Formato vence: tier hi-res com PCM 16/44.1 fica teal.
        assert_eq!(
            quality_color_of(Some(AudioQuality::HiResLossless), None, Some((16, 44_100))),
            color::QUALITY_LOSSLESS
        );
    }

    #[test]
    fn formato_hires_de_verdade_e_dourado() {
        // Hi-res de verdade (≥24 bits ou >48 kHz) é dourado, qualquer tier.
        assert_eq!(
            quality_color_of(None, None, Some((24, 96_000))),
            color::QUALITY_HI_RES
        );
        assert_eq!(
            quality_color_of(Some(AudioQuality::Lossless), None, Some((16, 192_000))),
            color::QUALITY_HI_RES
        );
        assert_eq!(
            quality_color_of(None, None, Some((24, 44_100))),
            color::QUALITY_HI_RES
        );
        // Fronteira: 16 bits a exatamente 48 kHz ainda é teal.
        assert_eq!(
            quality_color_of(None, None, Some((16, 48_000))),
            color::QUALITY_LOSSLESS
        );
    }

    #[test]
    fn sem_formato_cor_segue_tier() {
        assert_eq!(
            quality_color_of(Some(AudioQuality::HiResLossless), None, None),
            color::QUALITY_HI_RES
        );
        assert_eq!(
            quality_color_of(Some(AudioQuality::Lossless), None, None),
            color::QUALITY_LOSSLESS
        );
        for q in [AudioQuality::High, AudioQuality::Low] {
            assert_eq!(quality_color_of(Some(q), None, None), color::QUALITY_LOW);
        }
    }

    #[test]
    fn salva_hires_sem_stream_e_dourado() {
        // A cor deriva do tier salvo (nunca persistida): MAX salvo é
        // dourado mesmo sem stream.
        assert_eq!(
            quality_color_of(None, Some(AudioQuality::HiResLossless), None),
            color::QUALITY_HI_RES
        );
        // E o tier atual vence a salva na cor.
        assert_eq!(
            quality_color_of(
                Some(AudioQuality::Lossless),
                Some(AudioQuality::HiResLossless),
                None
            ),
            color::QUALITY_LOSSLESS
        );
    }

    #[test]
    fn sem_nada_cor_neutra() {
        // Sem tier nem formato, a cor é a neutra do slot.
        assert_eq!(quality_color_of(None, None, None), color::QUALITY_LOW);
        assert_ne!(quality_color_of(None, None, None), color::QUALITY_HI_RES);
        assert_ne!(quality_color_of(None, None, None), color::QUALITY_LOSSLESS);
    }
}

#[cfg(test)]
mod tests_faixas_da_colecao {
    use super::{DetailTrack, faixas_da_colecao};

    fn faixa(id: u64, titulo: &str, artista: &str, explicito: bool) -> DetailTrack {
        DetailTrack {
            id,
            title: titulo.into(),
            artist: artista.into(),
            duration_secs: 200,
            artist_ids: vec![10],
            album_id: Some(90),
            album_title: Some("O Álbum".into()),
            album_year: None,
            album_cover: None,
            explicito,
            ai: false,
        }
    }

    fn lista_cheia() -> Vec<DetailTrack> {
        vec![
            faixa(3, "Zebra", "Beatriz", false),
            faixa(1, "abacaxi", "Carlos", true),
            faixa(2, "Maçã", "ana", false),
        ]
    }

    #[test]
    fn filtra_explicitas_na_ordem_de_adicao() {
        let itens = faixas_da_colecao(&lista_cheia(), true, "added");
        assert_eq!(itens.iter().map(|t| t.id).collect::<Vec<_>>(), vec![3, 2]);
        // Sem filtro, a lista cheia volta na ordem de adição.
        let itens = faixas_da_colecao(&lista_cheia(), false, "added");
        assert_eq!(
            itens.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![3, 1, 2]
        );
    }

    #[test]
    fn ordena_por_titulo_e_artista() {
        let itens = faixas_da_colecao(&lista_cheia(), false, "alphabetical");
        assert_eq!(
            itens.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
        let itens = faixas_da_colecao(&lista_cheia(), false, "artist");
        assert_eq!(
            itens.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![2, 3, 1]
        );
    }
}

#[cfg(test)]
mod tests_fullscreen {
    use super::{View, cover_shown, now_playing_place};

    #[test]
    fn capa_fullscreen_respeita_altura_e_largura() {
        // Altura manda: 900 * 0.667 fica abaixo de 1400 - 210.
        let so = now_playing_place(1400.0, 900.0, 0.0, 812.0, false);
        let capa = so.cover.expect("só capa tem capa");
        assert!((capa.w - 600.3).abs() < 0.01, "{capa:?}");
        assert!(so.content.is_none());
        // Largura manda: 700 - 210 = 490 fica abaixo de 900 * 0.667.
        let estreita = now_playing_place(700.0, 900.0, 0.0, 812.0, false);
        let capa = estreita.cover.expect("só capa tem capa");
        assert_eq!(capa.w, 490.0);
        // Centrada: (700 - 490) / 2 = 105 de cada lado.
        assert_eq!(capa.x, 105.0);
    }

    #[test]
    fn placement_com_aba_segue_o_tidal_medido() {
        // TIDAL a 2000x1107 (titlebar de 28): com aba, capa ~682 em x
        // ~243 e coluna de x 1016 a ~1756.
        let p = now_playing_place(2000.0, 1107.0, 28.0, 1019.0, true);
        let capa = p.cover.expect("capa com aba");
        assert!((capa.w - 682.0).abs() < 3.0, "{capa:?}");
        assert!((capa.x - 243.0).abs() < 3.0, "{capa:?}");
        let coluna = p.content.expect("coluna com aba");
        assert!((coluna.x - 1016.0).abs() < 1.0, "{coluna:?}");
        assert!((coluna.x + coluna.w - 1756.0).abs() < 2.0, "{coluna:?}");
    }

    #[test]
    fn area_estreita_com_aba_mostra_so_a_coluna() {
        // Janela de 1000 com a fila aberta: sem capa, coluna a 58.
        let p = now_playing_place(630.0, 800.0, 0.0, 712.0, true);
        assert!(p.cover.is_none());
        let coluna = p.content.expect("coluna sem capa");
        assert_eq!(coluna.x, 58.0);
    }

    #[test]
    fn miniatura_da_barra_some_somente_no_fullscreen() {
        // No now-playing a capa grande já ocupa a tela: só a miniatura some.
        assert!(!cover_shown(&View::NowPlaying));
        // Nas demais vistas a miniatura continua (os dois ramos do espelho).
        assert!(cover_shown(&View::Home));
        assert!(cover_shown(&View::Search));
    }
}

#[cfg(test)]
mod tests_retrato {
    use super::{
        deve_persistir_retrato, fila_do_retrato, repeat_de_texto, repeat_do_retrato,
        retrato_posicao_restaurada,
    };

    #[test]
    fn restore_aplica_posicao_sem_recarimbar_escuta() {
        let inicio = 1_791_763_158_000;
        let (posicao, escuta) = retrato_posicao_restaurada(42_000, Some(inicio));
        assert_eq!(posicao, 42.0);
        // O carimbo salvo volta intacto: nada de agora_ms() por cima.
        assert_eq!(escuta, Some(inicio));

        // Retrato antigo sem carimbo: posição 0, escuta nenhuma.
        let (posicao, escuta) = retrato_posicao_restaurada(0, None);
        assert_eq!(posicao, 0.0);
        assert_eq!(escuta, None);
    }

    #[test]
    fn throttle_do_retrato_respeita_cinco_segundos() {
        let agora = std::time::Instant::now();
        assert!(deve_persistir_retrato(None, agora));
        assert!(!deve_persistir_retrato(Some(agora), agora));
        assert!(!deve_persistir_retrato(
            Some(agora),
            agora + std::time::Duration::from_secs(4)
        ));
        assert!(deve_persistir_retrato(
            Some(agora),
            agora + std::time::Duration::from_secs(5)
        ));
    }

    #[test]
    fn fila_do_retrato_monta_ordem_de_tocar() {
        let faixa = |id: u64| talune_engine::Track {
            id,
            ..Default::default()
        };
        let visao = talune_engine::QueueView {
            context_uri: "ctx".into(),
            current: Some(faixa(7)),
            queued: vec![faixa(8)],
            next_up: vec![faixa(9), faixa(10)],
            next_up_current: 2,
        };
        let (ids, index) = fila_do_retrato(Some(&visao), 7, &[], 0);
        assert_eq!(ids, ["7", "8", "9", "10"]);
        assert_eq!(index, 0);

        // Corrente fora do retrato do motor entra na cabeça.
        let (ids, index) = fila_do_retrato(Some(&visao), 42, &[], 0);
        assert_eq!(ids, ["42", "7", "8", "9", "10"]);
        assert_eq!(index, 0);

        // Sem retrato do motor, vale a fila conhecida (fallback).
        let (ids, index) = fila_do_retrato(None, 7, &["8".into(), "7".into()], 1);
        assert_eq!(ids, ["8", "7"]);
        assert_eq!(index, 1);
    }

    #[test]
    fn repeat_do_retrato_vai_e_volta() {
        for modo in [
            talune_engine::RepeatMode::Off,
            talune_engine::RepeatMode::Context,
            talune_engine::RepeatMode::Track,
        ] {
            assert_eq!(repeat_de_texto(repeat_do_retrato(modo)), modo);
        }
        assert_eq!(repeat_de_texto(""), talune_engine::RepeatMode::Off);
        assert_eq!(
            repeat_de_texto("desconhecido"),
            talune_engine::RepeatMode::Off
        );
    }
}

#[cfg(test)]
mod tests_settings_conta {
    use super::{SETTINGS_IMPORT_MARK, importar_settings_do_json_uma_vez};
    use crate::settings::{Locale, Settings};

    fn block_on<F: std::future::Future>(fut: F) -> F::Output {
        crate::runtime::runtime().block_on(fut)
    }

    #[test]
    fn settings_no_db_sobrevive_reabertura_e_importa_json_uma_vez() {
        let dir = tempfile::tempdir().unwrap();
        let dirs = talune_platform::paths::AppDirs::under(dir.path());
        // Sem DB (pré-login): o JSON sobrevive à reabertura.
        let antes = Settings {
            locale: Locale::En,
            ui_scale: 1.25,
            quality: "low".into(),
            sidebar_recolhida: true,
            lastfm_key: "segredo".into(),
            ..Settings::default()
        };
        antes.save(&dirs).unwrap();
        assert_eq!(Settings::load(&dirs), antes);

        // Login: a conta nova importa o JSON uma vez para o banco.
        let conta = talune_library_local::Library::open(&dirs.state, "7").unwrap();
        let mut correntes = Settings::load(&dirs);
        let linhas = block_on(importar_settings_do_json_uma_vez(&conta, &correntes)).unwrap();
        correntes.apply_kv_rows(&linhas);
        assert_eq!(correntes.quality, "low");
        assert!(correntes.sidebar_recolhida);
        assert_eq!(correntes.lastfm_key, "segredo");
        // O bootstrap não vira linha do banco.
        assert!(!linhas.iter().any(|(k, _)| k == "locale"
            || k == "ui_scale"
            || k == "prefer_discrete_gpu"
            || k == "window_state"));
        assert_eq!(
            block_on(conta.meta(SETTINGS_IMPORT_MARK))
                .unwrap()
                .as_deref(),
            Some("1")
        );

        // Segunda importação não ressemeia: o banco vence o JSON.
        let alteradas = Settings {
            quality: "hi_res".into(),
            sidebar_recolhida: false,
            ..antes
        };
        alteradas.save(&dirs).unwrap();
        let mut de_novo = Settings::load(&dirs);
        assert_eq!(de_novo.quality, "hi_res");
        let linhas = block_on(importar_settings_do_json_uma_vez(&conta, &de_novo)).unwrap();
        de_novo.apply_kv_rows(&linhas);
        assert_eq!(de_novo.quality, "low");
        assert!(de_novo.sidebar_recolhida);
        // O JSON continua valendo para o bootstrap.
        assert_eq!(de_novo.locale, Locale::En);
        assert_eq!(de_novo.ui_scale, 1.25);
    }
}

#[cfg(test)]
mod tests_continuar {
    use super::continue_target;

    #[test]
    fn continue_target_usa_a_faixa_atual_da_mesma_colecao() {
        assert_eq!(
            continue_target("album-7", Some("album-7"), Some(3), &[1, 2, 3]),
            Some(3)
        );
    }

    #[test]
    fn continue_target_primeira_faixa_de_outra_colecao() {
        // Fila de outra coleção: começa da primeira do cartão.
        assert_eq!(
            continue_target("album-7", Some("album-9"), Some(3), &[11, 12, 13]),
            Some(11)
        );
        // Sem fila atual: também começa da primeira.
        assert_eq!(
            continue_target("album-7", None, None, &[11, 12, 13]),
            Some(11)
        );
        // Atual fora do cartão: primeira (não toca fantasma).
        assert_eq!(
            continue_target("album-7", Some("album-7"), Some(99), &[1, 2, 3]),
            Some(1)
        );
    }

    #[test]
    fn continue_target_sem_faixas_e_none() {
        assert_eq!(
            continue_target("album-7", Some("album-7"), Some(3), &[]),
            None
        );
        assert_eq!(continue_target("album-7", None, None, &[]), None);
    }
}
