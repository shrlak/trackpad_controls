import { expect, it } from "vitest";
import { isFor } from "./templates";
import type { Template } from "./types";

const template = (name: string, id: string) => ({ name, category: "apps", apps: [id] }) as Template;
const matlab = template("MATLAB", "com.mathworks.matlab");
const fusion = template("Autodesk Fusion", "com.autodesk.fusion360");

it("finds an app's template by id, or by name without the version", () => {
  expect(isFor(matlab, { name: "Anything", bundleId: "com.mathworks.matlab" })).toBe(true);
  expect(isFor(matlab, { name: "MATLAB_R2026b", bundleId: "other" })).toBe(true);
  expect(isFor(fusion, { name: "Autodesk Fusion 360", bundleId: "com.autodesk.edu.fusion360" })).toBe(true);
});

it("doesn't match other apps or the layout for everything", () => {
  expect(isFor(fusion, { name: "VMware Fusion", bundleId: "com.vmware.fusion" })).toBe(false);
  expect(isFor(matlab, { name: "MATLAB", bundleId: null })).toBe(false);
});
