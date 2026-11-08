export interface ClientInfo {
  version: string;
  plataforma: string;
  material: string | null;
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
}

export interface CatalogResults {
  tracks: TrackSummary[];
}

export type CatalogItemType = 'artist' | 'album' | 'playlist' | 'track';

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
  artistId?: string | null;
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
  durationMs: number | null;
  trackNumber: number | null;
  volumeNumber: number | null;
  releaseDate: string | null;
  itemCount: number | null;
  explicit: boolean | null;
  available: boolean | null;
  artistId: string | null;
  albumId: string | null;
}

export interface CatalogDetailSection {
  id: string;
  kind: string;
  title: string;
  subtitle: string | null;
  layout: string | null;
  items: CatalogDetailItem[];
  nextCursor: string | null;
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

export interface LibraryResults {
  tracks: TrackSummary[];
}

export interface QueueStatus {
  trackId: string;
  positionMs: number;
  durationMs: number;
  isPlaying: boolean;
  volume: number | null;
  volumeForced: boolean | null;
  repeat: string | null;
  qualityLabel: string | null;
  qualityTier: string | null;
  sourceTitle: string | null;
  error: string | null;
  buffering: boolean | null;
}

export interface TrackRef {
  trackId: string;
}

export interface QueueView {
  trackIds: string[];
  index: number;
  shuffled: boolean | null;
  sourceTitle: string | null;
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
export const LINK_EVENT = 'talune://link';
export const READY_EVENT = 'talune://pronto';
