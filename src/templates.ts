import type { Template } from "./types";

/** Drops the version from names like "MATLAB_R2026b" and "Autodesk Fusion 360". */
const plain = (name: string) => name.replace(/[ _]+(v|R)?\d[\w.]*$/i, "").toLowerCase();

/** Whether a template was made for this app. Some apps change their bundle id
 *  between versions or editions, so the name counts too. */
export function isFor(template: Template, app: { name: string; bundleId: string | null }): boolean {
  if (!app.bundleId || template.category !== "apps") return false;
  return template.apps.includes(app.bundleId) || plain(template.name) === plain(app.name);
}
