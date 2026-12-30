import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import { api } from "../api";
import { isFor } from "../templates";
import type { InstalledApp, Layout, Template } from "../types";
import { AppIcon } from "./AppIcon";
import { Dialog } from "./controls";

export function AddLayout({ taken, templates, onAdd, onClose }: {
  taken: string[]; templates: Template[]; onAdd: (layout: Layout) => void; onClose: () => void;
}) {
  const [apps, setApps] = useState<InstalledApp[] | null>(null);
  const [search, setSearch] = useState("");
  const [error, setError] = useState<string | null>(null);
  useEffect(() => { api.listApps().then(setApps, () => setApps([])); }, []);

  const templateFor = (app: InstalledApp) => templates.find((t) => isFor(t, app));
  const choose = (app: InstalledApp) => {
    if (taken.includes(app.bundleId)) {
      setError(`${app.name} already has a layout.`);
      return;
    }
    const start = templateFor(app) ?? templates.find((t) => t.id === "everyday")!;
    onAdd({ ...structuredClone(start.layout), id: crypto.randomUUID(), name: app.name, bundleId: app.bundleId });
  };
  const browse = async () => {
    const path = await open({ defaultPath: "/Applications", filters: [{ name: "Apps", extensions: ["app"] }] });
    if (typeof path !== "string") return;
    const app = await api.readApp(path);
    if (app) choose(app);
    else setError("That isn’t an app.");
  };

  const found = (apps ?? [])
    .filter((app) => !taken.includes(app.bundleId) && app.name.toLowerCase().includes(search.trim().toLowerCase()))
    .sort((a, b) => Number(!!templateFor(b)) - Number(!!templateFor(a)));

  return (
    <Dialog title="Give an app its own layout" onClose={onClose}>
      <input type="search" aria-label="Search apps" placeholder="Search" value={search} autoFocus
        onChange={(e) => setSearch(e.target.value)} />
      <div className="list">
        {apps === null && <p className="muted" role="status">Looking for apps…</p>}
        {found.map((app) => (
          <button key={app.bundleId} className="choice app" onClick={() => choose(app)}>
            <AppIcon bundleId={app.bundleId} size={24} />
            <span>{app.name}</span>
            {templateFor(app) && <small className="tag">Template</small>}
          </button>
        ))}
        {apps !== null && found.length === 0 && <p className="muted">No app found. Try Other…</p>}
      </div>
      {error && <p className="error" role="alert">{error}</p>}
      <div className="row buttons">
        <button onClick={() => void browse()}>Other…</button>
        <button onClick={onClose}>Cancel</button>
      </div>
    </Dialog>
  );
}
