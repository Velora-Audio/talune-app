import { invoke } from '@tauri-apps/api/core';
import type { ClientInfo } from './types';

export function clientInfo(): Promise<ClientInfo> {
  return invoke<ClientInfo>('client_info');
}
