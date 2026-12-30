import { Info, LayoutGrid, Plus, SlidersHorizontal, TriangleAlert, X } from "lucide-react";
import { useEffect, useState } from "react";
import { api, listen } from "../api";
import { holdLabel, permissionName } from "../actions";
import type { Bootstrap, Layout, Status } from "../types";
import { About } from "./About";
import { AddLayout } from "./AddLayout";
import { AppIcon } from "./AppIcon";
import { General } from "./General";
import { LayoutPage } from "./LayoutPage";
import { Switch } from "./controls";
import { useConfig } from "./useConfig";

export function App() {
  const [data, setData] = useState<Bootstrap | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    api.bootstrap().then(setData, (reason) => setError(String(reason)));
  }, []);
  if (error) return <p className="fatal" role="alert">Trackpad Controls couldn’t start. {error}</p>;
  return data && <Settings data={data} />;
}

function Settings({ data }: { data: Bootstrap }) {
  const { config, update, adopt, undo, revert, dismissUndo, error } = useConfig(data.config);
  const [status, setStatus] = useState(data.status);
  const [page, setPage] = useState(config.layouts[0].id);
  const [adding, setAdding] = useState(false);

  useEffect(() => listen<Status>("status", setStatus), []);
  useEffect(() => listen<boolean>("enabled", (enabled) => adopt({ enabled })), [adopt]);

  const layout = config.layouts.find((layout) => layout.id === page);
  const shown = page === "general" || page === "about" ? page : (layout ?? config.layouts[0]).id;
  const geometry = data.geometry.find(([size]) => size === config.edgeSize)![1];

  const add = (layout: Layout) => {
    update((config) => ({ ...config, layouts: [...config.layouts, layout] }));
    setPage(layout.id);
    setAdding(false);
  };

  const item = (id: string, label: string, icon: React.ReactNode) => (
    <button key={id} className="nav" aria-current={shown === id ? "page" : undefined} onClick={() => setPage(id)}>
      {icon}
      <span>{label}</span>
    </button>
  );

  return (
    <div className="window">
      <nav className="sidebar" aria-label="Settings">
        <div className="drag" data-tauri-drag-region />
        <div className="power">
          <Switch label="Trackpad Controls" checked={config.enabled}
            onChange={(enabled) => update((config) => ({ ...config, enabled }))} />
        </div>
        <h2>Layouts</h2>
        <div className="navs">
          {config.layouts.map((layout) => item(
            layout.id,
            layout.name,
            layout.bundleId ? <AppIcon bundleId={layout.bundleId} /> : <LayoutGrid size={18} aria-hidden />,
          ))}
          <button className="nav quiet" onClick={() => setAdding(true)}>
            <Plus size={18} aria-hidden /><span>Add App…</span>
          </button>
        </div>
        <div className="navs end">
          {item("general", "General", <SlidersHorizontal size={18} aria-hidden />)}
          {item("about", "About", <Info size={18} aria-hidden />)}
        </div>
      </nav>

      <main>
        <div className="drag" data-tauri-drag-region />
        <div className="scroll" key={shown}>
          {!status.ready && <Permission os={data.os} />}
          {status.ready && status.trackpads === 0 && (
            <div className="banner" role="status">
              <TriangleAlert size={18} aria-hidden />
              <p>No trackpad found. Connect a Magic Trackpad, and it’s picked up within a few seconds.</p>
            </div>
          )}
          {error && (
            <div className="banner" role="alert">
              <TriangleAlert size={18} aria-hidden />
              <p>Your changes work but couldn’t be saved: {error}</p>
            </div>
          )}
          {shown === "general" ? (
            <General config={config} update={update} launchAtLogin={data.launchAtLogin} />
          ) : shown === "about" ? (
            <About version={data.version} />
          ) : (
            <LayoutPage
              layout={layout ?? config.layouts[0]}
              geometry={geometry}
              templates={data.templates}
              hold={holdLabel(config.holdKeys)}
              config={config}
              update={update}
              onChange={(change, undoLabel) => update((config) => ({
                ...config,
                layouts: config.layouts.map((l) => (l.id === shown ? change(l) : l)),
              }), undoLabel)}
              onDelete={() => {
                update((config) => ({
                  ...config,
                  layouts: config.layouts.filter((l) => l.id !== shown),
                }), `Deleted the ${layout?.name} layout.`);
                setPage(config.layouts[0].id);
              }}
            />
          )}
        </div>
        {undo && (
          <div className="toast" role="status">
            <span>{undo.label}</span>
            <button onClick={revert}>Undo</button>
            <button className="icon" aria-label="Dismiss" onClick={dismissUndo}><X size={14} /></button>
          </div>
        )}
      </main>

      {adding && (
        <AddLayout
          taken={config.layouts.flatMap((layout) => layout.bundleId ?? [])}
          templates={data.templates}
          onAdd={add}
          onClose={() => setAdding(false)}
        />
      )}
    </div>
  );
}

function Permission({ os }: { os: [number, number] }) {
  const name = permissionName(os);
  const newest = name === "System & App Protection Override";
  return (
    <section className="banner" aria-labelledby="permission">
      <TriangleAlert size={18} aria-hidden />
      <div>
        <h2 id="permission">Allow {name} to get started</h2>
        <p>
          Trackpad Controls needs it to notice the key you hold, keep the pointer still and press
          keys for you. Nothing you do leaves this Mac.
        </p>
        {newest ? (
          <ol>
            <li>Open Privacy &amp; Security › {name}, click + and choose Trackpad Controls.</li>
            <li>Click <b>Override System Protections</b>, the gray button, not Choose Apps.</li>
            <li>Confirm each item macOS lists, then allow it.</li>
          </ol>
        ) : (
          <p>In Privacy &amp; Security › {name}, turn on the switch beside Trackpad Controls.</p>
        )}
        <p>
          Already on after an update? Remove Trackpad Controls from the list with −, then add it again.
        </p>
        <div className="row">
          <button className="primary" onClick={() => { void api.requestPermission(); void api.openPermissionSettings(); }}>
            Open System Settings
          </button>
          <button onClick={() => void api.relaunch()}>Relaunch</button>
        </div>
      </div>
    </section>
  );
}
