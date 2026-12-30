import { describe, expect, it } from "vitest";
import {
  actionLabel, comboFromEvent, comboLabel, holdLabel, permissionName, sliderLabel,
} from "./actions";
import fixture from "./dev/fixture.json";
import type { Template } from "./types";

const press = (key: string, code: string, held: Partial<Record<"metaKey" | "altKey" | "ctrlKey" | "shiftKey", boolean>> = {}) =>
  comboFromEvent({ key, code, metaKey: false, altKey: false, ctrlKey: false, shiftKey: false, ...held });

describe("recording shortcuts", () => {
  it("ignores modifiers on their own", () => {
    expect(press("Meta", "MetaLeft", { metaKey: true })).toBeNull();
  });
  it("names keys the way the core does", () => {
    expect(press("ArrowUp", "ArrowUp")?.key).toBe("up");
    expect(press(" ", "Space")?.key).toBe("space");
    expect(press("F5", "F5")?.key).toBe("f5");
  });
  it("undoes what Shift and Option do to the character", () => {
    expect(press("T", "KeyT", { metaKey: true, shiftKey: true })).toMatchObject({ key: "t", shift: true });
    expect(press("$", "Digit4", { metaKey: true, shiftKey: true })?.key).toBe("4");
    expect(press("ƒ", "KeyF", { altKey: true })?.key).toBe("f");
  });
  it("keeps the typed letter on other keyboard layouts", () => {
    // Z on a German keyboard sits where Y is on a US one.
    expect(press("z", "KeyY", { metaKey: true })?.key).toBe("z");
  });
});

describe("labels", () => {
  it("writes combinations in Apple's order", () => {
    expect(comboLabel({ key: "t", cmd: true, opt: true, ctrl: true, shift: true })).toBe("⌃⌥⇧⌘T");
  });
  it("describes hold keys", () => {
    expect(holdLabel([{ modifier: "command", side: "right" }])).toBe("right ⌘");
    expect(holdLabel([{ modifier: "control", side: "left" }, { modifier: "fn", side: "either" }])).toBe("left ⌃ + fn");
  });
  it("has a label for everything the templates use", () => {
    for (const { layout } of fixture.templates as unknown as Template[]) {
      for (const edge of ["left", "right", "bottom"] as const) {
        expect(sliderLabel(layout[edge].action)).toBeTruthy();
      }
      for (const item of [...layout.top.buttons, ...layout.draw.shapes]) {
        expect(actionLabel(item.action)).toBeTruthy();
      }
    }
  });
  it("follows Apple's names for the permission", () => {
    expect(permissionName([26, 4])).toBe("Accessibility");
    expect(permissionName([27, 1])).toBe("Device Control and Data Access");
    expect(permissionName([27, 3])).toBe("System & App Protection Override");
  });
});
