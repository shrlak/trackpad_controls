import { Pencil } from "lucide-react";
import { actionIcon, sliderIcon, sliderLabel } from "../actions";
import { StrokeThumb } from "../Stroke";
import type { Edge, Geometry, Layout } from "../types";

export type Part = Edge | "top" | "draw";

export const PART_NAMES: Record<Part, string> = {
  left: "Left edge", right: "Right edge", bottom: "Bottom edge", top: "Buttons", draw: "Drawing",
};

/** The trackpad, drawn to scale. Clicking a part picks it for editing. */
export function Pad({ layout, geometry, selected, onSelect }: {
  layout: Layout; geometry: Geometry; selected: Part; onSelect: (part: Part) => void;
}) {
  const percent = (value: number) => `${value * 100}%`;
  const topOn = layout.top.enabled && layout.top.buttons.length > 0;

  const part = (name: Part, on: boolean, style: React.CSSProperties, title: string, children: React.ReactNode) => (
    <button key={name} className={`part ${name} ${on ? "" : "off"}`} style={style} title={title}
      aria-label={`${PART_NAMES[name]}: ${on ? title : "off"}`} aria-pressed={selected === name}
      onClick={() => onSelect(name)}>
      {children}
    </button>
  );

  const edge = (name: Edge, style: React.CSSProperties) => {
    const slider = layout[name];
    const Icon = sliderIcon(slider.action);
    return part(name, slider.enabled, style, sliderLabel(slider.action),
      slider.enabled ? <><i className="track" /><Icon size={17} aria-hidden /></> : <span>Off</span>);
  };

  return (
    <div className="pad" style={{ gridTemplate:
      `${percent(geometry.top)} 1fr ${percent(geometry.bottom)} / ${percent(geometry.side)} 1fr ${percent(geometry.side)}` }}>
      {part("top", topOn, { gridArea: "1 / 1 / 2 / 4" }, "Buttons", topOn
        ? layout.top.buttons.map((button) => {
            const Icon = actionIcon(button.action);
            return (
              <span key={button.id} className="key" style={{ flexGrow: button.width }}>
                <Icon size={15} aria-hidden /><small>{button.label}</small>
              </span>
            );
          })
        : <span>Off</span>)}
      {edge("left", { gridArea: "2 / 1 / 4 / 2" })}
      {edge("right", { gridArea: "2 / 3 / 4 / 4" })}
      {part("draw", layout.draw.enabled && layout.draw.shapes.length > 0, { gridArea: "2 / 2 / 3 / 3" }, "Shapes to draw",
        layout.draw.enabled && layout.draw.shapes.length > 0
          ? layout.draw.shapes.map((shape) => (
              <span key={shape.id} className="shape">
                <StrokeThumb points={shape.samples[0]} size={44} /><small>{shape.name}</small>
              </span>
            ))
          : <span className="empty"><Pencil size={18} aria-hidden />{layout.draw.enabled ? "No shapes yet" : "Off"}</span>)}
      {edge("bottom", { gridArea: "3 / 2 / 4 / 3" })}
    </div>
  );
}
