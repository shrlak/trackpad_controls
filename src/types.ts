// Mirrors the settings model in crates/core. Rust is the source of truth.

/** x across the pad (0–1), y downwards, in units of pad width. */
export type Point = [number, number];

export interface KeyCombo {
  key: string;
  cmd: boolean;
  opt: boolean;
  ctrl: boolean;
  shift: boolean;
}

export type SimpleAction =
  | "none" | "playPause" | "nextTrack" | "previousTrack" | "volumeUp" | "volumeDown" | "mute"
  | "brightnessUp" | "brightnessDown" | "sleepDisplay" | "lockScreen" | "screenshotFull"
  | "screenshotArea" | "screenshotTools" | "missionControl" | "appWindows" | "showDesktop"
  | "spotlight" | "desktopLeft" | "desktopRight" | "copy" | "paste" | "cut" | "undo" | "redo"
  | "selectAll" | "newTab" | "closeTab" | "nextTab" | "previousTab" | "back" | "forward"
  | "reload" | "minimize" | "fullScreen" | "lastApp";

export type Action =
  | { type: SimpleAction }
  | { type: "shortcut"; keys: KeyCombo }
  | { type: "typeText"; text: string }
  | { type: "openPath"; path: string }
  | { type: "openUrl"; url: string }
  | { type: "runShortcut"; name: string };

export type SimpleSliderAction =
  | "volume" | "brightness" | "keyboardBrightness" | "scroll" | "zoom" | "switchApps"
  | "switchTabs" | "switchDesktops" | "undoRedo" | "trackPosition";

export type SliderAction =
  | { type: SimpleSliderAction }
  | { type: "custom"; up: Action; down: Action };

export type Edge = "left" | "right" | "bottom";

export interface Slider { enabled: boolean; action: SliderAction; inverted: boolean }
export interface Button { id: string; label: string; action: Action; width: number }
export interface Shape { id: string; name: string; action: Action; samples: Point[][] }

export interface Layout {
  id: string;
  name: string;
  bundleId: string | null;
  left: Slider;
  right: Slider;
  bottom: Slider;
  top: { enabled: boolean; buttons: Button[] };
  draw: { enabled: boolean; shapes: Shape[] };
}

export type Modifier = "command" | "option" | "control" | "shift" | "fn";
export type Side = "left" | "right" | "either";
export interface HoldKey { modifier: Modifier; side: Side }
export type EdgeSize = "narrow" | "regular" | "wide";

export interface Config {
  version: number;
  enabled: boolean;
  holdKeys: HoldKey[];
  indicatorMode: "minimal" | "fullPad" | "off";
  indicatorPosition: "bottom" | "pointer";
  edgeSize: EdgeSize;
  sliderSpeed: number;
  haptics: boolean;
  layouts: Layout[];
}

export interface Geometry { side: number; top: number; bottom: number }

export interface Template {
  id: string;
  name: string;
  category: "apps" | "everyday";
  apps: string[];
  layout: Layout;
}

export interface Status { ready: boolean; trackpads: number }
export interface InstalledApp { name: string; bundleId: string; path: string }
export interface ShapeCheck { tooShort: boolean; clash: string | null }

export interface Bootstrap {
  config: Config;
  templates: Template[];
  geometry: [EdgeSize, Geometry][];
  status: Status;
  version: string;
  os: [number, number];
  launchAtLogin: boolean;
}

/** Where a finger is. A resting thumb is one that gestures ignore. */
export interface Finger { point: Point; resting: boolean }

export type HudEvent =
  | { type: "armed"; layout: Layout; geometry: Geometry; fullPad: boolean; anchor: "top" | "bottom" }
  | { type: "disarmed" }
  | { type: "slider"; edge: Edge; action: SliderAction; level: number | null }
  | { type: "level"; edge: Edge; level: number }
  | { type: "step"; edge: Edge; up: boolean }
  | { type: "sliderEnded" }
  | { type: "button"; index: number | null }
  | { type: "fired"; label: string; action: Action }
  | { type: "point"; point: Point; first: boolean }
  | { type: "unmatched" }
  | { type: "cancelled" };
