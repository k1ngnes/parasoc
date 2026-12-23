import {
  app,
  BrowserWindow,
  globalShortcut,
  screen,
  type BrowserWindowConstructorOptions,
  type Rectangle,
} from "electron";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

type Overlay = "voice" | "chat";
type OverlayHandle = {
  window: BrowserWindow;
  ready: Promise<void>;
};

function createSecureWindow(
  options: Omit<BrowserWindowConstructorOptions, "webPreferences">,
): BrowserWindow {
  const window = new BrowserWindow({
    ...options,
    webPreferences: {
      preload: join(__dirname, "../preload/index.js"),
      nodeIntegration: false,
      contextIsolation: true,
      sandbox: true,
    },
  });

  window.webContents.setWindowOpenHandler(() => ({ action: "deny" }));
  window.webContents.on("will-navigate", (event) => {
    event.preventDefault();
  });

  return window;
}

async function loadRenderer(
  window: BrowserWindow,
  overlay?: Overlay,
): Promise<void> {
  const devServerUrl = process.env.ELECTRON_RENDERER_URL;
  const url =
    !app.isPackaged && devServerUrl
      ? new URL(devServerUrl)
      : pathToFileURL(join(__dirname, "../renderer/index.html"));

  if (overlay) url.searchParams.set("overlay", overlay);

  return window.loadURL(url.href);
}

function createOverlayWindow(
  overlay: Overlay,
  bounds: Rectangle,
): OverlayHandle {
  const window = createSecureWindow({
    ...bounds,
    frame: false,
    transparent: true,
    show: false,
    alwaysOnTop: true,
    focusable: false,
    skipTaskbar: true,
    resizable: false,
  });

  window.setIgnoreMouseEvents(true);
  const ready = loadRenderer(window, overlay)
    .then(() => {
      if (!window.isDestroyed()) window.showInactive();
    })
    .catch((error: unknown) => {
      if (window.isDestroyed()) return;

      console.error(`Failed to load the Parasoc ${overlay} overlay`, error);
      window.destroy();
    });

  return { window, ready };
}

function createOverlayWindows(workArea: Rectangle): OverlayHandle[] {
  const horizontalInset = Math.min(20, Math.floor(workArea.width / 4));
  const verticalInset = Math.min(20, Math.floor(workArea.height / 4));
  const width = Math.min(260, workArea.width - 2 * horizontalInset);
  // Fit two overlays and three vertical gaps in the work area.
  const height = Math.min(
    64,
    Math.floor((workArea.height - 3 * verticalInset) / 2),
  );
  const x = workArea.x + workArea.width - horizontalInset - width;
  const y = workArea.y + verticalInset;
  const bounds = { x, y, width, height };

  return [
    createOverlayWindow("voice", bounds),
    createOverlayWindow("chat", { ...bounds, y: y + height + verticalInset }),
  ];
}

function createWindows(): void {
  const mainWindow = createSecureWindow(screen.getPrimaryDisplay().workArea);

  const overlays = createOverlayWindows(screen.getPrimaryDisplay().workArea);
  let closing = false;
  mainWindow.on("close", () => {
    // Closing during startup can interrupt the renderer load.
    closing = true;
  });

  let overlaysVisible = true;
  const accelerator = "Control+Shift+F9";
  let registered = false;
  void Promise.all(overlays.map((overlay) => overlay.ready)).then(() => {
    if (closing || mainWindow.isDestroyed()) return;

    registered = globalShortcut.register(accelerator, toggleOverlays);

    if (!registered) {
      console.warn(`Could not register shortcut (${accelerator}).`);
    }
  });

  function toggleOverlays(): void {
    overlaysVisible = !overlaysVisible;

    for (const { window: overlay } of overlays) {
      if (overlay.isDestroyed()) continue;

      if (overlaysVisible) {
        overlay.showInactive();
      } else {
        overlay.hide();
      }
    }
  }

  mainWindow.on("closed", () => {
    for (const { window: overlay } of overlays) {
      if (!overlay.isDestroyed()) overlay.destroy();
    }
    if (registered) {
      globalShortcut.unregister(accelerator);
    }
  });

  void loadRenderer(mainWindow).catch((error: unknown) => {
    if (closing || mainWindow.isDestroyed()) return;

    console.error("Failed to load the Parasoc window", error);
    app.exit(1);
  });
}

void app.whenReady().then(() => {
  createWindows();

  app.on("activate", () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindows();
  });
});

app.on("window-all-closed", () => {
  if (process.platform !== "darwin") app.quit();
});
