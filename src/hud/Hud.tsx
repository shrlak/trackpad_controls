import { ChevronDown, ChevronLeft, ChevronRight, ChevronUp } from "lucide-react";
import { useEffect, useReducer, useState } from "react";
import { actionIcon, sliderIcon, sliderLabel } from "../actions";
import { listen } from "../api";
import { StrokeThumb } from "../Stroke";
import type { HudEvent } from "../types";
import { initial, reduce, type HudState, type Showing } from "./state";

const FADE_AFTER = 650;
/** Long enough that using the key for a normal shortcut doesn't flash the pad. */
const PAD_DELAY = 180;

export function Hud() {
  const [state, dispatch] = useReducer(reduce, initial);
  useEffect(() => listen<HudEvent>("hud", dispatch), []);

  const faded = useDelay(state.done, state.showing, state.held ? FADE_AFTER : 250);
  const settled = useDelay(state.held, state.layout, PAD_DELAY);
  const full = state.fullPad && state.layout && state.geometry;

  return (
    <div className={`hud ${state.anchor}`}>
      {full && (
        <div className={state.held && settled ? "fade in" : "fade"}><FullPad state={state} /></div>
      )}
      {state.showing && (!full || state.showing.kind === "fired") && (
        <div className={`${faded ? "fade" : "fade in"} ${full ? "over" : ""}`}><Bubble state={state} showing={state.showing} /></div>
      )}
    </div>
  );
}

/** True once `on` has held for a while. Starts over when `subject` changes. */
function useDelay(on: boolean, subject: unknown, delay: number) {
  const [passed, setPassed] = useState(false);
  useEffect(() => {
    setPassed(false);
    if (!on) return;
    const timer = setTimeout(() => setPassed(true), delay);
    return () => clearTimeout(timer);
  }, [on, subject, delay]);
  return passed;
}

function Bubble({ state, showing }: { state: HudState; showing: Showing }) {
  switch (showing.kind) {
    case "slider": {
      const Icon = sliderIcon(showing.action);
      if (showing.level !== null) {
        return (
          <div className="bubble level">
            <Icon size={20} />
            <div className="bar"><i style={{ width: `${showing.level * 100}%` }} /></div>
            <b>{Math.round(showing.level * 100)}</b>
          </div>
        );
      }
      const Arrow = showing.edge === "bottom"
        ? showing.up ? ChevronRight : ChevronLeft
        : showing.up ? ChevronUp : ChevronDown;
      return (
        <div className="bubble">
          <Icon size={20} /><span>{sliderLabel(showing.action)}</span>
          {showing.steps > 0 && <Arrow key={showing.steps} className="nudge" size={18} />}
        </div>
      );
    }
    case "buttons":
      return (
        <div className="bubble buttons" style={{ width: state.layout!.top.buttons.length * 92 }}>
          {state.layout!.top.buttons.map((button, index) => {
            const Icon = actionIcon(button.action);
            return (
              <span key={button.id} className={index === showing.index ? "on" : ""} style={{ flexGrow: button.width }}>
                <Icon size={18} /><small>{button.label}</small>
              </span>
            );
          })}
        </div>
      );
    case "stroke":
      return (
        <div className={showing.failed ? "bubble sketch failed" : "bubble sketch"}>
          <StrokeThumb points={showing.points} size={92} />
          {showing.failed && <span>No match</span>}
        </div>
      );
    case "fired": {
      const Icon = actionIcon(showing.action);
      return <div className="bubble"><Icon size={20} /><span>{showing.label}</span></div>;
    }
  }
}

function FullPad({ state: { layout, geometry, showing } }: { state: HudState }) {
  if (!layout || !geometry) return null;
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
    </div>
  );
}
