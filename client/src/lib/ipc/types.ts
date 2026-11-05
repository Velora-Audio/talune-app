export interface ClientInfo {
  version: string;
}

export interface AuthStatus {
  signedIn: boolean;
  displayName: string | null;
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

export interface LibraryResults {
  tracks: TrackSummary[];
}

export interface QueueStatus {
  trackId: string;
  positionMs: number;
  durationMs: number;
  isPlaying: boolean;
}

export interface EngineError {
  code: string;
  message: string;
  retryable: boolean;
}

export const QUEUE_STATUS_EVENT = 'talune://queue-status';
