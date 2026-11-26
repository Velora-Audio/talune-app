use serde_json::{json, Value};

use crate::payloads::{
    AlbumCredits, AlbumReview, AudioFormat, AuthChallenge, AuthChanged, AuthCompleteParams,
    AuthLoginParams, AuthState, CacheClearResult, CachePruneResult, CacheScopeParams,
    CacheStatsResult, CatalogCreditsParams, CatalogDetailParams, CatalogExploreParams,
    CatalogHomeParams, CatalogItem, CatalogMoreParams, CollectionFeedParams, CollectionFeedResult,
    CollectionPurchasesResult, CreditContributor, CreditRole, DeviceInfo, FinishedTrack,
    HistoryEntry, ImageGetParams, ImageGetResult, LibraryHistoryParams, LibraryHistoryResult,
    LibraryQueryParams, LibraryQueryResult, LibraryRecentAlbumsParams, LibraryRecentAlbumsResult,
    LibraryRecentsParams, LibraryRecentsRemoveParams, LibraryRecentsRemoveResult,
    LibraryRecentsResult, LibrarySaveParams, LibrarySaveResult, PlaybackState, Quality,
    QueueShuffleParams, QueueShuffleResult, QueueShuffleScope, QueueSnapshot, QueueSource,
    QueueUnshuffleResult, RecentAlbumEntry, RecentsDay, RecentsEntry, RepeatSetParams,
    SaveLaterListParams, SaveLaterPage, ScrobbleChallenge, ScrobbleCompleteParams, ScrobbleStatus,
    SettingsGetParams, SettingsSetParams, SettingsValue, StatusSnapshot, TrackCredits,
    TrackStarted, UserProfile, VideoGetParams, VideoGetResult,
};
use crate::{
    auth_flows, auth_states, cache_scopes, capabilities, catalog_limits, cover_settings,
    error_codes, events, image_limits, library_limits, library_save_kinds, methods,
    playback_states, quality_tiers, queue_scope_kinds, repeat_modes, video_limits, Event, Hello,
    Message, Peer, ProtocolError, Request, Response,
};

mod catalog;

use catalog::PlaylistLookup;

pub struct FakeDaemon {
    status: StatusSnapshot,
    queue: Vec<i64>,
    original: Vec<i64>,
    index: usize,
    seed: Option<u32>,
    source: Option<QueueSource>,
    scope: Option<QueueShuffleScope>,
    next_seed: u32,
    next_seq: u64,
    last_seq: u64,
    logged_in: bool,
    pending_login: Option<AuthChallenge>,
    logins_started: u32,
    cover_animated: bool,
    cover_cache_budget_mb: u32,
    saved: Vec<String>,
    hidden_recents: Vec<String>,
    scrobble_connected: bool,
    scrobble_username: Option<String>,
    pending_scrobble: Option<ScrobbleChallenge>,
    scrobble_logins: u32,
}

impl Default for FakeDaemon {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeDaemon {
    pub fn new() -> Self {
        Self {
            status: StatusSnapshot {
                status: playback_states::STOPPED.into(),
                track_id: None,
                index: 0,
                position_ms: 0,
                duration_ms: 0,
                format: AudioFormat::default(),
                device: None,
                bit_perfect: false,
                autoplay: false,
                repeat: repeat_modes::OFF.into(),
                volume: 1.0,
                error: None,
                finished: Vec::<FinishedTrack>::new(),
                device_id: None,
                mode: None,
                fallback_reason: None,
                buffering: None,
                seq: None,
                source: None,
                quality_tier: None,
                quality_label: None,
                quality_requested: None,
                muted: None,
                volume_locked: None,
                volume_lock_reason: None,
                volume_forced: None,
                output: None,
                converted: None,
                fallback: None,
                saved: None,
            },
            queue: Vec::new(),
            original: Vec::new(),
            index: 0,
            seed: None,
            source: None,
            scope: None,
            next_seed: 1,
            next_seq: 1,
            last_seq: 0,
            logged_in: false,
            pending_login: None,
            logins_started: 0,
            cover_animated: cover_settings::DEFAULT_ANIMATED,
            cover_cache_budget_mb: cover_settings::DEFAULT_CACHE_BUDGET_MB,
            saved: Vec::new(),
            hidden_recents: Vec::new(),
            scrobble_connected: false,
            scrobble_username: None,
            pending_scrobble: None,
            scrobble_logins: 0,
        }
    }

    pub fn handle(&mut self, message: Message) -> Vec<Message> {
        match message {
            Message::Hello(_) => vec![Message::Hello(Hello::server(
                Peer {
                    name: "talune-fake".into(),
                    version: env!("CARGO_PKG_VERSION").into(),
                    pid: None,
                },
                capabilities::ALL
                    .iter()
                    .map(|value| (*value).to_owned())
                    .collect(),
            ))],
            Message::Request(request) => self.request(request),
            Message::Response(_) | Message::Event(_) => Vec::new(),
        }
    }

    fn request(&mut self, request: Request) -> Vec<Message> {
        let id = request.id;
        let method = request.method.clone();
        match method.as_str() {
            methods::PING => vec![ok(&method, id, json!({"pong": true}))],
            methods::STATUS => {
                let mut snapshot = self.status.clone();
                snapshot.seq = Some(self.last_seq);
                snapshot.saved = snapshot.track_id.and_then(|id| self.track_saved(id));
                vec![ok(&method, id, to_value(&snapshot))]
            }
            methods::PLAY => self.play(id, request.params),
            methods::PAUSE => {
                self.status.status = playback_states::PAUSED.into();
                self.transition(&method, id)
            }
            methods::RESUME => {
                self.status.status = playback_states::PLAYING.into();
                self.transition(&method, id)
            }
            methods::STOP => {
                self.status.status = playback_states::STOPPED.into();
                self.status.track_id = None;
                self.transition(&method, id)
            }
            methods::QUEUE_GET => vec![ok(&method, id, self.queue_value())],
            methods::QUEUE_SET => self.queue_set(&method, id, request.params),
            methods::QUEUE_SHUFFLE => self.queue_shuffle(&method, id, request.params),
            methods::QUEUE_UNSHUFFLE => self.queue_unshuffle(&method, id),
            methods::DEVICES_LIST => vec![ok(
                &method,
                id,
                to_value(&[DeviceInfo {
                    id: "builtin".into(),
                    name: "Built-in Output".into(),
                    is_default: true,
                }]),
            )],
            methods::DEVICE_SELECT | methods::EXCLUSIVE_SET => vec![ok(&method, id, json!({}))],
            methods::REPEAT_SET => self.repeat_set(&method, id, request.params),
            methods::MUTE_SET => self.mute_set(id, request.params),
            methods::VOLUME_SET => {
                let Some(volume) = request.params.get("volume").and_then(Value::as_f64) else {
                    return vec![invalid_params(&method, id)];
                };
                let forced = request
                    .params
                    .get("force")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                self.status.volume = volume.clamp(0.0, 1.0) as f32;
                self.status.volume_forced = Some(forced);
                let response = ok(&method, id, json!({}));
                let state = PlaybackState {
                    status: self.status.status.clone(),
                    buffering: None,
                    position_ms: None,
                    duration_ms: None,
                    repeat: None,
                    source: self.source.clone(),
                    volume: Some(self.status.volume),
                    muted: self.status.muted,
                };
                let event = self.event(events::PLAYBACK_STATE, to_value(&state));
                vec![response, event]
            }
            methods::QUALITY_SET => self.quality_set(id, request.params),
            methods::CACHE_STATS => self.cache_stats(&method, id, request.params),
            methods::CACHE_PRUNE => self.cache_prune(&method, id, request.params),
            methods::CACHE_CLEAR => self.cache_clear(&method, id, request.params),
            methods::AUTH_STATUS => vec![ok(&method, id, to_value(&self.auth_state()))],
            methods::AUTH_LOGIN => self.auth_login(id, request.params),
            methods::AUTH_COMPLETE => self.auth_complete(id, request.params),
            methods::AUTH_LOGOUT => self.auth_logout(id),
            methods::LIBRARY_QUERY => self.library_query(id, request.params),
            methods::LIBRARY_SAVE => self.library_save(&method, id, request.params, true),
            methods::LIBRARY_REMOVE => self.library_save(&method, id, request.params, false),
            methods::LIBRARY_RECENTS => self.library_recents(id, request.params),
            methods::LIBRARY_RECENTS_REMOVE => self.library_recents_remove(id, request.params),
            methods::LIBRARY_HISTORY => library_history(id, request.params),
            methods::LIBRARY_RECENT_ALBUMS => library_recent_albums(id, request.params),
            methods::CATALOG_HOME => self.catalog_home(id, request.params),
            methods::CATALOG_ARTIST | methods::CATALOG_ALBUM | methods::CATALOG_PLAYLIST => {
                self.catalog_detail(&method, id, request.params)
            }
            methods::CATALOG_MORE => self.catalog_more(id, request.params),
            methods::CATALOG_ALBUM_CREDITS => self.catalog_album_credits(id, request.params),
            methods::CATALOG_EXPLORE => self.catalog_explore(id, request.params),
            methods::CATALOG_VIDEO => self.catalog_video(id, request.params),
            methods::SCROBBLE_STATUS => vec![ok(&method, id, to_value(&self.scrobble_status()))],
            methods::SCROBBLE_LOGIN => self.scrobble_login(id),
            methods::SCROBBLE_COMPLETE => self.scrobble_complete(id, request.params),
            methods::SCROBBLE_LOGOUT => self.scrobble_logout(id),
            methods::COLLECTION_SAVE_LATER => self.collection_save_later(id, request.params),
            methods::COLLECTION_SAVE_LATER_ADD => {
                self.library_save(&method, id, request.params, true)
            }
            methods::COLLECTION_SAVE_LATER_REMOVE => {
                self.library_save(&method, id, request.params, false)
            }
            methods::COLLECTION_PURCHASES => self.collection_purchases(id),
            methods::COLLECTION_MIXES => self.collection_mixes(id, request.params),
            methods::COLLECTION_FEED => self.collection_feed(id, request.params),
            methods::IMAGE_GET => image_get(id, request.params),
            methods::VIDEO_GET => video_get(id, request.params),
            methods::SETTINGS_GET => self.settings_get(id, request.params),
            methods::SETTINGS_SET => self.settings_set(id, request.params),
            _ => vec![error(
                &method,
                id,
                error_codes::UNSUPPORTED_METHOD,
                "método não suportado",
            )],
        }
    }

    fn cover_setting(&self, key: &str) -> Option<Value> {
        match key {
            cover_settings::KEY_QUALITY => Some(json!(cover_settings::MAXIMUM)),
            cover_settings::KEY_ANIMATED => Some(json!(self.cover_animated)),
            cover_settings::KEY_CACHE_BUDGET_MB => Some(json!(self.cover_cache_budget_mb)),
            _ => None,
        }
    }

    fn settings_get(&self, id: u64, params: Value) -> Vec<Message> {
        let Ok(params) = serde_json::from_value::<SettingsGetParams>(params) else {
            return vec![invalid_params(methods::SETTINGS_GET, id)];
        };
        let Some(value) = self.cover_setting(&params.key) else {
            return vec![unsupported(methods::SETTINGS_GET, id)];
        };
        vec![ok(
            methods::SETTINGS_GET,
            id,
            to_value(&SettingsValue {
                key: params.key,
                value,
            }),
        )]
    }

    fn settings_set(&mut self, id: u64, params: Value) -> Vec<Message> {
        let Ok(params) = serde_json::from_value::<SettingsSetParams>(params) else {
            return vec![invalid_params(methods::SETTINGS_SET, id)];
        };
        match (params.key.as_str(), &params.value) {
            (cover_settings::KEY_QUALITY, Value::String(quality))
                if cover_settings::is_quality(quality) => {}
            (cover_settings::KEY_ANIMATED, Value::Bool(enabled)) => {
                self.cover_animated = *enabled;
            }
            (cover_settings::KEY_CACHE_BUDGET_MB, Value::Number(value)) => {
                let Some(value) = value.as_u64() else {
                    return vec![invalid_params(methods::SETTINGS_SET, id)];
                };
                let Ok(value) = u32::try_from(value) else {
                    return vec![invalid_params(methods::SETTINGS_SET, id)];
                };
                if !cover_settings::is_cache_budget_mb(value) {
                    return vec![invalid_params(methods::SETTINGS_SET, id)];
                }
                self.cover_cache_budget_mb = value;
            }
            (key, _) if cover_settings::is_key(key) => {
                return vec![invalid_params(methods::SETTINGS_SET, id)];
            }
            _ => return vec![unsupported(methods::SETTINGS_SET, id)],
        }
        let value = self.cover_setting(&params.key).unwrap_or(Value::Null);
        vec![ok(
            methods::SETTINGS_SET,
            id,
            to_value(&SettingsValue {
                key: params.key,
                value,
            }),
        )]
    }

    #[allow(clippy::result_large_err)]
    fn cache_scope(&self, method: &str, id: u64, params: Value) -> Result<String, Message> {
        let Ok(parsed) = serde_json::from_value::<CacheScopeParams>(params) else {
            return Err(invalid_params(method, id));
        };
        if !parsed.is_known_scope() {
            return Err(invalid_params(method, id));
        }
        Ok(parsed.scope().to_owned())
    }

    fn cache_stats(&self, method: &str, id: u64, params: Value) -> Vec<Message> {
        let scope = match self.cache_scope(method, id, params) {
            Ok(scope) => scope,
            Err(message) => return vec![message],
        };
        let max_bytes = if scope == cache_scopes::COVERS {
            u64::from(self.cover_cache_budget_mb) * 1024 * 1024
        } else {
            0
        };
        vec![ok(
            method,
            id,
            to_value(&CacheStatsResult {
                files: 0,
                bytes: 0,
                max_bytes,
                oldest: None,
                newest: None,
            }),
        )]
    }

    fn cache_prune(&self, method: &str, id: u64, params: Value) -> Vec<Message> {
        if let Err(message) = self.cache_scope(method, id, params) {
            return vec![message];
        }
        vec![ok(
            method,
            id,
            to_value(&CachePruneResult {
                removed: 0,
                freed_bytes: 0,
            }),
        )]
    }

    fn cache_clear(&self, method: &str, id: u64, params: Value) -> Vec<Message> {
        if let Err(message) = self.cache_scope(method, id, params) {
            return vec![message];
        }
        vec![ok(method, id, to_value(&CacheClearResult { removed: 0 }))]
    }

    pub fn complete_login(&mut self) -> Vec<Message> {
        if self.pending_login.take().is_none() {
            return Vec::new();
        }
        self.logged_in = true;
        let auth = self.auth_state();
        vec![self.auth_event(auth_states::LOGGED_IN, None, None, Some(auth))]
    }

    pub fn fail_login(&mut self, reason: &str) -> Vec<Message> {
        let Some(challenge) = self.pending_login.take() else {
            return Vec::new();
        };
        vec![self.auth_event(
            auth_states::FAILED,
            Some(challenge.login_id),
            Some(reason.to_owned()),
            None,
        )]
    }

    fn auth_state(&self) -> AuthState {
        AuthState {
            logged_in: self.logged_in,
            tier: self.logged_in.then_some(Quality::Lossless),
            expires_at: None,
            country: self.logged_in.then(|| "BR".to_owned()),
            pending: self.pending_login.is_some().then_some(true),
            profile: self.logged_in.then(fixture_profile),
        }
    }

    fn auth_login(&mut self, id: u64, params: Value) -> Vec<Message> {
        let params: AuthLoginParams = serde_json::from_value(params).unwrap_or_default();
        let challenge = match params.flow() {
            auth_flows::DEVICE => AuthChallenge {
                login_id: String::new(),
                flow: auth_flows::DEVICE.into(),
                user_code: "ABCDE".into(),
                verification_uri: "https://link.example/device".into(),
                verification_uri_complete: Some("https://link.example/device/ABCDE".into()),
                expires_in: 300,
                interval: 5,
            },
            auth_flows::EXTERNAL => AuthChallenge {
                login_id: String::new(),
                flow: auth_flows::EXTERNAL.into(),
                user_code: String::new(),
                verification_uri: "https://login.example/authorize?response_type=code&client_id=fixture-client&redirect_uri=https%3A%2F%2F127.0.0.1%3A8788%2Fcallback&code_challenge_method=S256&code_challenge=fixture-challenge&state=fixture-state".into(),
                verification_uri_complete: None,
                expires_in: 300,
                interval: 0,
            },
            _ => {
                return vec![error(
                    methods::AUTH_LOGIN,
                    id,
                    error_codes::UNSUPPORTED_CAPABILITY,
                    "fluxo não suportado",
                )];
            }
        };
        if let Some(challenge) = &self.pending_login {
            return vec![ok(methods::AUTH_LOGIN, id, to_value(challenge))];
        }
        self.logins_started += 1;
        let challenge = AuthChallenge {
            login_id: format!("login-{:04}", self.logins_started),
            ..challenge
        };
        let response = ok(methods::AUTH_LOGIN, id, to_value(&challenge));
        let login_id = challenge.login_id.clone();
        self.pending_login = Some(challenge);
        let event = self.auth_event(auth_states::PENDING, Some(login_id), None, None);
        vec![response, event]
    }

    fn auth_complete(&mut self, id: u64, params: Value) -> Vec<Message> {
        let Ok(params) = serde_json::from_value::<AuthCompleteParams>(params) else {
            return vec![invalid_params(methods::AUTH_COMPLETE, id)];
        };
        if params.login_id.is_empty() || params.callback_url.trim().is_empty() {
            return vec![invalid_params(methods::AUTH_COMPLETE, id)];
        }
        let matches = self
            .pending_login
            .as_ref()
            .is_some_and(|challenge| challenge.login_id == params.login_id);
        if !matches {
            return vec![error(
                methods::AUTH_COMPLETE,
                id,
                error_codes::INVALID_REQUEST,
                "login pendente não encontrado",
            )];
        }
        if params.callback_url.contains("error=") {
            self.pending_login = None;
            return vec![
                error(
                    methods::AUTH_COMPLETE,
                    id,
                    error_codes::INTERNAL,
                    "autorização negada",
                ),
                self.auth_event(
                    auth_states::FAILED,
                    Some(params.login_id),
                    Some("denied".into()),
                    None,
                ),
            ];
        }
        if !params.callback_url.contains("code=") {
            return vec![error(
                methods::AUTH_COMPLETE,
                id,
                error_codes::INVALID_REQUEST,
                "URL sem code",
            )];
        }
        self.pending_login = None;
        self.logged_in = true;
        let auth = self.auth_state();
        vec![
            ok(methods::AUTH_COMPLETE, id, to_value(&auth)),
            self.auth_event(auth_states::LOGGED_IN, None, None, Some(auth)),
        ]
    }

    fn auth_logout(&mut self, id: u64) -> Vec<Message> {
        let changed = self.logged_in || self.pending_login.is_some();
        self.logged_in = false;
        self.pending_login = None;
        let mut messages = vec![ok(methods::AUTH_LOGOUT, id, json!({}))];
        if changed {
            let auth = self.auth_state();
            messages.push(self.auth_event(auth_states::LOGGED_OUT, None, None, Some(auth)));
        }
        messages
    }

    fn library_query(&self, id: u64, params: Value) -> Vec<Message> {
        let Ok(params) = serde_json::from_value::<LibraryQueryParams>(params) else {
            return vec![invalid_params(methods::LIBRARY_QUERY, id)];
        };
        if params.kind.is_empty()
            || params.limit == Some(0)
            || params
                .limit
                .is_some_and(|limit| limit > library_limits::MAX)
        {
            return vec![invalid_params(methods::LIBRARY_QUERY, id)];
        }
        let Some(mut items) = catalog::library(&params.kind, params.sort()) else {
            return vec![invalid_params(methods::LIBRARY_QUERY, id)];
        };
        let total = items.len() as u64;
        let offset = params.offset() as usize;
        items = items
            .into_iter()
            .skip(offset)
            .take(params.limit() as usize)
            .collect();
        vec![ok(
            methods::LIBRARY_QUERY,
            id,
            to_value(&LibraryQueryResult { items, total }),
        )]
    }

    fn library_save(&mut self, method: &str, id: u64, params: Value, save: bool) -> Vec<Message> {
        let Ok(params) = serde_json::from_value::<LibrarySaveParams>(params) else {
            return vec![invalid_params(method, id)];
        };
        if params.id.is_empty() || !params.is_known_kind() {
            return vec![invalid_params(method, id)];
        }
        if !self.logged_in {
            return vec![session_required(method, id)];
        }
        let key = format!("{}:{}", params.kind, params.id);
        if save {
            if !self.saved.contains(&key) {
                self.saved.push(key);
            }
        } else {
            self.saved.retain(|known| known != &key);
        }
        let result = LibrarySaveResult {
            kind: params.kind,
            id: params.id,
            saved: save,
        };
        vec![ok(method, id, to_value(&result))]
    }

    fn track_saved(&self, track_id: i64) -> Option<bool> {
        self.logged_in.then(|| {
            self.saved
                .contains(&format!("{}:{}", library_save_kinds::TRACK, track_id))
        })
    }

    fn catalog_home(&self, id: u64, params: Value) -> Vec<Message> {
        let params = if params.is_null() {
            CatalogHomeParams::default()
        } else {
            match serde_json::from_value(params) {
                Ok(params) => params,
                Err(_) => return vec![invalid_params(methods::CATALOG_HOME, id)],
            }
        };
        if !valid_limit(params.limit) {
            return vec![invalid_params(methods::CATALOG_HOME, id)];
        }
        let page = catalog::home(self.logged_in, params.seed.as_deref());
        vec![ok(methods::CATALOG_HOME, id, to_value(&page))]
    }

    fn catalog_detail(&self, method: &str, id: u64, params: Value) -> Vec<Message> {
        let Ok(params) = serde_json::from_value::<CatalogDetailParams>(params) else {
            return vec![invalid_params(method, id)];
        };
        if params.id.is_empty() || !valid_limit(params.limit) {
            return vec![invalid_params(method, id)];
        }
        let page = match method {
            methods::CATALOG_ARTIST => catalog::artist_page(
                self.logged_in,
                &params.id,
                self.saved
                    .contains(&format!("{}:{}", library_save_kinds::ARTIST, params.id)),
            ),
            methods::CATALOG_ALBUM => catalog::album_page(self.logged_in, &params.id),
            _ => match catalog::playlist_page(self.logged_in, &params.id) {
                PlaylistLookup::Found(page) => Some(*page),
                PlaylistLookup::NeedsSession => return vec![session_required(method, id)],
                PlaylistLookup::Missing => None,
            },
        };
        match page {
            Some(page) => vec![ok(method, id, to_value(&page))],
            None => vec![error(
                method,
                id,
                error_codes::NOT_FOUND,
                "entidade inexistente",
            )],
        }
    }

    fn library_recents(&self, id: u64, params: Value) -> Vec<Message> {
        let params = if params.is_null() {
            LibraryRecentsParams::default()
        } else {
            match serde_json::from_value::<LibraryRecentsParams>(params) {
                Ok(params) => params,
                Err(_) => return vec![invalid_params(methods::LIBRARY_RECENTS, id)],
            }
        };
        if !params.is_valid() {
            return vec![invalid_params(methods::LIBRARY_RECENTS, id)];
        }
        let mut days = vec![
            RecentsDay {
                date: "2026-11-09".into(),
                entries: vec![RecentsEntry {
                    kind: "album".into(),
                    title: "Álbum Um".into(),
                    subtitle: Some("Álbum".into()),
                    item_type: Some(crate::item_types::ALBUM.into()),
                    item_id: Some("2001".into()),
                    owner: Some("Artista Alfa".into()),
                    image_id: Some("alb/2001".into()),
                    play_count: 8,
                    last_played_at: 1_760_000_000_000,
                }],
            },
            RecentsDay {
                date: "2026-11-08".into(),
                entries: vec![RecentsEntry {
                    kind: "playlist".into(),
                    title: "Playlist Pública".into(),
                    subtitle: Some("Playlist".into()),
                    item_type: Some(crate::item_types::PLAYLIST.into()),
                    item_id: Some("p-0001".into()),
                    owner: Some("Editorial".into()),
                    image_id: Some("pl/0001".into()),
                    play_count: 3,
                    last_played_at: 1_759_900_000_000,
                }],
            },
        ];
        for day in &mut days {
            day.entries.retain(|entry| {
                let key = recent_key(&entry.kind, entry.item_id.as_deref().unwrap_or_default());
                !self.hidden_recents.contains(&key)
            });
        }
        days.retain(|day| !day.entries.is_empty());
        vec![ok(
            methods::LIBRARY_RECENTS,
            id,
            to_value(&LibraryRecentsResult { days }),
        )]
    }

    fn library_recents_remove(&mut self, id: u64, params: Value) -> Vec<Message> {
        let Ok(params) = serde_json::from_value::<LibraryRecentsRemoveParams>(params) else {
            return vec![invalid_params(methods::LIBRARY_RECENTS_REMOVE, id)];
        };
        if params.kind.is_empty() || params.item_id.is_empty() {
            return vec![invalid_params(methods::LIBRARY_RECENTS_REMOVE, id)];
        }
        let key = recent_key(&params.kind, &params.item_id);
        let removed = !self.hidden_recents.contains(&key);
        if removed {
            self.hidden_recents.push(key);
        }
        let response = ok(
            methods::LIBRARY_RECENTS_REMOVE,
            id,
            to_value(&LibraryRecentsRemoveResult { removed }),
        );
        if removed {
            vec![
                response,
                self.event(events::LIBRARY_RECENTS_CHANGED, json!({})),
            ]
        } else {
            vec![response]
        }
    }

    fn collection_save_later(&self, id: u64, params: Value) -> Vec<Message> {
        let params = if params.is_null() {
            SaveLaterListParams::default()
        } else {
            match serde_json::from_value::<SaveLaterListParams>(params) {
                Ok(params) => params,
                Err(_) => return vec![invalid_params(methods::COLLECTION_SAVE_LATER, id)],
            }
        };
        if !valid_limit(params.limit)
            || params.cursor.as_ref().is_some_and(|cursor| {
                cursor.is_empty() || cursor.len() > catalog_limits::MAX_CURSOR_LEN
            })
        {
            return vec![invalid_params(methods::COLLECTION_SAVE_LATER, id)];
        }
        let page = if params.cursor.as_deref() == Some("cur-save-later-2") {
            SaveLaterPage {
                items: vec![catalog::track_one()],
                next_cursor: None,
            }
        } else {
            SaveLaterPage {
                items: vec![catalog::album_one()],
                next_cursor: Some("cur-save-later-2".into()),
            }
        };
        vec![ok(methods::COLLECTION_SAVE_LATER, id, to_value(&page))]
    }

    fn collection_purchases(&self, id: u64) -> Vec<Message> {
        let result = CollectionPurchasesResult {
            albums: vec![catalog::album_one()],
            tracks: vec![catalog::track_one()],
            unreadable: 1,
        };
        vec![ok(methods::COLLECTION_PURCHASES, id, to_value(&result))]
    }

    fn collection_mixes(&self, id: u64, params: Value) -> Vec<Message> {
        let params = if params.is_null() {
            SaveLaterListParams::default()
        } else {
            match serde_json::from_value::<SaveLaterListParams>(params) {
                Ok(params) => params,
                Err(_) => return vec![invalid_params(methods::COLLECTION_MIXES, id)],
            }
        };
        if !valid_limit(params.limit)
            || params.cursor.as_ref().is_some_and(|cursor| {
                cursor.is_empty() || cursor.len() > catalog_limits::MAX_CURSOR_LEN
            })
        {
            return vec![invalid_params(methods::COLLECTION_MIXES, id)];
        }
        if !self.logged_in {
            return vec![session_required(methods::COLLECTION_MIXES, id)];
        }
        match catalog::mixes(params.cursor.as_deref()) {
            Some(page) => vec![ok(methods::COLLECTION_MIXES, id, to_value(&page))],
            None => vec![invalid_params(methods::COLLECTION_MIXES, id)],
        }
    }

    fn collection_feed(&self, id: u64, params: Value) -> Vec<Message> {
        let params = if params.is_null() {
            CollectionFeedParams::default()
        } else {
            match serde_json::from_value::<CollectionFeedParams>(params) {
                Ok(params) => params,
                Err(_) => return vec![invalid_params(methods::COLLECTION_FEED, id)],
            }
        };
        if !params.is_valid() {
            return vec![invalid_params(methods::COLLECTION_FEED, id)];
        }
        if !self.logged_in {
            return vec![session_required(methods::COLLECTION_FEED, id)];
        }
        let result: CollectionFeedResult = catalog::feed(params.limit());
        vec![ok(methods::COLLECTION_FEED, id, to_value(&result))]
    }

    fn catalog_explore(&self, id: u64, params: Value) -> Vec<Message> {
        let params = if params.is_null() {
            CatalogExploreParams::default()
        } else {
            match serde_json::from_value::<CatalogExploreParams>(params) {
                Ok(params) => params,
                Err(_) => return vec![invalid_params(methods::CATALOG_EXPLORE, id)],
            }
        };
        if !valid_limit(params.limit) {
            return vec![invalid_params(methods::CATALOG_EXPLORE, id)];
        }
        let page = catalog::explore(self.logged_in, params.seed.as_deref());
        vec![ok(methods::CATALOG_EXPLORE, id, to_value(&page))]
    }

    fn catalog_video(&self, id: u64, params: Value) -> Vec<Message> {
        let Ok(params) = serde_json::from_value::<CatalogDetailParams>(params) else {
            return vec![invalid_params(methods::CATALOG_VIDEO, id)];
        };
        if params.id.is_empty() || !valid_limit(params.limit) {
            return vec![invalid_params(methods::CATALOG_VIDEO, id)];
        }
        match catalog::video_page(self.logged_in, &params.id) {
            Some(page) => vec![ok(methods::CATALOG_VIDEO, id, to_value(&page))],
            None => vec![error(
                methods::CATALOG_VIDEO,
                id,
                error_codes::NOT_FOUND,
                "entidade inexistente",
            )],
        }
    }

    fn scrobble_status(&self) -> ScrobbleStatus {
        ScrobbleStatus {
            connected: self.scrobble_connected,
            username: self.scrobble_username.clone(),
            pending: Some(0),
            enabled: Some(true),
        }
    }

    fn scrobble_login(&mut self, id: u64) -> Vec<Message> {
        if let Some(challenge) = &self.pending_scrobble {
            return vec![ok(methods::SCROBBLE_LOGIN, id, to_value(challenge))];
        }
        self.scrobble_logins += 1;
        let challenge = ScrobbleChallenge {
            login_id: format!("scrobble-{:04}", self.scrobble_logins),
            verification_uri: "https://www.last.fm/api/auth/?api_key=fixture-public-key&token=fixture-request-token".into(),
            expires_in: 300,
        };
        let response = ok(methods::SCROBBLE_LOGIN, id, to_value(&challenge));
        self.pending_scrobble = Some(challenge);
        vec![response]
    }

    fn scrobble_complete(&mut self, id: u64, params: Value) -> Vec<Message> {
        let Ok(params) = serde_json::from_value::<ScrobbleCompleteParams>(params) else {
            return vec![invalid_params(methods::SCROBBLE_COMPLETE, id)];
        };
        let matches = self
            .pending_scrobble
            .as_ref()
            .is_some_and(|challenge| challenge.login_id == params.login_id);
        if !matches {
            return vec![error(
                methods::SCROBBLE_COMPLETE,
                id,
                error_codes::INVALID_REQUEST,
                "login pendente não encontrado",
            )];
        }
        self.pending_scrobble = None;
        self.scrobble_connected = true;
        self.scrobble_username = Some("ouvinte42".into());
        vec![ok(
            methods::SCROBBLE_COMPLETE,
            id,
            to_value(&self.scrobble_status()),
        )]
    }

    fn scrobble_logout(&mut self, id: u64) -> Vec<Message> {
        self.scrobble_connected = false;
        self.scrobble_username = None;
        self.pending_scrobble = None;
        vec![ok(methods::SCROBBLE_LOGOUT, id, json!({}))]
    }

    fn catalog_album_credits(&self, id: u64, params: Value) -> Vec<Message> {
        let Ok(params) = serde_json::from_value::<CatalogCreditsParams>(params) else {
            return vec![invalid_params(methods::CATALOG_ALBUM_CREDITS, id)];
        };
        if params.id.is_empty() {
            return vec![invalid_params(methods::CATALOG_ALBUM_CREDITS, id)];
        }
        if params.id != "2001" {
            return vec![error(
                methods::CATALOG_ALBUM_CREDITS,
                id,
                error_codes::NOT_FOUND,
                "entidade inexistente",
            )];
        }
        let credits = AlbumCredits {
            review: Some(AlbumReview {
                source: "TiVo".into(),
                text: "Review fictícia para testes do contrato.".into(),
            }),
            roles: vec![
                CreditRole {
                    role: "Producer".into(),
                    contributors: vec![CreditContributor {
                        name: "Produtor Um".into(),
                        artist_id: Some("1001".into()),
                    }],
                },
                CreditRole {
                    role: "MixingEngineer".into(),
                    contributors: vec![CreditContributor {
                        name: "Mixer Dois".into(),
                        artist_id: None,
                    }],
                },
            ],
            tracks: vec![
                TrackCredits {
                    track_id: 3001,
                    roles: vec![CreditRole {
                        role: "Composer".into(),
                        contributors: vec![CreditContributor {
                            name: "Compositor".into(),
                            artist_id: Some("1002".into()),
                        }],
                    }],
                },
                TrackCredits {
                    track_id: 3002,
                    roles: Vec::new(),
                },
            ],
        };
        vec![ok(methods::CATALOG_ALBUM_CREDITS, id, to_value(&credits))]
    }

    fn catalog_more(&self, id: u64, params: Value) -> Vec<Message> {
        let Ok(params) = serde_json::from_value::<CatalogMoreParams>(params) else {
            return vec![invalid_params(methods::CATALOG_MORE, id)];
        };
        if params.cursor.is_empty()
            || params.cursor.len() > catalog_limits::MAX_CURSOR_LEN
            || !valid_limit(params.limit)
        {
            return vec![invalid_params(methods::CATALOG_MORE, id)];
        }
        match catalog::more(self.logged_in, &params.cursor) {
            Some(page) => vec![ok(methods::CATALOG_MORE, id, to_value(&page))],
            None => vec![error(
                methods::CATALOG_MORE,
                id,
                error_codes::INVALID_REQUEST,
                "cursor inválido",
            )],
        }
    }

    fn auth_event(
        &mut self,
        state: &str,
        login_id: Option<String>,
        reason: Option<String>,
        auth: Option<AuthState>,
    ) -> Message {
        let changed = AuthChanged {
            state: state.to_owned(),
            login_id,
            reason,
            auth,
        };
        self.event(events::AUTH_CHANGED, to_value(&changed))
    }

    fn play(&mut self, id: u64, params: Value) -> Vec<Message> {
        let scope = parse_scope(&params);
        if let Some(scope) = scope.as_ref() {
            if !scope.is_valid() {
                return vec![error(
                    methods::PLAY,
                    id,
                    error_codes::INVALID_REQUEST,
                    "scope inválido",
                )];
            }
        }
        let mut tracks = parse_tracks(&params);
        if tracks.as_ref().is_some_and(Vec::is_empty) {
            tracks = None;
        }
        let tracks = match (tracks, scope.clone()) {
            (Some(tracks), _) => tracks,
            (None, Some(scope)) => match self.scoped_queue(methods::PLAY, id, &scope) {
                Ok((tracks, _)) => tracks,
                Err(message) => return vec![*message],
            },
            (None, None) => {
                return vec![error(
                    methods::PLAY,
                    id,
                    error_codes::INVALID_REQUEST,
                    "tracks inválido",
                )];
            }
        };
        if tracks.is_empty() {
            return vec![error(
                methods::PLAY,
                id,
                error_codes::INVALID_REQUEST,
                "fila vazia",
            )];
        }
        let index = params
            .get("index")
            .and_then(Value::as_u64)
            .map(|value| value as usize)
            .unwrap_or(0);
        if index >= tracks.len() {
            return vec![error(
                methods::PLAY,
                id,
                error_codes::INVALID_REQUEST,
                "index fora da fila",
            )];
        }
        self.queue = tracks;
        self.original = self.queue.clone();
        self.index = index;
        self.seed = None;
        self.source = parse_source(&params).or_else(|| {
            scope
                .as_ref()
                .and_then(|scope| self.scoped_queue(methods::PLAY, id, scope).ok())
                .map(|(_, source)| source)
        });
        self.scope = scope;
        self.status.status = playback_states::PLAYING.into();
        self.status.track_id = self.queue.get(index).copied();
        self.status.index = index;
        self.status.position_ms = 0;
        self.status.source = self.source.clone();
        self.transition(methods::PLAY, id)
    }

    fn mute_set(&mut self, id: u64, params: Value) -> Vec<Message> {
        let Some(muted) = params.get("muted").and_then(Value::as_bool) else {
            return vec![invalid_params(methods::MUTE_SET, id)];
        };
        self.status.muted = Some(muted);
        let mut snapshot = self.status.clone();
        snapshot.seq = Some(self.last_seq);
        let response = ok(methods::MUTE_SET, id, to_value(&snapshot));
        let state = PlaybackState {
            status: self.status.status.clone(),
            buffering: None,
            position_ms: None,
            duration_ms: None,
            repeat: None,
            source: self.source.clone(),
            volume: None,
            muted: Some(muted),
        };
        let event = self.event(events::PLAYBACK_STATE, to_value(&state));
        vec![response, event]
    }

    fn quality_set(&mut self, id: u64, params: Value) -> Vec<Message> {
        let Some(value) = params.get("quality").and_then(Value::as_str) else {
            return vec![error(
                methods::QUALITY_SET,
                id,
                error_codes::INVALID_REQUEST,
                "quality ausente",
            )];
        };
        let Some(quality) = Quality::parse(value) else {
            return vec![error(
                methods::QUALITY_SET,
                id,
                error_codes::INVALID_REQUEST,
                "quality inválida",
            )];
        };
        let tier = match quality {
            Quality::Low | Quality::High => quality_tiers::LOSSY,
            Quality::Lossless => quality_tiers::LOSSLESS,
            Quality::HiResLossless => quality_tiers::HI_RES,
            Quality::Unknown(_) => {
                return vec![error(
                    methods::QUALITY_SET,
                    id,
                    error_codes::INVALID_REQUEST,
                    "quality inválida",
                )];
            }
        };
        self.status.quality_tier = Some(tier.to_string());
        let response = ok(methods::QUALITY_SET, id, json!({}));
        let Some(track_id) = self.status.track_id else {
            return vec![response];
        };
        let started = TrackStarted {
            track_id,
            index: self.index,
            format: self.status.format,
            bit_perfect: self.status.bit_perfect,
            device: self.status.device.clone(),
            device_id: self.status.device_id.clone(),
            mode: self.status.mode.clone(),
            quality_tier: self.status.quality_tier.clone(),
            quality_label: self.status.quality_label.clone(),
            title: None,
            artist: None,
            album: None,
            image_id: None,
            duration_ms: None,
            output: self.status.output.clone(),
            converted: self.status.converted,
            fallback: self.status.fallback.clone(),
            saved: self.track_saved(track_id),
        };
        let event = self.event(events::TRACK_STARTED, to_value(&started));
        vec![response, event]
    }

    fn queue_set(&mut self, method: &str, id: u64, params: Value) -> Vec<Message> {
        let Some(tracks) = parse_tracks(&params) else {
            return vec![error(
                method,
                id,
                error_codes::INVALID_REQUEST,
                "tracks inválido",
            )];
        };
        let Some(index) = params.get("index").and_then(Value::as_u64) else {
            return vec![error(
                method,
                id,
                error_codes::INVALID_REQUEST,
                "index inválido",
            )];
        };
        if index as usize > tracks.len() {
            return vec![error(
                method,
                id,
                error_codes::INVALID_REQUEST,
                "index fora da fila",
            )];
        }
        self.queue = tracks;
        self.original = self.queue.clone();
        self.index = index as usize;
        self.seed = None;
        self.source = parse_source(&params);
        self.scope = None;
        self.status.index = self.index;
        self.status.track_id = self.queue.get(self.index).copied();
        self.status.source = self.source.clone();
        vec![ok(method, id, json!({}))]
    }

    fn queue_shuffle(&mut self, method: &str, id: u64, params: Value) -> Vec<Message> {
        let parsed: QueueShuffleParams = match serde_json::from_value(params) {
            Ok(parsed) => parsed,
            Err(_) => {
                return vec![error(
                    method,
                    id,
                    error_codes::INVALID_REQUEST,
                    "params inválidos",
                )];
            }
        };
        let Some(scope) = parsed.scope.clone() else {
            return self.queue_shuffle_plain(method, id, parsed.seed, parsed.pivot);
        };
        if !scope.is_valid() {
            return vec![error(
                method,
                id,
                error_codes::INVALID_REQUEST,
                "scope inválido",
            )];
        }
        let order_seed = parsed.seed.or(scope.seed);
        self.queue_shuffle_scoped(method, id, order_seed, &scope)
    }

    fn queue_shuffle_plain(
        &mut self,
        method: &str,
        id: u64,
        seed: Option<u32>,
        pivot: Option<Option<i64>>,
    ) -> Vec<Message> {
        let seed = seed.unwrap_or_else(|| {
            let seed = self.next_seed;
            self.next_seed = self.next_seed.wrapping_add(1);
            seed
        });
        if self.seed.is_none() {
            self.original = self.queue.clone();
        }
        let base = self.original.clone();
        let tracks = if pivot == Some(None) {
            let mut all = base.clone();
            if !all.is_empty() {
                let offset = seed as usize % all.len();
                all.rotate_left(offset);
            }
            all
        } else {
            let pivot_index = pivot
                .flatten()
                .and_then(|pivot| base.iter().position(|track| *track == pivot))
                .unwrap_or(0);
            let mut head = Vec::new();
            let mut rest = Vec::new();
            for (index, track) in base.iter().enumerate() {
                if index == pivot_index {
                    head.push(*track);
                } else {
                    rest.push(*track);
                }
            }
            if !rest.is_empty() {
                let offset = seed as usize % rest.len();
                rest.rotate_left(offset);
            }
            head.extend(rest);
            head
        };
        self.queue = tracks;
        self.original = base;
        self.index = 0;
        self.seed = Some(seed);
        self.scope = None;
        self.status.index = 0;
        self.status.track_id = self.queue.first().copied();
        let result = QueueShuffleResult {
            tracks: self.queue.clone(),
            index: 0,
            seed,
            shuffled: true,
            source: self.source.clone(),
        };
        vec![ok(method, id, to_value(&result))]
    }

    fn queue_shuffle_scoped(
        &mut self,
        method: &str,
        id: u64,
        seed: Option<u32>,
        scope: &QueueShuffleScope,
    ) -> Vec<Message> {
        let kind = scope.kind.as_str();
        if kind == queue_scope_kinds::PLAYLISTS && !self.logged_in {
            return vec![error(
                method,
                id,
                error_codes::UNAUTHORIZED,
                "sessão necessária",
            )];
        }
        let (tracks, source) = match self.scoped_queue(method, id, scope) {
            Ok(scoped) => scoped,
            Err(message) => return vec![*message],
        };
        let seed = seed.unwrap_or_else(|| {
            let seed = self.next_seed;
            self.next_seed = self.next_seed.wrapping_add(1);
            seed
        });
        self.queue = tracks;
        self.original = self.queue.clone();
        self.index = 0;
        self.seed = Some(seed);
        self.source = Some(source.clone());
        self.scope = Some(scope.clone());
        self.status.index = 0;
        self.status.track_id = self.queue.first().copied();
        self.status.source = self.source.clone();
        let result = QueueShuffleResult {
            tracks: self.queue.clone(),
            index: 0,
            seed,
            shuffled: true,
            source: Some(source),
        };
        vec![ok(method, id, to_value(&result))]
    }

    fn queue_unshuffle(&mut self, method: &str, id: u64) -> Vec<Message> {
        self.queue = self.original.clone();
        self.index = 0;
        self.seed = None;
        self.status.index = 0;
        self.status.track_id = self.queue.first().copied();
        let result = QueueUnshuffleResult {
            tracks: self.queue.clone(),
            index: 0,
            seed: None,
            shuffled: false,
            source: self.source.clone(),
        };
        vec![ok(method, id, to_value(&result))]
    }

    fn repeat_set(&mut self, method: &str, id: u64, params: Value) -> Vec<Message> {
        let Ok(params) = serde_json::from_value::<RepeatSetParams>(params) else {
            return vec![invalid_params(method, id)];
        };
        if !params.is_known_mode() {
            return vec![error(
                method,
                id,
                error_codes::INVALID_REQUEST,
                "mode inválido",
            )];
        }
        self.status.repeat = params.mode;
        let response = ok(method, id, json!({}));
        let state = PlaybackState {
            status: self.status.status.clone(),
            buffering: None,
            position_ms: None,
            duration_ms: None,
            repeat: Some(self.status.repeat.clone()),
            source: self.source.clone(),
            volume: None,
            muted: self.status.muted,
        };
        let event = self.event(events::PLAYBACK_STATE, to_value(&state));
        vec![response, event]
    }

    fn transition(&mut self, method: &str, id: u64) -> Vec<Message> {
        let response = ok(method, id, json!({}));
        let state = PlaybackState {
            status: self.status.status.clone(),
            buffering: None,
            position_ms: None,
            duration_ms: None,
            repeat: None,
            source: self.source.clone(),
            volume: None,
            muted: self.status.muted,
        };
        let event = self.event(events::PLAYBACK_STATE, to_value(&state));
        vec![response, event]
    }

    fn event(&mut self, method: &str, params: Value) -> Message {
        let seq = self.next_seq;
        self.next_seq += 1;
        self.last_seq = seq;
        Message::Event(Event::with_seq(seq, method, params))
    }

    fn queue_value(&self) -> Value {
        let snapshot = QueueSnapshot {
            tracks: self.queue.clone(),
            index: self.index,
            seed: self.seed,
            shuffled: Some(self.seed.is_some()),
            source: self.source.clone(),
            scope: self.scope.clone(),
        };
        to_value(&snapshot)
    }

    fn scoped_queue(
        &self,
        method: &str,
        id: u64,
        scope: &QueueShuffleScope,
    ) -> Result<(Vec<i64>, QueueSource), Box<Message>> {
        let failure = |code: &str, message: &str| error(method, id, code, message);
        let Some((tracks, source)) = catalog::scoped_tracks(scope.kind.as_str()) else {
            return Err(Box::new(failure(
                error_codes::NOT_FOUND,
                "item do escopo inexistente",
            )));
        };
        if let Some(container) = scope.container {
            let wanted = container.to_string();
            let matches = match source.item_id.as_deref() {
                Some(id) => id == wanted,
                None => false,
            };
            if !matches {
                return Err(Box::new(failure(
                    error_codes::NOT_FOUND,
                    "item do escopo inexistente",
                )));
            }
        }
        Ok((tracks, source))
    }
}

fn fixture_profile() -> UserProfile {
    UserProfile {
        username: Some("ouvinte42".to_owned()),
        first_name: Some("Ouvinte".to_owned()),
        last_name: Some("Silva".to_owned()),
        display_name: Some("Ouvinte Silva".to_owned()),
        email: Some("ouvinte42@example.invalid".to_owned()),
        email_verified: Some(true),
        artist_id: Some("artist-0007".to_owned()),
    }
}

fn history_entries() -> Vec<HistoryEntry> {
    vec![
        HistoryEntry {
            play_id: 42,
            track_id: 3001,
            title: Some("Faixa Um".into()),
            artist: Some("Artista Alfa".into()),
            album: Some("Álbum Um".into()),
            album_id: Some("2001".into()),
            image_id: Some("alb/2001".into()),
            duration_ms: Some(215_000),
            played_at: 1_760_000_000_000,
        },
        HistoryEntry {
            play_id: 41,
            track_id: 3009,
            title: Some("Faixa Avulsa".into()),
            artist: Some("Artista Gama".into()),
            album: None,
            album_id: None,
            image_id: None,
            duration_ms: None,
            played_at: 1_759_990_000_000,
        },
    ]
}

fn history_cursor(entry: &HistoryEntry) -> String {
    format!("{}:{}", entry.played_at, entry.play_id)
}

fn parse_history_cursor(cursor: &str) -> Option<(u64, u64)> {
    let (played_at, play_id) = cursor.split_once(':')?;
    Some((played_at.parse().ok()?, play_id.parse().ok()?))
}

fn library_history(id: u64, params: Value) -> Vec<Message> {
    let params = if params.is_null() {
        LibraryHistoryParams::default()
    } else {
        match serde_json::from_value::<LibraryHistoryParams>(params) {
            Ok(params) => params,
            Err(_) => return vec![invalid_params(methods::LIBRARY_HISTORY, id)],
        }
    };
    if !params.is_valid() {
        return vec![invalid_params(methods::LIBRARY_HISTORY, id)];
    }
    let before = match params.cursor.as_deref().map(parse_history_cursor) {
        Some(Some(position)) => Some(position),
        Some(None) => {
            return vec![error(
                methods::LIBRARY_HISTORY,
                id,
                error_codes::INVALID_REQUEST,
                "cursor inválido",
            )]
        }
        None => None,
    };
    let mut remaining: Vec<HistoryEntry> = history_entries()
        .into_iter()
        .filter(|entry| before.map_or(true, |position| (entry.played_at, entry.play_id) < position))
        .collect();
    let limit = params.limit() as usize;
    let next_cursor = (remaining.len() > limit).then(|| history_cursor(&remaining[limit - 1]));
    remaining.truncate(limit);
    vec![ok(
        methods::LIBRARY_HISTORY,
        id,
        to_value(&LibraryHistoryResult {
            items: remaining,
            next_cursor,
        }),
    )]
}

fn recent_album_entries() -> Vec<RecentAlbumEntry> {
    let mut tracks_only = CatalogItem::new(crate::item_types::ALBUM, "2002", "Álbum Dois");
    tracks_only.subtitle = Some("Artista Beta".into());
    tracks_only.image_id = Some("alb/2002".into());
    tracks_only.artist_id = Some("102".into());
    tracks_only.saved = Some(false);
    let mut liked = CatalogItem::new(crate::item_types::TRACK, "3005", "Faixa Cinco");
    liked.subtitle = Some("Artista Beta".into());
    liked.image_id = Some("alb/2002".into());
    liked.duration_ms = Some(198_000);
    liked.track_number = Some(5);
    liked.volume_number = Some(1);
    liked.artist_id = Some("102".into());
    liked.album_id = Some("2002".into());
    liked.saved = Some(true);
    let mut saved = CatalogItem::new(crate::item_types::ALBUM, "2001", "Álbum Um");
    saved.subtitle = Some("Artista Alfa".into());
    saved.image_id = Some("alb/2001".into());
    saved.artist_id = Some("101".into());
    saved.release_date = Some("2024-05-10".into());
    saved.item_count = Some(12);
    saved.saved = Some(true);
    vec![
        RecentAlbumEntry {
            album: tracks_only,
            album_saved: false,
            added_at: 1_760_000_000_000,
            tracks: vec![liked],
        },
        RecentAlbumEntry {
            album: saved,
            album_saved: true,
            added_at: 1_759_900_000_000,
            tracks: Vec::new(),
        },
    ]
}

fn library_recent_albums(id: u64, params: Value) -> Vec<Message> {
    let params = if params.is_null() {
        LibraryRecentAlbumsParams::default()
    } else {
        match serde_json::from_value::<LibraryRecentAlbumsParams>(params) {
            Ok(params) => params,
            Err(_) => return vec![invalid_params(methods::LIBRARY_RECENT_ALBUMS, id)],
        }
    };
    if !params.is_valid() {
        return vec![invalid_params(methods::LIBRARY_RECENT_ALBUMS, id)];
    }
    let entries = recent_album_entries();
    let total = entries.len() as u64;
    let items = entries
        .into_iter()
        .skip(params.offset() as usize)
        .take(params.limit() as usize)
        .collect();
    vec![ok(
        methods::LIBRARY_RECENT_ALBUMS,
        id,
        to_value(&LibraryRecentAlbumsResult { items, total }),
    )]
}

fn recent_key(kind: &str, item_id: &str) -> String {
    format!("{kind}:{item_id}")
}

fn parse_source(params: &Value) -> Option<QueueSource> {
    params
        .get("source")
        .and_then(|value| serde_json::from_value::<QueueSource>(value.clone()).ok())
}

fn parse_scope(params: &Value) -> Option<QueueShuffleScope> {
    params
        .get("scope")
        .and_then(|value| serde_json::from_value::<QueueShuffleScope>(value.clone()).ok())
}

fn parse_tracks(params: &Value) -> Option<Vec<i64>> {
    params
        .get("tracks")?
        .as_array()?
        .iter()
        .map(Value::as_i64)
        .collect()
}

const FIXTURE_PIXEL_PNG: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";

const FIXTURE_MP4_HEADER: &str = "AAAAGGZ0eXBpc29tAAAAAGlzb21tcDQx";

fn image_get(id: u64, params: Value) -> Vec<Message> {
    let Ok(params) = serde_json::from_value::<ImageGetParams>(params) else {
        return vec![invalid_params(methods::IMAGE_GET, id)];
    };
    let known =
        image_limits::is_ticket(&params.image_id) || image_limits::is_template_id(&params.image_id);
    if !known || params.size.is_some_and(|size| !image_limits::is_size(size)) {
        return vec![invalid_params(methods::IMAGE_GET, id)];
    }
    vec![ok(
        methods::IMAGE_GET,
        id,
        to_value(&ImageGetResult {
            mime: "image/png".into(),
            data_base64: FIXTURE_PIXEL_PNG.into(),
        }),
    )]
}

fn video_get(id: u64, params: Value) -> Vec<Message> {
    let Ok(params) = serde_json::from_value::<VideoGetParams>(params) else {
        return vec![invalid_params(methods::VIDEO_GET, id)];
    };
    if !video_limits::is_video_id(&params.video_id) {
        return vec![invalid_params(methods::VIDEO_GET, id)];
    }
    vec![ok(
        methods::VIDEO_GET,
        id,
        to_value(&VideoGetResult {
            mime: "video/mp4".into(),
            data_base64: FIXTURE_MP4_HEADER.into(),
        }),
    )]
}

fn unsupported(method: &str, id: u64) -> Message {
    error(
        method,
        id,
        error_codes::UNSUPPORTED_METHOD,
        "método não suportado",
    )
}

fn ok(method: &str, id: u64, result: Value) -> Message {
    Message::Response(Response::ok_for(method, id, result))
}

fn error(method: &str, id: u64, code: &str, message: &str) -> Message {
    Message::Response(Response::error_for(
        method,
        id,
        ProtocolError::new(code, message),
    ))
}

fn invalid_params(method: &str, id: u64) -> Message {
    error(method, id, error_codes::INVALID_REQUEST, "params inválido")
}

fn session_required(method: &str, id: u64) -> Message {
    Message::Response(Response::error_for(
        method,
        id,
        ProtocolError::new(error_codes::UNAUTHORIZED, "sessão necessária").retryable(),
    ))
}

fn valid_limit(limit: Option<u32>) -> bool {
    match limit {
        None => true,
        Some(limit) => (catalog_limits::MIN..=catalog_limits::MAX).contains(&limit),
    }
}

fn to_value<T: serde::Serialize>(value: &T) -> Value {
    serde_json::to_value(value).unwrap_or(Value::Null)
}
