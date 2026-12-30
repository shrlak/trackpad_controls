import type { Point } from "./types";

/** A drawn stroke, scaled to fit, with a dot where it begins. */
export function StrokeThumb({ points, size }: { points: Point[]; size: number }) {
  if (points.length === 0) return null;
  const xs = points.map((p) => p[0]);
  const ys = points.map((p) => p[1]);
  const [left, top] = [Math.min(...xs), Math.min(...ys)];
  const [width, height] = [Math.max(...xs) - left, Math.max(...ys) - top];
  const scale = 76 / Math.max(width, height, 0.001);
  const place = ([x, y]: Point): Point => [
    50 + (x - left - width / 2) * scale,
    50 + (y - top - height / 2) * scale,
  ];
  const drawn = points.map(place);
  return (
    <svg className="thumb" width={size} height={size} viewBox="0 0 100 100" aria-hidden>
      <polyline points={drawn.map((p) => p.join(",")).join(" ")} />
      <circle cx={drawn[0][0]} cy={drawn[0][1]} r="8" />
    </svg>
  );
}
