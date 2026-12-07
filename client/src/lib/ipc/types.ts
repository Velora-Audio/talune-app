export interface QualityOption {
  id: string;
  tier: string;
}

export interface ClientInfo {
  version: string;
  plataforma: string;
  material: string | null;
  trace: boolean;
  qualities?: QualityOption[];
  repeatModes?: string[];
}

export interface AuthStatus {
  signedIn: boolean;
  displayName: string | null;
}

export interface AuthChallenge {
  loginId: string;
  flow: string;
  userCode: string;
  verificationUri: string;
  verificationUriComplete: string | null;
  expiresIn: number;
  interval: number;
}

export interface AuthLoginParams {
  flow?: string;
}

export interface AuthCompleteParams {
  loginId: string;
  callbackUrl: string;
}

export interface AuthEmbutidoParams {
  loginId: string;
  verificationUri: string;
  expiresIn: number;
}

export interface TrackSummary {
  trackId: string;
  title: string;
  artistName: string;
  durationMs: number;
  imageId?: string | null;
  quality?: string | null;
  qualityTier?: string | null;
  explicit?: boolean | null;
  artistId?: string | null;
  albumId?: string | null;
}

export interface CatalogResults {
  tracks: TrackSummary[];
  albums?: CatalogDetailItem[];
  artists?: CatalogDetailItem[];
  playlists?: CatalogDetailItem[];
  top?: CatalogDetailItem | null;
  images?: CatalogImageTemplate | null;
  totalTracks?: number;
  totalAlbums?: number;
  totalArtists?: number;
  totalPlaylists?: number;
}

export type SearchScope = 'catalog' | 'library';

export interface CatalogSuggestion {
  kind: string;
  id: string;
  title: string;
  subtitle: string;
}

export interface DownloadsRemoveResult {
  trackId: number;
  removed: boolean;
}

export interface CacheTamanho {
  bytes: number;
  arquivos: number;
}

export interface CacheLimparResultado {
  removed: number;
}

export interface CachePodarResultado {
  removed: number;
  freedBytes: number;
}

export interface CatalogArtistBio {
  source: string;
  text: string;
}

export interface VideoResultado {
  mime: string;
  dataBase64: string;
}

export type CatalogItemType = 'artist' | 'album' | 'playlist' | 'track' | 'video';

export interface CatalogImageTemplate {
  url: string;
  sizes: number[];
}

export interface CatalogHomeItem {
  type: CatalogItemType;
  id: string;
  title: string;
  subtitle: string | null;
  imageId: string | null;
  quality: string | null;
  qualityTier?: string | null;
  artistId?: string | null;
  albumId?: string | null;
  explicit?: boolean | null;
}

export interface CatalogHomeSection {
  id: string;
  kind: string;
  title: string;
  subtitle: string | null;
  layout: string | null;
  items: CatalogHomeItem[];
  nextCursor: string | null;
  requiresSession: boolean;
}

export interface CatalogHomePage {
  sections: CatalogHomeSection[];
  audience: string | null;
  country: string | null;
  locale: string | null;
  images: CatalogImageTemplate | null;
}

export interface CatalogDetailItem {
  type: CatalogItemType;
  id: string;
  title: string;
  subtitle: string | null;
  imageId: string | null;
  quality: string | null;
  qualityTier?: string | null;
  durationMs: number | null;
  trackNumber: number | null;
  volumeNumber: number | null;
  releaseDate: string | null;
  itemCount: number | null;
  explicit: boolean | null;
  available: boolean | null;
  artistId: string | null;
  albumId: string | null;
  videoCoverId?: string | null;
  saved?: boolean | null;
  description: string | null;
}

export interface CatalogAlbumReview {
  source: string;
  text: string;
}

export interface CatalogCreditContributor {
  name: string;
  artistId: string | null;
}

export interface CatalogCreditRole {
  role: string;
  contributors: CatalogCreditContributor[];
}

export interface CatalogAlbumCredits {
  review: CatalogAlbumReview | null;
  roles: CatalogCreditRole[];
}

export interface CatalogDetailSection {
  id: string;
  kind: string;
  title: string;
  subtitle: string | null;
  layout: string | null;
  items: CatalogDetailItem[];
  nextCursor: string | null;
  total: number | null;
  requiresSession: boolean;
}

export interface CatalogDetailPage {
  item: CatalogDetailItem | null;
  sections: CatalogDetailSection[];
  audience: string | null;
  country: string | null;
  locale: string | null;
  images: CatalogImageTemplate | null;
}

export type FeedHome = 'for_you' | 'editorial' | 'uploads';

export interface CatalogHomeParams {
  feed?: FeedHome | null;
  limit?: number;
  country?: string | null;
  locale?: string | null;
}

export interface CatalogExploreParams {
  limit?: number;
  country?: string | null;
  locale?: string | null;
}

export interface LibraryResults {
  tracks: TrackSummary[];
}

export type LibraryKind = 'albums' | 'artists' | 'tracks' | 'playlists' | 'favorites';

export type LibrarySort = 'added' | 'alphabetical' | 'release' | 'artist';

export interface LibraryItem {
  type: CatalogItemType;
  id: string;
  title: string;
  subtitle: string | null;
  imageId: string | null;
  durationMs: number | null;
  explicit: boolean | null;
  quality: string | null;
  qualityTier: string | null;
  releaseDate: string | null;
  itemCount: number | null;
  trackNumber: number | null;
  volumeNumber: number | null;
  artistId: string | null;
  albumId: string | null;
  description?: string | null;
  videoCoverId?: string | null;
  saved?: boolean | null;
}

export type LibrarySaveKind = 'artist' | 'album' | 'playlist' | 'track' | 'video';

export interface LibrarySaveResult {
  kind: LibrarySaveKind;
  id: string;
  saved: boolean;
}

export interface LibraryPage {
  items: LibraryItem[];
  total: number;
}

export interface LibraryHistoryEntry {
  playId: number;
  trackId: string;
  title: string | null;
  artist: string | null;
  album: string | null;
  albumId: string | null;
  imageId: string | null;
  durationMs: number | null;
  playedAt: number;
}

export interface LibraryHistoryPage {
  items: LibraryHistoryEntry[];
  nextCursor?: string | null;
}

export interface LibraryHistoryParams {
  limit?: number;
  cursor?: string | null;
}

export interface LibraryRecentAlbumEntry {
  album: LibraryItem;
  albumSaved: boolean;
  addedAt: number;
  tracks?: LibraryItem[];
}

export interface LibraryRecentAlbumsPage {
  items: LibraryRecentAlbumEntry[];
  total: number;
}

export interface LibraryRecentAlbumsParams {
  limit?: number;
  offset?: number;
}

export interface CollectionMixesParams {
  limit?: number;
  cursor?: string | null;
}

export interface CollectionFeedEntry {
  occurredAt: string;
  seen: boolean;
  item: CatalogDetailItem;
}

export interface CollectionFeedPage {
  entries: CollectionFeedEntry[];
  unseenTotal: number;
  images: CatalogImageTemplate | null;
}

export interface ContaInfo {
  userId: number;
  displayName: string | null;
  email: string | null;
  country: string;
  subscriptionTier: string | null;
  subscriptionStatus: string | null;
  validUntil: string | null;
  highestQuality: string | null;
}

export interface LetraLinha {
  atMs: number | null;
  text: string;
}

export interface LetraPagina {
  trackId: number;
  text: string;
  lines: LetraLinha[];
  synced: boolean;
  instrumental: boolean;
  provider: string | null;
  rtl: boolean;
}

export interface PlaylistResultado {
  playlistId: string;
  etag: string;
}

export interface UploadLancamento {
  id: string;
  title: string;
  artistName: string;
  public: boolean;
  tracks: number;
}

export interface UploadsPagina {
  items: UploadLancamento[];
  next: string | null;
}

export interface AtividadeMes {
  month: string;
  kind: string;
}

export interface AtividadeArtistas {
  artists: CatalogDetailItem[];
  period: string;
}

export interface CollectionFeedParams {
  limit?: number;
}

export interface LibraryRecentEntry {
  kind: string;
  title: string;
  subtitle: string | null;
  itemType: string | null;
  itemId: string | null;
  imageId: string | null;
  playCount: number;
  lastPlayedAt: number;
}

export interface LibraryRecentDay {
  date: string;
  entries: LibraryRecentEntry[];
}

export interface LibraryStats {
  tracks: number;
  albums: number;
  artists: number;
  playlists: number;
  downloads: number;
  history: number;
}

export interface LibrarySync {
  tracks: number;
  albums: number;
  artists: number;
  playlists: number;
}

export interface LibraryQueryParams {
  kind: LibraryKind;
  limit?: number;
  offset?: number;
  sort?: LibrarySort;
}

export interface QueueSource {
  kind: string;
  title: string;
  itemType?: string | null;
  itemId?: string | null;
}

export interface QueueScope {
  kind: string;
  seed?: number | null;
  container?: number | null;
}

export interface OutputFallback {
  requestedMode: string;
  mode: string;
  code: string;
}

export interface QueueStatus {
  trackId: string;
  positionMs: number;
  durationMs: number;
  isPlaying: boolean;
  volume: number | null;
  volumeForced: boolean | null;
  muted: boolean | null;
  qualityRequested: string | null;
  volumeLocked: boolean | null;
  volumeLockReason: string | null;
  repeat: string | null;
  qualityLabel: string | null;
  qualityTier: string | null;
  mode: string | null;
  deviceId: string | null;
  fallback: OutputFallback | null;
  source: QueueSource | null;
  error: string | null;
  buffering: boolean | null;
  saved?: boolean | null;
}

export interface TrackRef {
  trackId: string;
  title: string | null;
  artist: string | null;
  album: string | null;
  artistId?: string | null;
  albumId?: string | null;
  artists?: { id: string; name: string }[];
  imageId: string | null;
  images: CatalogImageTemplate | null;
  durationMs?: number | null;
  qualities?: string[];
}

export type PlaybackQuality = 'LOW' | 'HIGH' | 'LOSSLESS' | 'HI_RES_LOSSLESS';

export interface QueueView {
  trackIds: string[];
  index: number;
  shuffled: boolean | null;
  source: QueueSource | null;
  sourceTitle: string | null;
  sourceKind: string | null;
  sourceItemType: string | null;
  sourceItemId: string | null;
}

export interface QueueChanged {
  length: number;
  index: number;
}

export interface CoverAnimated {
  animated: boolean;
}

export interface CrossfadeState {
  ms: number;
}

export type UpdaterFase =
  | 'ocioso'
  | 'verificando'
  | 'disponivel'
  | 'baixando'
  | 'pronto'
  | 'reiniciar'
  | 'erro'
  | 'atualizado';

export interface UpdaterEstado {
  fase: UpdaterFase;
  versao: string | null;
  notas: string | null;
  progresso: number | null;
  erro: string | null;
  automatico: boolean;
}

export interface UpdaterAutomatico {
  automatico: boolean;
}
export interface ScrobbleStatus {
  connected: boolean;
  username: string | null;
  pending: number | null;
  enabled: boolean | null;
}

export interface ScrobbleChallenge {
  loginId: string;
  expiresIn: number;
}

export interface ScrobbleEnabled {
  enabled: boolean;
}

export interface ExplicitAllow {
  allowed: boolean;
}

export interface JanelaFecharOculta {
  oculta: boolean;
}

export interface DeviceSummary {
  id: string;
  name: string;
  isDefault: boolean;
}

export interface EngineError {
  code: string;
  message: string;
  retryable: boolean;
}

export const QUEUE_STATUS_EVENT = 'talune://queue-status';
export const QUEUE_CHANGED_EVENT = 'talune://queue-changed';
export const LIBRARY_HISTORY_CHANGED_EVENT = 'talune://library-history-changed';
export const LIBRARY_RECENTS_CHANGED_EVENT = 'talune://library-recents-changed';
export const LINK_EVENT = 'talune://link';
export const READY_EVENT = 'talune://pronto';
export const ACCENT_EVENT = 'talune://accent';
export const UPDATER_STATUS_EVENT = 'talune://updater-status';
