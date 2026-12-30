import { ChevronDown, ChevronLeft, ChevronRight, ChevronUp } from "lucide-react";
import { useEffect, useReducer, useState } from "react";
import { actionIcon, sliderIcon, sliderLabel } from "../actions";
import { listen } from "../api";
import { StrokeThumb } from "../Stroke";
import type { HudEvent } from "../types";
import { FullPad } from "./FullPad";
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
        <div className={state.held && settled ? "fade in" : "fade"}><FullPad layout={state.layout!} geometry={state.geometry!} showing={state.showing} /></div>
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
