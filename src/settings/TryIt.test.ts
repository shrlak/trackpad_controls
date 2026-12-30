import { describe as group, expect, it } from "vitest";
import { initial } from "../hud/state";
import { describe } from "./TryIt";

const finger = (resting: boolean) => ({ point: [0.5, 0.3] as [number, number], resting });

group("what Try It says", () => {
  it("asks for the key first", () => {
    expect(describe(initial, [], "right ⌘").title).toBe("Hold right ⌘");
  });
  it("tells a resting thumb from two fingers", () => {
    const held = { ...initial, held: true };
    expect(describe(held, [], "").title).toBe("Ready");
    expect(describe(held, [finger(true)], "").title).toBe("Resting thumb");
    expect(describe(held, [finger(false), finger(false)], "").title).toBe("Two fingers");
  });
  it("says what would have run", () => {
    const fired = { kind: "fired", label: "Reload", action: { type: "reload" } } as const;
    expect(describe({ ...initial, held: true, done: true, showing: fired }, [], "")).toEqual({
      title: "Reload", detail: "Would run Reload.",
    });
  });
});
