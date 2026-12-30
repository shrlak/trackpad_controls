import { useCallback, useEffect, useRef, useState } from "react";
import { api } from "../api";
import type { Config } from "../types";

const SAVE_DELAY = 200;

export type Update = (change: (config: Config) => Config, undoLabel?: string) => void;

/** Holds the settings and saves every change. Changes that lose something
 *  pass a label, and can then be undone. */
export function useConfig(initial: Config) {
  const [config, setConfig] = useState(initial);
  const [undo, setUndo] = useState<{ label: string; config: Config } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const latest = useRef(initial);
  const timer = useRef<number | undefined>(undefined);

  const flush = useCallback(() => {
    if (timer.current === undefined) return;
    window.clearTimeout(timer.current);
    timer.current = undefined;
    api.saveConfig(latest.current).then(
      () => setError(null),
      (reason) => setError(String(reason)),
    );
  }, []);

  const store = useCallback((next: Config) => {
    latest.current = next;
    setConfig(next);
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(flush, SAVE_DELAY);
  }, [flush]);

  const update: Update = useCallback((change, undoLabel) => {
    const before = latest.current;
    setUndo(undoLabel ? { label: undoLabel, config: before } : null);
    store(change(before));
  }, [store]);

  const revert = useCallback(() => {
    if (undo) store(undo.config);
    setUndo(null);
  }, [store, undo]);

  /** Takes on a change made elsewhere, without saving it again. */
  const adopt = useCallback((change: Partial<Config>) => {
    latest.current = { ...latest.current, ...change };
    setConfig(latest.current);
  }, []);

  useEffect(() => {
    window.addEventListener("blur", flush);
    return () => window.removeEventListener("blur", flush);
  }, [flush]);

  return { config, update, adopt, undo, revert, dismissUndo: () => setUndo(null), error };
}
