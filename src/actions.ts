import {
  AppWindow, ArrowLeft, ArrowLeftRight, ArrowRight, Ban, Camera, CircleX, ClipboardPaste, Copy,
  FolderOpen, Globe, Keyboard, Layers, LayoutGrid, Lock, type LucideIcon, Maximize, Minimize2,
  Monitor, MonitorOff, MoveVertical, Music, Play, Plus, Redo2, RotateCw, Scissors, Search,
  SkipBack, SkipForward, SlidersHorizontal, Sun, SunDim, TextCursorInput, TextSelect, Undo2,
  Volume1, Volume2, VolumeX, Workflow, ZoomIn,
} from "lucide-react";
import type {
  Action, HoldKey, KeyCombo, SimpleAction, SimpleSliderAction, SliderAction,
} from "./types";

interface Entry { label: string; icon: LucideIcon }

export const ACTION_GROUPS: [string, [Action["type"], string, LucideIcon][]][] = [
  ["Music and sound", [
    ["playPause", "Play/Pause", Play],
    ["nextTrack", "Next Track", SkipForward],
    ["previousTrack", "Previous Track", SkipBack],
    ["volumeUp", "Volume Up", Volume2],
    ["volumeDown", "Volume Down", Volume1],
    ["mute", "Mute", VolumeX],
  ]],
  ["Screen", [
    ["brightnessUp", "Brightness Up", Sun],
    ["brightnessDown", "Brightness Down", SunDim],
    ["sleepDisplay", "Sleep Display", MonitorOff],
    ["lockScreen", "Lock Screen", Lock],
    ["screenshotFull", "Screenshot", Camera],
    ["screenshotArea", "Screenshot of an Area", Camera],
    ["screenshotTools", "Screenshot Tools", Camera],
  ]],
  ["Your Mac", [
    ["missionControl", "Mission Control", LayoutGrid],
    ["appWindows", "App Windows", Layers],
    ["showDesktop", "Show Desktop", Monitor],
    ["spotlight", "Spotlight", Search],
    ["desktopLeft", "Desktop to the Left", ArrowLeft],
    ["desktopRight", "Desktop to the Right", ArrowRight],
  ]],
  ["Editing", [
    ["copy", "Copy", Copy],
    ["paste", "Paste", ClipboardPaste],
    ["cut", "Cut", Scissors],
    ["undo", "Undo", Undo2],
    ["redo", "Redo", Redo2],
    ["selectAll", "Select All", TextSelect],
  ]],
  ["Tabs and windows", [
    ["newTab", "New Tab", Plus],
    ["closeTab", "Close Tab", CircleX],
    ["nextTab", "Next Tab", ArrowRight],
    ["previousTab", "Previous Tab", ArrowLeft],
    ["back", "Back", ArrowLeft],
    ["forward", "Forward", ArrowRight],
    ["reload", "Reload", RotateCw],
    ["minimize", "Minimize", Minimize2],
    ["fullScreen", "Full Screen", Maximize],
    ["lastApp", "Switch to Last App", ArrowLeftRight],
  ]],
  ["Anything else", [
    ["shortcut", "Keyboard Shortcut…", Keyboard],
    ["typeText", "Type Text…", TextCursorInput],
    ["openPath", "Open App, File or Folder…", FolderOpen],
    ["openUrl", "Open Link…", Globe],
    ["runShortcut", "Run Shortcut…", Workflow],
  ]],
];

const ACTIONS = new Map<string, Entry>(
  ACTION_GROUPS.flatMap(([, entries]) =>
    entries.map(([type, label, icon]): [string, Entry] => [type, { label, icon }])),
);
ACTIONS.set("none", { label: "Nothing", icon: Ban });

export const SLIDER_ACTIONS: [SliderAction["type"], string, LucideIcon][] = [
  ["volume", "Volume", Volume2],
  ["brightness", "Brightness", Sun],
  ["keyboardBrightness", "Keyboard Brightness", Keyboard],
  ["scroll", "Scroll", MoveVertical],
  ["zoom", "Zoom", ZoomIn],
  ["switchApps", "Switch Apps", AppWindow],
  ["switchTabs", "Switch Tabs", ArrowLeftRight],
  ["switchDesktops", "Switch Desktops", Monitor],
  ["undoRedo", "Undo and Redo", Undo2],
  ["trackPosition", "Place in Track", Music],
  ["custom", "Two Actions…", SlidersHorizontal],
];

const SLIDERS = new Map<string, Entry>(
  SLIDER_ACTIONS.map(([type, label, icon]) => [type, { label, icon }]),
);

export const actionIcon = (action: Action) => ACTIONS.get(action.type)!.icon;
export const sliderIcon = (action: SliderAction) => SLIDERS.get(action.type)!.icon;

export function sliderLabel(action: SliderAction): string {
  return action.type === "custom"
    ? `${actionLabel(action.down)} / ${actionLabel(action.up)}`
    : SLIDERS.get(action.type)!.label;
}

/** What to call an action, including its details. */
export function actionLabel(action: Action): string {
  switch (action.type) {
    case "shortcut": return comboLabel(action.keys) || "Shortcut";
    case "typeText": return action.text.trim().slice(0, 24) || "Text";
    case "openPath": return fileName(action.path) || "Open";
    case "openUrl": return action.url.replace(/^https?:\/\/(www\.)?/, "").replace(/\/$/, "") || "Link";
    case "runShortcut": return action.name || "Shortcut";
    default: return ACTIONS.get(action.type)!.label;
  }
}

export const fileName = (path: string) =>
  path.replace(/\/$/, "").split("/").pop()!.replace(/\.app$/, "");

export function newAction(type: Action["type"]): Action {
  switch (type) {
    case "shortcut":
      return { type, keys: { key: "", cmd: false, opt: false, ctrl: false, shift: false } };
    case "typeText": return { type, text: "" };
    case "openPath": return { type, path: "" };
    case "openUrl": return { type, url: "" };
    case "runShortcut": return { type, name: "" };
    default: return { type: type as SimpleAction };
  }
}

export function newSliderAction(type: SliderAction["type"]): SliderAction {
  return type === "custom"
    ? { type, up: { type: "nextTab" }, down: { type: "previousTab" } }
    : { type: type as SimpleSliderAction };
}

export const KEY_NAMES: Record<string, string> = {
  return: "↩", tab: "⇥", space: "Space", delete: "⌫", escape: "esc", forwarddelete: "⌦",
  left: "←", right: "→", up: "↑", down: "↓", home: "↖", end: "↘", pageup: "⇞", pagedown: "⇟",
};

export function comboLabel(combo: KeyCombo): string {
  if (!combo.key) return "";
  return (combo.ctrl ? "⌃" : "") + (combo.opt ? "⌥" : "") + (combo.shift ? "⇧" : "") +
    (combo.cmd ? "⌘" : "") + (KEY_NAMES[combo.key] ?? combo.key.toUpperCase());
}

const EVENT_KEYS: Record<string, string> = {
  Enter: "return", Tab: "tab", " ": "space", Backspace: "delete", Escape: "escape",
  Delete: "forwarddelete", ArrowLeft: "left", ArrowRight: "right", ArrowUp: "up",
  ArrowDown: "down", Home: "home", End: "end", PageUp: "pageup", PageDown: "pagedown",
};

const CODES: Record<string, string> = {
  Minus: "-", Equal: "=", BracketLeft: "[", BracketRight: "]", Backslash: "\\", Semicolon: ";",
  Quote: "'", Comma: ",", Period: ".", Slash: "/", Backquote: "`",
};

/** The combination a key press stands for, or null for a modifier alone. */
export function comboFromEvent(event: {
  key: string; code: string; metaKey: boolean; altKey: boolean; ctrlKey: boolean; shiftKey: boolean;
}): KeyCombo | null {
  let key = EVENT_KEYS[event.key];
  if (!key && /^F([1-9]|1[0-2])$/.test(event.key)) key = event.key.toLowerCase();
  if (!key && [...event.key].length === 1) {
    // Option and Shift change the character, so go by the key itself then.
    const plain = /^(Key|Digit)(.)$/.exec(event.code)?.[2].toLowerCase() ?? CODES[event.code];
    const letter = /^\p{L}$/u.test(event.key);
    key = event.altKey || (event.shiftKey && !letter)
      ? plain ?? event.key.toLowerCase()
      : event.key.toLowerCase();
  }
  if (!key) return null;
  return {
    key, cmd: event.metaKey, opt: event.altKey, ctrl: event.ctrlKey, shift: event.shiftKey,
  };
}

const MODIFIER_NAMES = {
  command: "⌘", option: "⌥", control: "⌃", shift: "⇧", fn: "fn",
} as const;

/** "right ⌘", or "left ⌃ + fn". */
export function holdLabel(keys: HoldKey[]): string {
  return keys
    .map(({ modifier, side }) =>
      (modifier === "fn" || side === "either" ? "" : `${side} `) + MODIFIER_NAMES[modifier])
    .join(" + ");
}

/** What macOS calls the permission, which has changed with its versions. */
export function permissionName([major, minor]: [number, number]): string {
  if (major > 27 || (major === 27 && minor >= 3)) return "System & App Protection Override";
  if (major === 27) return "Device Control and Data Access";
  return "Accessibility";
}
