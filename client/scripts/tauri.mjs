import { spawnSync } from 'node:child_process';

if (process.platform === 'win32' && !process.env.CARGO_TARGET_DIR) {
  process.env.CARGO_TARGET_DIR = 'C:/tleng/tauri-dev';
}

const result = spawnSync('tauri', process.argv.slice(2), {
  stdio: 'inherit',
  shell: true,
  env: process.env,
});
process.exit(result.status ?? 1);
