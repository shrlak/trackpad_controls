import { useEffect, useReducer, useState } from "react";
import { actionLabel, sliderLabel } from "../actions";
import { api, listen } from "../api";
import { FullPad } from "../hud/FullPad";
import { initial, reduce, type HudState } from "../hud/state";
import type { Config, Finger, Geometry, HudEvent, Layout } from "../types";
import { Dialog, useWhileInFront } from "./controls";
import { FeelRows } from "./FeelRows";
import type { Update } from "./useConfig";

/** Shows what the app makes of each touch, without running anything. */
export function TryIt({ layout, geometry, hold, config, update, onClose }: {
  layout: Layout; geometry: Geometry; hold: string; config: Config; update: Update; onClose: () => void;
}) {
  const [state, dispatch] = useReducer(reduce, initial);
  const [fingers, setFingers] = useState<Finger[]>([]);
  useWhileInFront((on) => {
    void api.setTrying(on ? layout.id : null);
    setFingers([]);
  });
  useEffect(() => listen<HudEvent>("try", dispatch), []);
  useEffect(() => listen<Finger[]>("fingers", setFingers), []);

  const { title, detail } = describe(state, fingers, hold);
  return (
    <Dialog title="Try it" onClose={onClose}>
      <p className="muted">Touch your trackpad to see how it’s read. Nothing runs while this is open.</p>
      <div className="try"><FullPad layout={layout} geometry={geometry} showing={state.showing} fingers={fingers} /></div>
      <div className="reading" role="status"><b>{title}</b><span className="muted">{detail}</span></div>
      <FeelRows config={config} set={(change) => update((config) => ({ ...config, ...change }))} />
      <div className="row buttons"><button className="primary" onClick={onClose}>Done</button></div>
    </Dialog>
  );
}

const EDGES = { left: "Left edge", right: "Right edge", bottom: "Bottom edge" };

export function describe(
  { held, showing, layout, done }: Pick<HudState, "held" | "showing" | "layout" | "done">,
  fingers: Finger[],
  hold: string,
): { title: string; detail: string } {
  if (showing?.kind === "slider") {
    const level = showing.level === null
      ? `${showing.steps} ${showing.steps === 1 ? "step" : "steps"}`
      : `${Math.round(showing.level * 100)}%`;
    return { title: `${EDGES[showing.edge]}: ${sliderLabel(showing.action)}`, detail: showing.action.type === "scroll" ? "" : level };
  }
  if (showing?.kind === "buttons") {
    const button = layout?.top.buttons[showing.index];
    return { title: `Button: ${button?.label ?? ""}`, detail: "Lift to press it. Slide off the row to cancel." };
  }
  if (showing?.kind === "stroke") {
    return showing.failed
      ? { title: "No match", detail: "Draw it bigger or more like the example, or teach it again." }
      : { title: "Drawing…", detail: "Lift to finish." };
  }
  if (showing?.kind === "fired") {
    return { title: showing.label, detail: `Would run ${actionLabel(showing.action)}.` };
  }
  if (!held || done) {
    return { title: `Hold ${hold}`, detail: "Hold it first, then touch with one finger." };
  }
  const active = fingers.filter((finger) => !finger.resting).length;
  if (active > 1) return { title: "Two fingers", detail: "That’s the Mac’s, for scrolling and zooming." };
  if (fingers.length > active) return { title: "Resting thumb", detail: "It’s ignored. Use another finger." };
  return { title: "Ready", detail: "Slide an edge, tap a button or draw a shape." };
}
