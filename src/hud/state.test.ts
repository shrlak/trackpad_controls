import { describe, expect, it } from "vitest";
import type { HudEvent, Layout } from "../types";
import { initial, reduce } from "./state";

const armed: HudEvent = {
  type: "armed", layout: { id: "a" } as Layout, geometry: { side: 0.1, top: 0.2, bottom: 0.1 }, fullPad: false, anchor: "bottom",
};
const play = (...events: HudEvent[]) => [armed, ...events].reduce(reduce, initial);

describe("the indicator", () => {
  it("shows nothing until something happens", () => {
    expect(play()).toMatchObject({ held: true, showing: null });
  });
  it("follows a slider, then lets it fade", () => {
    const slider: HudEvent = { type: "slider", edge: "right", action: { type: "volume" }, level: 0.2 };
    expect(play(slider, { type: "level", edge: "right", level: 0.5 })).toMatchObject({ showing: { level: 0.5 }, done: false });
    expect(play(slider, { type: "sliderEnded" })).toMatchObject({ showing: { level: 0.2 }, done: true });
  });
  it("starts each stroke afresh", () => {
    const point = (x: number, first: boolean): HudEvent => ({ type: "point", point: [x, 0], first });
    const state = play(point(1, true), point(2, false), { type: "unmatched" }, point(3, true));
    expect(state.showing).toEqual({ kind: "stroke", failed: false, points: [[3, 0]] });
  });
  it("clears a button the finger slid off, but not what a button did", () => {
    expect(play({ type: "button", index: 1 }, { type: "button", index: null }).showing).toBeNull();
    const fired = play({ type: "button", index: 1 }, { type: "button", index: null }, { type: "fired", label: "Play", action: { type: "playPause" } }, { type: "disarmed" });
    expect(fired).toMatchObject({ held: false, done: true, showing: { kind: "fired", label: "Play" } });
  });
  it("forgets the last gesture when the key is held again", () => {
    expect(play({ type: "button", index: 0 }, { type: "disarmed" }, armed).showing).toBeNull();
  });
});
