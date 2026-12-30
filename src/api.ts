import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen as tauriListen } from "@tauri-apps/api/event";
import type { Bootstrap, Config, InstalledApp, Layout, Point, Shape, ShapeCheck } from "./types";

/** In a plain browser (`npm run dev`), made-up data stands in for the app. */
async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (import.meta.env.DEV && !isTauri()) {
    return (await import("./dev/mock")).call(command, args) as T;
  }
  return invoke<T>(command, args);
}

/** Returns a function that stops listening. */
export function listen<T>(event: string, handler: (payload: T) => void): () => void {
  if (import.meta.env.DEV && !isTauri()) {
    const relay = (e: Event) => handler((e as CustomEvent<T>).detail);
    window.addEventListener(`mock:${event}`, relay);
    return () => window.removeEventListener(`mock:${event}`, relay);
  }
  const stop = tauriListen<T>(event, (e) => handler(e.payload));
  return () => void stop.then((unlisten) => unlisten());
}

export const api = {
  bootstrap: () => call<Bootstrap>("bootstrap"),
  saveConfig: (config: Config) => call<Config>("save_config", { config }),
  setLaunchAtLogin: (on: boolean) => call<void>("set_launch_at_login", { on }),
  listApps: () => call<InstalledApp[]>("list_apps"),
  readApp: (path: string) => call<InstalledApp | null>("read_app", { path }),
  appIcon: (bundleId: string) => call<string | null>("app_icon", { bundleId }),
  listShortcuts: () => call<string[]>("list_shortcuts"),
  setTeaching: (on: boolean) => call<void>("set_teaching", { on }),
  setTrying: (layoutId: string | null) => call<void>("set_trying", { layoutId }),
  checkShape: (samples: Point[][], others: Shape[]) =>
    call<ShapeCheck>("check_shape", { samples, others }),
  exportLayout: (path: string, layout: Layout) => call<void>("export_layout", { path, layout }),
  importLayout: (path: string) => call<Layout>("import_layout", { path }),
  requestPermission: () => call<void>("request_permission"),
  openPermissionSettings: () => call<void>("open_permission_settings"),
  openReleases: () => call<void>("open_releases"),
  relaunch: () => call<void>("relaunch"),
};
