import type { InstalledApp } from "../types";
import fixture from "./fixture.json";

const apps: InstalledApp[] = [
  ["Calendar", "com.apple.iCal"], ["Figma", "com.figma.Desktop"], ["Mail", "com.apple.mail"],
  ["Music", "com.apple.Music"], ["Notes", "com.apple.Notes"], ["Safari", "com.apple.Safari"],
  ["Visual Studio Code", "com.microsoft.VSCode"],
].map(([name, bundleId]) => ({ name, bundleId, path: `/Applications/${name}.app` }));

export function call(command: string, args: Record<string, unknown> = {}): unknown {
  switch (command) {
    case "bootstrap": return structuredClone(fixture);
    case "save_config": return args.config;
    case "list_apps": return apps;
    case "list_shortcuts": return ["Log Water", "Resize Images", "Start Focus"];
    case "check_shape": return { tooShort: false, clash: null };
    default: return null;
  }
}
