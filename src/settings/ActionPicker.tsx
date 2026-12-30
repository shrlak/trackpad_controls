import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useId, useState } from "react";
import {
  ACTION_GROUPS, comboFromEvent, comboLabel, fileName, newAction,
} from "../actions";
import { api } from "../api";
import type { Action, KeyCombo } from "../types";

export function ActionPicker({ label, action, onChange }: {
  label: string; action: Action; onChange: (action: Action) => void;
}) {
  return (
    <div className="action">
      <select aria-label={label} value={action.type}
        onChange={(e) => onChange(newAction(e.target.value as Action["type"]))}>
        <option value="none">Nothing</option>
        {ACTION_GROUPS.map(([group, entries]) => (
          <optgroup key={group} label={group}>
            {entries.map(([type, text]) => <option key={type} value={type}>{text}</option>)}
          </optgroup>
        ))}
      </select>
      <Details action={action} onChange={onChange} />
    </div>
  );
}

function Details({ action, onChange }: { action: Action; onChange: (action: Action) => void }) {
  switch (action.type) {
    case "shortcut":
      return <KeyField combo={action.keys} onChange={(keys) => onChange({ ...action, keys })} />;
    case "typeText":
      return (
        <textarea aria-label="Text to type" rows={2} placeholder="Text to type" value={action.text}
          onChange={(e) => onChange({ ...action, text: e.target.value })} />
      );
    case "openPath": {
      const pick = async (options: Parameters<typeof open>[0]) => {
        const path = await open(options);
        if (typeof path === "string") onChange({ ...action, path });
      };
      return (
        <div className="row wrap">
          <button onClick={() => void pick({
            defaultPath: "/Applications", filters: [{ name: "Apps", extensions: ["app"] }],
          })}>App…</button>
          <button onClick={() => void pick({})}>File…</button>
          <button onClick={() => void pick({ directory: true })}>Folder…</button>
          <span className="muted" title={action.path}>{fileName(action.path) || "Nothing chosen"}</span>
        </div>
      );
    }
    case "openUrl":
      return (
        <input type="url" aria-label="Link" placeholder="example.com" value={action.url} spellCheck={false}
          onChange={(e) => onChange({ ...action, url: e.target.value })} />
      );
    case "runShortcut":
      return <ShortcutField name={action.name} onChange={(name) => onChange({ ...action, name })} />;
    default:
      return null;
  }
}

function ShortcutField({ name, onChange }: { name: string; onChange: (name: string) => void }) {
  const [names, setNames] = useState<string[] | null>(null);
  useEffect(() => { void api.listShortcuts().then(setNames, () => setNames([])); }, []);
  if (names?.length === 0 && !name) {
    return <p className="hint">No shortcuts yet. Make one in the Shortcuts app first.</p>;
  }
  const missing = name && !names?.includes(name);
  return (
    <select aria-label="Shortcut" value={name} onChange={(e) => onChange(e.target.value)}>
      <option value="" disabled>{names ? "Choose a shortcut" : "Loading…"}</option>
      {missing && <option value={name}>{name}</option>}
      {names?.map((name) => <option key={name}>{name}</option>)}
    </select>
  );
}

const MODIFIERS = [["ctrl", "⌃", "Control"], ["opt", "⌥", "Option"], ["shift", "⇧", "Shift"], ["cmd", "⌘", "Command"]] as const;

/** Records a key press. The modifier toggles cover shortcuts macOS keeps for
 *  itself, which never reach the window. */
function KeyField({ combo, onChange }: { combo: KeyCombo; onChange: (combo: KeyCombo) => void }) {
  const [recording, setRecording] = useState(!combo.key);
  const hint = useId();
  useEffect(() => {
    if (!recording) return;
    const onKey = (event: KeyboardEvent) => {
      event.preventDefault();
      event.stopPropagation();
      const pressed = comboFromEvent(event);
      if (pressed) {
        onChange(pressed);
        setRecording(false);
      }
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, [recording, onChange]);
  return (
    <div className="row wrap">
      {MODIFIERS.map(([key, symbol, name]) => (
        <button key={key} className="toggle" aria-label={name} title={name} aria-pressed={combo[key]}
          onClick={() => onChange({ ...combo, [key]: !combo[key] })}>{symbol}</button>
      ))}
      <button className={recording ? "record on" : "record"} aria-describedby={hint}
        onClick={() => setRecording(!recording)} onBlur={() => combo.key && setRecording(false)}>
        {recording ? "Press the keys…" : comboLabel(combo) || "Record"}
      </button>
      <span id={hint} className="sr">Click, then press the shortcut</span>
    </div>
  );
}
