import fs from 'fs';
import path from 'path';
import { fileURLToPath } from 'url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const rootDir = path.resolve(__dirname, '..');
const pcDist = path.join(rootDir, 'dist/pc');

fs.mkdirSync(pcDist, { recursive: true });
fs.copyFileSync(path.join(rootDir, 'desktop/package.json'), path.join(pcDist, 'package.json'));
fs.copyFileSync(path.join(rootDir, 'desktop/main.cjs'), path.join(pcDist, 'main.cjs'));
fs.copyFileSync(path.join(rootDir, 'desktop/icon.png'), path.join(pcDist, 'icon.png'));

const linuxLauncher = `#!/usr/bin/env bash
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "\${BASH_SOURCE[0]}")" && pwd)"
SERVER_BIN="\${SCRIPT_DIR}/../backend/tutienpixel-server"
SERVER_URL="\${TUTIEN_SERVER_URL:-http://127.0.0.1:3001/?choi}"
if [ -z "\${TUTIEN_SERVER_URL:-}" ] && [ -x "\$SERVER_BIN" ]; then
  if ! command -v curl >/dev/null 2>&1; then
    echo "Local server startup requires curl. Install curl or set TUTIEN_SERVER_URL to an already running server." >&2
    exit 1
  fi
  if ! curl -fsS --max-time 2 "http://127.0.0.1:3001/health" >/dev/null 2>&1; then
    GAME_BASE_DIR="$(cd "\${SCRIPT_DIR}/.." && pwd)" "\$SERVER_BIN" &
    SERVER_PID=$!
    READY=0
    for ((ATTEMPT=0; ATTEMPT<30; ATTEMPT++)); do
      if curl -fsS --max-time 2 "http://127.0.0.1:3001/health" >/dev/null 2>&1; then
        READY=1
        break
      fi
      if ! kill -0 "\$SERVER_PID" 2>/dev/null; then
        echo "Game server exited before becoming ready. Check GAME_BASE_DIR/data and the server log." >&2
        exit 1
      fi
      sleep 1
    done
    if [ "\$READY" != 1 ]; then
      echo "Game server did not become ready within 30 attempts." >&2
      kill "\$SERVER_PID" 2>/dev/null || true
      exit 1
    fi
  fi
fi
if command -v google-chrome >/dev/null 2>&1; then
  google-chrome --app="\$SERVER_URL" --window-size=1370,770
elif command -v chromium >/dev/null 2>&1; then
  chromium --app="\$SERVER_URL" --window-size=1370,770
else
  xdg-open "\$SERVER_URL"
fi
`;
fs.writeFileSync(path.join(pcDist, 'launch-pc-linux.sh'), linuxLauncher, { mode: 0o755 });

const winLauncher = `@echo off
rem Browser launcher: run the server separately or set TUTIEN_SERVER_URL.
if not defined TUTIEN_SERVER_URL set "TUTIEN_SERVER_URL=http://127.0.0.1:3001/?choi"
echo Opening %TUTIEN_SERVER_URL% - the game server must already be running.
start "" "%TUTIEN_SERVER_URL%"
`;
fs.writeFileSync(path.join(pcDist, 'launch-pc-windows.bat'), winLauncher);

console.log('[Build PC] Packaged PC Desktop target at:', pcDist);
