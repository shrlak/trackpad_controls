import { open, save } from "@tauri-apps/plugin-dialog";
import { ArrowDown, ArrowUp, Plus, Trash2 } from "lucide-react";
import { useState } from "react";
import {
  actionLabel, newSliderAction, SLIDER_ACTIONS,
} from "../actions";
import { api } from "../api";
import { StrokeThumb } from "../Stroke";
import type { Action, Button, Config, Edge, Geometry, Layout, Shape, Template } from "../types";
import { ActionPicker } from "./ActionPicker";
import { AppIcon } from "./AppIcon";
import { Row, Select, Switch } from "./controls";
import { Pad, PART_NAMES, type Part } from "./Pad";
import { TeachShape } from "./TeachShape";
import { TemplatePicker } from "./TemplatePicker";
import { TryIt } from "./TryIt";
import type { Update } from "./useConfig";

const MAX_BUTTONS = 8;
const FILES = [{ name: "Trackpad Controls layout", extensions: ["json"] }];

type Change = (change: (layout: Layout) => Layout, undoLabel?: string) => void;

/** Puts another layout's parts into this one, which keeps its name and app. */
const refill = (from: Layout) => (layout: Layout): Layout => ({
  ...structuredClone(from), id: layout.id, name: layout.name, bundleId: layout.bundleId,
});

export function LayoutPage({ layout, geometry, templates, hold, config, update, onChange, onDelete }: {
  layout: Layout; geometry: Geometry; templates: Template[]; hold: string;
  config: Config; update: Update; onChange: Change; onDelete: () => void;
}) {
  const [part, setPart] = useState<Part>("top");
  const [picking, setPicking] = useState(false);
  const [trying, setTrying] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const exportFile = async () => {
    const path = await save({ defaultPath: `${layout.name}.trackpad.json`, filters: FILES });
    if (path) await api.exportLayout(path, layout);
  };
  const importFile = async () => {
    const path = await open({ filters: FILES });
    if (typeof path !== "string") return;
    onChange(refill(await api.importLayout(path)), "Replaced this layout with the file.");
  };
  const attempt = (task: () => Promise<void>) => () => {
    setError(null);
    task().catch((reason) => setError(String(reason)));
  };

  return (
    <>
      <header>
        {layout.bundleId && <AppIcon bundleId={layout.bundleId} size={28} />}
        <div>
          <h1>{layout.name}</h1>
          <p className="muted">
            {layout.bundleId ? `When ${layout.name} is in front.` : "In apps without their own layout."}
            {" "}Hold {hold}, then touch.
          </p>
        </div>
        <div className="row tools">
          <button onClick={() => setTrying(true)}>Try It…</button>
          <button onClick={() => setPicking(true)}>Templates…</button>
          <button onClick={attempt(importFile)}>Import…</button>
          <button onClick={attempt(exportFile)}>Export…</button>
          {layout.bundleId && (
            <button className="icon" aria-label="Delete layout" title="Delete layout" onClick={onDelete}>
              <Trash2 size={16} />
            </button>
          )}
        </div>
      </header>
      {error && <p className="error" role="alert">{error}</p>}

      <Pad layout={layout} geometry={geometry} selected={part} onSelect={setPart} />

      <section className="card" aria-label={PART_NAMES[part]}>
        {part === "top" ? <ButtonsPanel layout={layout} onChange={onChange} />
          : part === "draw" ? <DrawPanel layout={layout} hold={hold} onChange={onChange} />
          : <SliderPanel key={part} edge={part} layout={layout} onChange={onChange} />}
      </section>

      {trying && (
        <TryIt layout={layout} geometry={geometry} hold={hold} config={config} update={update} onClose={() => setTrying(false)} />
      )}
      {picking && (
        <TemplatePicker templates={templates} bundleId={layout.bundleId} onClose={() => setPicking(false)}
          onPick={(template) => {
            onChange(refill(template.layout), `Replaced this layout with ${template.name}.`);
            setPicking(false);
          }} />
      )}
    </>
  );
}

function PanelTitle({ title, on, onToggle }: { title: string; on: boolean; onToggle: (on: boolean) => void }) {
  return <div className="title"><h2>{title}</h2><Switch label={title} hideLabel checked={on} onChange={onToggle} /></div>;
}

function SliderPanel({ edge, layout, onChange }: { edge: Edge; layout: Layout; onChange: Change }) {
  const slider = layout[edge];
  const set = (change: Partial<typeof slider>) =>
    onChange((layout) => ({ ...layout, [edge]: { ...layout[edge], ...change } }));
  const { action } = slider;
  const [forward, back] = edge === "bottom" ? ["right", "left"] : ["up", "down"];
  return (
    <>
      <PanelTitle title={PART_NAMES[edge]} on={slider.enabled} onToggle={(enabled) => set({ enabled })} />
      {!slider.enabled ? <p className="muted">Off. This edge works as it normally does.</p> : (
        <>
          <Row label="Slide for">
            <Select label="Slide for" value={action.type} options={SLIDER_ACTIONS.map(([type, text]) => [type, text])}
              onChange={(type) => set({ action: newSliderAction(type) })} />
          </Row>
          {action.type === "custom" && (
            <>
              <Row label={`Each step ${forward}`}>
                <ActionPicker label={`Each step ${forward}`} action={action.up} onChange={(up) => set({ action: { ...action, up } })} />
              </Row>
              <Row label={`Each step ${back}`}>
                <ActionPicker label={`Each step ${back}`} action={action.down} onChange={(down) => set({ action: { ...action, down } })} />
              </Row>
            </>
          )}
          {action.type === "trackPosition" && (
            <p className="hint">Works in Music and Spotify. macOS asks for permission the first time.</p>
          )}
          <Row label="Reverse direction">
            <Switch label="Reverse direction" hideLabel checked={slider.inverted} onChange={(inverted) => set({ inverted })} />
          </Row>
        </>
      )}
    </>
  );
}

function ButtonsPanel({ layout, onChange }: { layout: Layout; onChange: Change }) {
  const { enabled, buttons } = layout.top;
  const setButtons = (change: (buttons: Button[]) => Button[], undoLabel?: string) =>
    onChange((layout) => ({ ...layout, top: { ...layout.top, buttons: change(layout.top.buttons) } }), undoLabel);
  const edit = (id: string, change: Partial<Button>) =>
    setButtons((buttons) => buttons.map((b) => (b.id === id ? { ...b, ...change } : b)));
  // The label follows the action until someone writes their own.
  const setAction = (button: Button, action: Action) =>
    edit(button.id, {
      action,
      label: !button.label || button.label === actionLabel(button.action) ? actionLabel(action) : button.label,
    });
  const move = (index: number, by: number) => setButtons((buttons) => {
    const next = [...buttons];
    next.splice(index + by, 0, ...next.splice(index, 1));
    return next;
  });
  const add = () => setButtons((buttons) => [
    ...buttons, { id: crypto.randomUUID(), label: "Copy", action: { type: "copy" }, width: 1 },
  ]);

  return (
    <>
      <PanelTitle title="Buttons along the top" on={enabled}
        onToggle={(enabled) => onChange((layout) => ({ ...layout, top: { ...layout.top, enabled } }))} />
      {!enabled ? <p className="muted">Off. The top edge works as it normally does.</p> : (
        <>
          <ul className="items">
            {buttons.map((button, index) => (
              <li key={button.id}>
                <input aria-label="Label" className="name" value={button.label} maxLength={24}
                  onChange={(e) => edit(button.id, { label: e.target.value })} />
                <ActionPicker label={`Action for ${button.label}`} action={button.action} onChange={(action) => setAction(button, action)} />
                {buttons.length > 1 && buttons.length <= 3 && (
                  <label className="width">
                    Width
                    <input type="range" aria-label={`Width of ${button.label}`} min={0.5} max={2} step={0.1}
                      value={button.width} onChange={(e) => edit(button.id, { width: Number(e.target.value) })} />
                  </label>
                )}
                <div className="row end">
                  <button className="icon" aria-label={`Move ${button.label} left`} disabled={index === 0} onClick={() => move(index, -1)}><ArrowUp size={14} /></button>
                  <button className="icon" aria-label={`Move ${button.label} right`} disabled={index === buttons.length - 1} onClick={() => move(index, 1)}><ArrowDown size={14} /></button>
                  <button className="icon" aria-label={`Remove ${button.label}`}
                    onClick={() => setButtons((buttons) => buttons.filter((b) => b.id !== button.id), `Removed ${button.label}.`)}><Trash2 size={14} /></button>
                </div>
              </li>
            ))}
          </ul>
          {buttons.length === 0 && <p className="muted">No buttons yet.</p>}
          <div className="row">
            <button onClick={add} disabled={buttons.length >= MAX_BUTTONS}><Plus size={14} aria-hidden /> Add Button</button>
            {buttons.length >= MAX_BUTTONS && <span className="muted">Eight is the most that fit.</span>}
          </div>
        </>
      )}
    </>
  );
}

function DrawPanel({ layout, hold, onChange }: { layout: Layout; hold: string; onChange: Change }) {
  const { enabled, shapes } = layout.draw;
  const [teaching, setTeaching] = useState<Shape | "new" | null>(null);
  const setShapes = (change: (shapes: Shape[]) => Shape[], undoLabel?: string) =>
    onChange((layout) => ({ ...layout, draw: { ...layout.draw, shapes: change(layout.draw.shapes) } }), undoLabel);

  return (
    <>
      <PanelTitle title="Shapes to draw" on={enabled}
        onToggle={(enabled) => onChange((layout) => ({ ...layout, draw: { ...layout.draw, enabled } }))} />
      {!enabled ? <p className="muted">Off. The middle works as it normally does.</p> : (
        <>
          <ul className="items">
            {shapes.map((shape) => (
              <li key={shape.id}>
                <button className="sample" title="Show it again" aria-label={`Teach ${shape.name} again`} onClick={() => setTeaching(shape)}>
                  <StrokeThumb points={shape.samples[0]} size={32} />
                </button>
                <input aria-label="Name" className="name" value={shape.name} maxLength={24}
                  onChange={(e) => setShapes((shapes) => shapes.map((s) => (s.id === shape.id ? { ...s, name: e.target.value } : s)))} />
                <ActionPicker label={`Action for ${shape.name}`} action={shape.action}
                  onChange={(action) => setShapes((shapes) => shapes.map((s) => (s.id === shape.id ? { ...s, action } : s)))} />
                <div className="row end">
                  <button className="icon" aria-label={`Remove ${shape.name}`}
                    onClick={() => setShapes((shapes) => shapes.filter((s) => s.id !== shape.id), `Removed ${shape.name}.`)}><Trash2 size={14} /></button>
                </div>
              </li>
            ))}
          </ul>
          {shapes.length === 0 && <p className="muted">No shapes yet, so the middle works as it normally does.</p>}
          <button onClick={() => setTeaching("new")}><Plus size={14} aria-hidden /> Teach a Shape</button>
        </>
      )}
      {teaching && (
        <TeachShape hold={hold} shape={teaching === "new" ? null : teaching}
          others={shapes.filter((s) => teaching === "new" || s.id !== teaching.id)}
          onClose={() => setTeaching(null)}
          onSave={(shape) => {
            setShapes((shapes) => shapes.some((s) => s.id === shape.id)
              ? shapes.map((s) => (s.id === shape.id ? shape : s))
              : [...shapes, shape]);
            setTeaching(null);
          }} />
      )}
    </>
  );
}
