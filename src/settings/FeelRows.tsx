import type { Config } from "../types";
import { Row, Select } from "./controls";

export function FeelRows({ config, set }: { config: Config; set: (change: Partial<Config>) => void }) {
  return (
    <>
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
    </>
  );
}
