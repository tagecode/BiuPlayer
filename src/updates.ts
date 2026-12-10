import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";

export interface UpdateInfo {
  version: string;
  notes: string;
}

export type DownloadProgress = (percent: number | null) => void;

// The plugin hands back an opaque handle whose download state lives in Rust,
// so the checked update has to survive between "check" and "install".
let pending: Update | null = null;

export function updaterAvailable(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export function progressPercent(downloaded: number, total: number): number | null {
  if (!Number.isFinite(total) || total <= 0) return null;
  const ratio = (downloaded / total) * 100;
  return Math.max(0, Math.min(100, Math.round(ratio)));
}

/** Ask the configured endpoint whether a newer signed release exists. */
export async function checkForUpdate(): Promise<UpdateInfo | null> {
  const update = await check();
  pending = update;
  if (!update) return null;
  return { version: update.version, notes: update.body ?? "" };
}

/**
 * Download the pending update and hand it to the platform installer.
 * On Windows the app exits during installation; elsewhere call restartApp().
 */
export async function installUpdate(onProgress: DownloadProgress): Promise<void> {
  const update = pending;
  if (!update) throw new Error("E_NO_PENDING_UPDATE");
  let downloaded = 0;
  let total = 0;
  await update.downloadAndInstall((event) => {
    switch (event.event) {
      case "Started":
        total = event.data.contentLength ?? 0;
        onProgress(progressPercent(0, total));
        break;
      case "Progress":
        downloaded += event.data.chunkLength;
        onProgress(progressPercent(downloaded, total));
        break;
      case "Finished":
        onProgress(100);
        break;
    }
  });
  pending = null;
}

export async function restartApp(): Promise<void> {
  await relaunch();
}
