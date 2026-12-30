import { useState } from "react";
import { actionLabel, sliderLabel } from "../actions";
import { isFor } from "../templates";
import type { Layout, Template } from "../types";
import { Dialog } from "./controls";

const summary = (layout: Layout) => [
  ...layout.top.buttons.map((button) => button.label || actionLabel(button.action)),
  ...[layout.left, layout.right, layout.bottom].filter((s) => s.enabled).map((s) => sliderLabel(s.action)),
].join(", ");

export function TemplatePicker({ templates, app, onPick, onClose }: {
  templates: Template[]; app: { name: string; bundleId: string | null };
  onPick: (template: Template) => void; onClose: () => void;
}) {
  const [search, setSearch] = useState("");
  const found = templates.filter((t) => t.name.toLowerCase().includes(search.trim().toLowerCase()));
  const groups: [string, Template[]][] = [
    ["For this app", found.filter((t) => isFor(t, app))],
    ["Everyday", found.filter((t) => t.category === "everyday")],
    ["Apps", found.filter((t) => t.category === "apps" && !isFor(t, app))],
  ];
  return (
    <Dialog title="Start from a template" onClose={onClose}>
      <input type="search" aria-label="Search templates" placeholder="Search" value={search} autoFocus
        onChange={(e) => setSearch(e.target.value)} />
      <div className="list">
        {groups.map(([title, group]) => group.length > 0 && (
          <section key={title}>
            <h2>{title}</h2>
            {group.map((template) => (
              <button key={template.id} className="choice" onClick={() => onPick(template)}>
                <span>{template.name}</span>
                <small className="muted">{summary(template.layout)}</small>
              </button>
            ))}
          </section>
        ))}
        {found.length === 0 && <p className="muted">No template called “{search}”.</p>}
      </div>
      <div className="row buttons">
        <span className="muted">This replaces what’s in the layout now.</span>
        <button onClick={onClose}>Cancel</button>
      </div>
    </Dialog>
  );
}
