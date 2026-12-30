import { useState } from "react";
import { api } from "../api";
import { holdLabel } from "../actions";
import type { Config, Modifier, Side } from "../types";
import { Row, Select, Switch } from "./controls";
import type { Update } from "./useConfig";

const MODIFIERS: [Modifier, string][] = [
  ["command", "⌘ Command"], ["option", "⌥ Option"], ["control", "⌃ Control"], ["shift", "⇧ Shift"], ["fn", "fn"],
];

export function General({ config, update, launchAtLogin }: {
  config: Config; update: Update; launchAtLogin: boolean;
}) {
  const [login, setLogin] = useState(launchAtLogin);
  const [error, setError] = useState<string | null>(null);
  const set = (change: Partial<Config>) => update((config) => ({ ...config, ...change }));

  const setKey = (modifier: Modifier, side: Side | "off") => set({
    holdKeys: MODIFIERS.flatMap(([name]) => {
      const current = config.holdKeys.find((key) => key.modifier === name);
      if (name !== modifier) return current ?? [];
      return side === "off" ? [] : { modifier, side };
    }),
  });

  const changeLogin = async (on: boolean) => {
    setLogin(on);
    setError(null);
    try {
      await api.setLaunchAtLogin(on);
    } catch (reason) {
      setLogin(!on);
      setError(`Couldn’t change this: ${reason}`);
    }
  };

  return (
    <>
      <header><div><h1>General</h1></div></header>
      <section className="card">
        <h2>Key to hold</h2>
        <p className="muted">
          Now {holdLabel(config.holdKeys)}. Pick more than one, and they have to be held together.
        </p>
        {MODIFIERS.map(([modifier, name]) => {
          const current = config.holdKeys.find((key) => key.modifier === modifier);
          const last = current && config.holdKeys.length === 1;
          const options: [Side | "off", string][] = modifier === "fn"
            ? [["off", "Not used"], ["either", "Hold"]]
            : [["off", "Not used"], ["left", "Left"], ["right", "Right"], ["either", "Either side"]];
          return (
            <Row key={modifier} label={name}>
              <Select label={name} value={current?.side ?? "off"} onChange={(side) => setKey(modifier, side)}
                options={options.filter(([side]) => side !== "off" || !last)} />
            </Row>
          );
        })}
      </section>
      <section className="card">
        <h2>Feel</h2>
        <Row label="Edge size" hint="How far in from the side an edge reaches.">
          <Select label="Edge size" value={config.edgeSize} onChange={(edgeSize) => set({ edgeSize })}
            options={[["narrow", "Narrow"], ["regular", "Regular"], ["wide", "Wide"]]} />
        </Row>
        <Row label="Slider speed">
          <span className="muted">Slow</span>
          <input type="range" aria-label="Slider speed" min={0.5} max={2} step={0.1} value={config.sliderSpeed}
            onChange={(e) => set({ sliderSpeed: Number(e.target.value) })} />
          <span className="muted">Fast</span>
        </Row>
        <Row label="Ticks" hint="A light tap in the trackpad for each step.">
          <Switch label="Ticks" hideLabel checked={config.haptics} onChange={(haptics) => set({ haptics })} />
        </Row>
      </section>
      <section className="card">
        <h2>On screen</h2>
        <Row label="Show">
          <Select label="Show" value={config.indicatorMode} onChange={(indicatorMode) => set({ indicatorMode })}
            options={[["minimal", "What I’m doing"], ["fullPad", "The whole pad"], ["off", "Nothing"]]} />
        </Row>
        {config.indicatorMode !== "off" && (
          <Row label="Where">
            <Select label="Where" value={config.indicatorPosition} onChange={(indicatorPosition) => set({ indicatorPosition })}
              options={[["bottom", "Bottom of the screen"], ["pointer", "Beside the pointer"]]} />
          </Row>
        )}
        <Row label="Open at login">
          <Switch label="Open at login" hideLabel checked={login} onChange={(on) => void changeLogin(on)} />
        </Row>
        {error && <p className="error" role="alert">{error}</p>}
      </section>
    </>
  );
}
