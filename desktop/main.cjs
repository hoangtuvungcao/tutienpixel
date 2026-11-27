// Tu Tiên Pixel — vỏ Desktop: mở máy chủ game (đổi bằng biến môi trường TUTIEN_SERVER_URL).
const { app, BrowserWindow, shell } = require('electron');
const path = require('path');

function createGameWindow() {
  const serverUrl = new URL(process.env.TUTIEN_SERVER_URL || 'http://127.0.0.1:3001/?choi');
  if (!['http:', 'https:'].includes(serverUrl.protocol) || serverUrl.username || serverUrl.password) {
    throw new Error('TUTIEN_SERVER_URL must be an HTTP(S) game server URL without credentials.');
  }
  const mainWindow = new BrowserWindow({
    width: 1370,
    height: 770,
    minWidth: 960,
    minHeight: 540,
    title: 'Tu Tiên Pixel Online',
    backgroundColor: '#171310',
    icon: path.join(__dirname, 'icon.png'),
    autoHideMenuBar: true,
    webPreferences: {
      nodeIntegration: false,
      contextIsolation: true,
      sandbox: true,
      webviewTag: false
    }
  });

  const openExternalLink = (value) => {
    try {
      const url = new URL(value);
      if (['https:', 'http:'].includes(url.protocol) && !url.username && !url.password) {
        void shell.openExternal(url.href).catch(() => {});
      }
    } catch {}
  };
  mainWindow.webContents.setWindowOpenHandler(({ url }) => {
    openExternalLink(url);
    return { action: 'deny' };
  });
  const guardNavigation = (event, value) => {
    try {
      const target = new URL(value);
      if (['http:', 'https:'].includes(target.protocol) && target.origin === serverUrl.origin && !target.username && !target.password) return;
    } catch {}
    event.preventDefault();
  };
  mainWindow.webContents.on('will-navigate', guardNavigation);
  mainWindow.webContents.on('will-redirect', guardNavigation);
  mainWindow.webContents.on('will-attach-webview', (event) => event.preventDefault());
  mainWindow.webContents.session.setPermissionRequestHandler((_contents, _permission, callback) => callback(false));
  mainWindow.webContents.session.setPermissionCheckHandler(() => false);
  mainWindow.loadURL(serverUrl.href);
}

app.whenReady().then(() => {
  createGameWindow();
  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) {
      createGameWindow();
    }
  });
});

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') {
    app.quit();
  }
});
