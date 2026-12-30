import { actionIcon, sliderIcon } from "../actions";
import type { Finger, Geometry, Layout } from "../types";
import "./pad.css";
import type { Showing } from "./state";

/** Height over width, close to every trackpad Apple makes. */
const PAD_RATIO = 0.65;

/** The whole pad and whatever is happening on it. */
export function FullPad({ layout, geometry, showing, fingers = [] }: {
  layout: Layout; geometry: Geometry; showing: Showing | null; fingers?: Finger[];
}) {
  const percent = (value: number) => `${value * 100}%`;
  const topHeight = layout.top.enabled && layout.top.buttons.length ? geometry.top : 0;
  const edge = (name: "left" | "right" | "bottom", style: React.CSSProperties) => {
    if (!layout[name].enabled) return null;
    const Icon = sliderIcon(layout[name].action);
    const on = showing?.kind === "slider" && showing.edge === name;
    const level = on && showing.level !== null ? percent(showing.level) : "0%";
    return (
      <div className={`zone ${on ? "on" : ""}`} style={style}>
        <i className="fill" style={name === "bottom" ? { width: level, height: "100%" } : { height: level, width: "100%" }} />
        <Icon size={16} />
      </div>
    );
  };
  return (
    <div className="full">
      {topHeight > 0 && (
        <div className="keys" style={{ height: percent(topHeight) }}>
          {layout.top.buttons.map((button, index) => {
            const Icon = actionIcon(button.action);
            const on = showing?.kind === "buttons" && showing.index === index;
            return (
              <span key={button.id} className={`zone ${on ? "on" : ""}`} style={{ flexGrow: button.width }}>
                <Icon size={15} /><small>{button.label}</small>
              </span>
            );
          })}
        </div>
      )}
      {edge("left", { left: 0, top: percent(topHeight), bottom: 0, width: percent(geometry.side) })}
      {edge("right", { right: 0, top: percent(topHeight), bottom: 0, width: percent(geometry.side) })}
      {edge("bottom", { left: percent(geometry.side), right: percent(geometry.side), bottom: 0, height: percent(geometry.bottom) })}
      {showing?.kind === "stroke" && (
        <svg className={showing.failed ? "ink failed" : "ink"} viewBox="0 0 1 0.65">
          <polyline points={showing.points.map((p) => p.join(",")).join(" ")} />
        </svg>
      )}
      {fingers.map(({ point: [x, y], resting }, index) => (
        <i key={index} className={resting ? "finger resting" : "finger"}
          style={{ left: percent(x), top: percent(y / PAD_RATIO) }} />
      ))}
    </div>
  );
}
