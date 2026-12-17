import { app, BrowserWindow } from 'electron'
import { join } from 'node:path'

function createWindow(): void {
  const window = new BrowserWindow({
    width: 900,
    height: 600,
    autoHideMenuBar: true,
    webPreferences: {
      preload: join(__dirname, '../preload/index.js'),
      nodeIntegration: false,
      contextIsolation: true,
      sandbox: true
    }
  })

  window.webContents.setWindowOpenHandler(() => ({ action: 'deny' }))
  window.webContents.on('will-navigate', (event) => {
    event.preventDefault()
  })

  const devServerUrl = process.env.ELECTRON_RENDERER_URL
  const loadPage = !app.isPackaged && devServerUrl
    ? window.loadURL(devServerUrl)
    : window.loadFile(join(__dirname, '../renderer/index.html'))

  void loadPage.catch((error: unknown) => {
    if (window.isDestroyed()) return

    console.error('Failed to load the Parasoc window', error)
    app.exit(1)
  })
}

void app.whenReady().then(() => {
  createWindow()

  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow()
  })
})

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit()
})
