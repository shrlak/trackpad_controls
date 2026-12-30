import { useEffect, useId, useRef } from "react";

export function Switch({ label, checked, onChange, hideLabel }: {
  label: string; checked: boolean; onChange: (on: boolean) => void; hideLabel?: boolean;
}) {
  return (
    <label className="switch">
      <span className={hideLabel ? "sr" : ""}>{label}</span>
      <input type="checkbox" role="switch" checked={checked} onChange={(e) => onChange(e.target.checked)} />
    </label>
  );
}

export function Select<T extends string>({ label, value, options, onChange }: {
  label: string; value: T; options: [T, string][]; onChange: (value: T) => void;
}) {
  return (
    <select aria-label={label} value={value} onChange={(e) => onChange(e.target.value as T)}>
      {options.map(([value, text]) => <option key={value} value={value}>{text}</option>)}
    </select>
  );
}

/** Turns something on while this is on screen and the window is in front, so
 *  it can't be left on in another app. */
export function useWhileInFront(turn: (on: boolean) => void) {
  const latest = useRef(turn);
  latest.current = turn;
  useEffect(() => {
    const on = () => latest.current(true);
    const off = () => latest.current(false);
    if (document.hasFocus()) on();
    window.addEventListener("focus", on);
    window.addEventListener("blur", off);
    return () => {
      window.removeEventListener("focus", on);
      window.removeEventListener("blur", off);
      off();
    };
  }, []);
}

/** A label on the left, a control on the right. */
export function Row({ label, hint, children }: {
  label: string; hint?: string; children: React.ReactNode;
}) {
  return (
    <div className="setting">
      <div><div>{label}</div>{hint && <p className="hint">{hint}</p>}</div>
      <div className="control">{children}</div>
    </div>
  );
}

export function Dialog({ title, onClose, children }: {
  title: string; onClose: () => void; children: React.ReactNode;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  const id = useId();
  useEffect(() => {
    const dialog = ref.current!;
    if (!dialog.open) dialog.showModal();
  }, []);
  return (
    <dialog ref={ref} aria-labelledby={id} onClose={onClose}
      onCancel={(e) => { e.preventDefault(); onClose(); }}>
      <h1 id={id}>{title}</h1>
      {children}
    </dialog>
  );
}
