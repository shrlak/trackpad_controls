import type { Action, Edge, Geometry, HudEvent, Layout, Point, SliderAction } from "../types";

export type Showing =
  | { kind: "slider"; edge: Edge; action: SliderAction; level: number | null; steps: number; up: boolean }
  | { kind: "buttons"; index: number }
  | { kind: "stroke"; points: Point[]; failed: boolean }
  | { kind: "fired"; label: string; action: Action };

export interface HudState {
  layout: Layout | null;
  geometry: Geometry | null;
  fullPad: boolean;
  anchor: "top" | "bottom";
  held: boolean;
  /** `done` means it's on its way out. */
  showing: Showing | null;
  done: boolean;
}

export const initial: HudState = {
  layout: null, geometry: null, fullPad: false, anchor: "bottom", held: false, showing: null, done: false,
};

export function reduce(state: HudState, event: HudEvent): HudState {
  const { showing } = state;
  switch (event.type) {
    case "armed":
      return { ...initial, held: true, layout: event.layout, geometry: event.geometry, fullPad: event.fullPad, anchor: event.anchor };
    case "disarmed":
      return { ...state, held: false, done: true };
    case "slider":
      return { ...state, done: false, showing: { kind: "slider", edge: event.edge, action: event.action, level: event.level, steps: 0, up: true } };
    case "level":
      return showing?.kind === "slider" ? { ...state, showing: { ...showing, level: event.level } } : state;
    case "step":
      return showing?.kind === "slider" ? { ...state, showing: { ...showing, steps: showing.steps + 1, up: event.up } } : state;
    case "sliderEnded":
      return { ...state, done: true };
    case "button":
      if (event.index !== null) return { ...state, done: false, showing: { kind: "buttons", index: event.index } };
      return showing?.kind === "buttons" ? { ...state, showing: null } : state;
    case "fired":
      return { ...state, done: true, showing: { kind: "fired", label: event.label, action: event.action } };
    case "point":
      return {
        ...state, done: false,
        showing: { kind: "stroke", failed: false, points: event.first || showing?.kind !== "stroke" ? [event.point] : [...showing.points, event.point] },
      };
    case "unmatched":
      return showing?.kind === "stroke" ? { ...state, done: true, showing: { ...showing, failed: true } } : state;
    case "cancelled":
      return { ...state, showing: null };
  }
}
