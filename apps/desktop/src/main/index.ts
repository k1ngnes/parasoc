import {
  app,
  BrowserWindow,
  screen,
  type BrowserWindowConstructorOptions,
  type Rectangle
} from 'electron'
import { join } from 'node:path'

type Overlay = 'voice' | 'chat'

function createSecureWindow(
  options: Omit<BrowserWindowConstructorOptions, 'webPreferences'>
): BrowserWindow {
  const window = new BrowserWindow({
    ...options,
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

  return window
}

async function loadRenderer(window: BrowserWindow, overlay?: Overlay): Promise<void> {
  const devServerUrl = process.env.ELECTRON_RENDERER_URL
  if (!app.isPackaged && devServerUrl) {
    const url = new URL(devServerUrl)
    if (overlay) url.searchParams.set('overlay', overlay)
    return window.loadURL(url.href)
  }

  const rendererPath = join(__dirname, '../renderer/index.html')
  return window.loadFile(rendererPath, overlay ? { query: { overlay } } : undefined)
}

function createOverlayWindow(overlay: Overlay, bounds: Rectangle): BrowserWindow {
  const window = createSecureWindow({
    ...bounds,
    frame: false,
    transparent: true,
    show: false,
    alwaysOnTop: true,
    focusable: false,
    skipTaskbar: true,
    resizable: false
  })

  window.setIgnoreMouseEvents(true)
  void loadRenderer(window, overlay)
    .then(() => {
      if (!window.isDestroyed()) window.showInactive()
    })
    .catch((error: unknown) => {
      if (window.isDestroyed()) return

      console.error(`Failed to load the Parasoc ${overlay} overlay`, error)
      window.destroy()
    })

  return window
}

function createWindows(): void {
  const window = createSecureWindow({
    width: 900,
    height: 600,
    autoHideMenuBar: true
  })

  const workArea = screen.getPrimaryDisplay().workArea
  const horizontalInset = Math.min(20, Math.floor(workArea.width / 4))
  const verticalInset = Math.min(20, Math.floor(workArea.height / 4))
  const width = Math.min(260, workArea.width - 2 * horizontalInset)
  const height = Math.min(64, Math.floor((workArea.height - 3 * verticalInset) / 2))
  const x = workArea.x + workArea.width - horizontalInset - width
  const y = workArea.y + verticalInset
  const overlays = [
    createOverlayWindow('voice', { x, y, width, height }),
    createOverlayWindow('chat', { x, y: y + height + verticalInset, width, height })
  ]

  let closing = false
  window.on('close', () => {
    closing = true
  })

  window.on('closed', () => {
    for (const overlay of overlays) {
      if (!overlay.isDestroyed()) overlay.destroy()
    }
  })

  void loadRenderer(window).catch((error: unknown) => {
    if (closing || window.isDestroyed()) return

    console.error('Failed to load the Parasoc window', error)
    app.exit(1)
  })
}

void app.whenReady().then(() => {
  createWindows()

  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindows()
  })
})

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit()
})
