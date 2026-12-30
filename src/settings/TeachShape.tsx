import { X } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { actionLabel } from "../actions";
import { api, listen } from "../api";
import { StrokeThumb } from "../Stroke";
import type { Action, Point, Shape } from "../types";
import { ActionPicker } from "./ActionPicker";
import { Dialog, Row } from "./controls";

const NEEDED = 3;
const MOST = 8;

/** Learns a shape from a few examples, drawn on the trackpad or in the box. */
export function TeachShape({ shape, others, hold, onSave, onClose }: {
  shape: Shape | null; others: Shape[]; hold: string;
  onSave: (shape: Shape) => void; onClose: () => void;
}) {
  const [samples, setSamples] = useState<Point[][]>(shape?.samples ?? []);
  const [name, setName] = useState(shape?.name ?? "");
  const [action, setAction] = useState<Action>(shape?.action ?? { type: "missionControl" });
  const [clash, setClash] = useState<string | null>(null);
  const [note, setNote] = useState("");
  const latest = useRef(samples);
  latest.current = samples;
  const needed = Math.min(NEEDED, shape?.samples.length ?? NEEDED);
  const left = needed - samples.length;

  const change = useCallback(async (next: Point[][]) => {
    const check = await api.checkShape(next, others);
    if (check.tooShort) {
      setNote("That was too short to use. Draw it a little bigger.");
      return;
    }
    setNote("");
    setSamples(next);
    setClash(next.length ? check.clash : null);
  }, [others]);

  const add = useCallback((points: Point[]) => {
    if (latest.current.length < MOST) void change([...latest.current, points]);
  }, [change]);

  useEffect(() => {
    void api.setTeaching(true);
    return () => void api.setTeaching(false);
  }, []);
  useEffect(() => listen<{ points: Point[] }>("taught", ({ points }) => add(points)), [add]);

  return (
    <Dialog title={shape ? `Show ${shape.name} again` : "Teach a shape"} onClose={onClose}>
      <p className="muted">
        Hold {hold} and draw on your trackpad with one finger, in one stroke. Or drag in the box.
        The direction you draw in counts.
      </p>
      <SketchBox onStroke={add} prompt={left > 0
        ? samples.length === 0 ? `Draw it ${needed} times` : `${left} more`
        : samples.length < MOST ? "Done. More examples make it surer." : "That’s plenty."} />
      <ul className="samples" aria-label="Examples">
        {samples.map((points, index) => (
          <li key={index}>
            <StrokeThumb points={points} size={40} />
            <button className="icon" aria-label={`Remove example ${index + 1}`}
              onClick={() => void change(samples.filter((_, i) => i !== index))}><X size={12} /></button>
          </li>
        ))}
        {Array.from({ length: Math.max(0, left) }, (_, i) => <li key={`empty${i}`} className="blank" />)}
      </ul>
      <p className="error" role="status">
        {note || (clash && `This is too close to ${clash}, so neither would be sure to work. Try a different shape.`)}
      </p>
      <Row label="Name">
        <input value={name} aria-label="Name" maxLength={24} placeholder={actionLabel(action)} onChange={(e) => setName(e.target.value)} />
      </Row>
      <Row label="Drawing it runs">
        <ActionPicker label="Drawing it runs" action={action} onChange={setAction} />
      </Row>
      <div className="row buttons">
        <button onClick={onClose}>Cancel</button>
        <button className="primary" disabled={left > 0 || clash !== null}
          onClick={() => onSave({ id: shape?.id ?? crypto.randomUUID(), name: name.trim() || actionLabel(action), action, samples })}>
          Save Shape
        </button>
      </div>
    </Dialog>
  );
}

/** The same proportions as a trackpad, so shapes match either way. */
function SketchBox({ prompt, onStroke }: { prompt: string; onStroke: (points: Point[]) => void }) {
  const [points, setPoints] = useState<Point[]>([]);
  const drawing = useRef<Point[] | null>(null);
  const at = (event: React.PointerEvent): Point => {
    const box = event.currentTarget.getBoundingClientRect();
    return [(event.clientX - box.left) / box.width, (event.clientY - box.top) / box.width];
  };
  const finish = () => {
    const stroke = drawing.current;
    drawing.current = null;
    setPoints([]);
    if (stroke && stroke.length > 1) onStroke(stroke);
  };
  return (
    <div className="sketch"
      onPointerDown={(e) => {
        e.currentTarget.setPointerCapture(e.pointerId);
        drawing.current = [at(e)];
        setPoints(drawing.current);
      }}
      onPointerMove={(e) => {
        if (!drawing.current) return;
        drawing.current = [...drawing.current, at(e)];
        setPoints(drawing.current);
      }}
      onPointerUp={finish} onPointerCancel={finish}>
      <svg viewBox="0 0 1 0.65" aria-hidden><polyline points={points.map((p) => p.join(",")).join(" ")} /></svg>
      {points.length === 0 && <span>{prompt}</span>}
    </div>
  );
}
