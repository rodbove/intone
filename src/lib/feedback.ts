import type { Phase } from "./engine";

export const GOOD = "#4ade80";
export const WARN = "#facc15";
export const BAD = "#f87171";

export function phaseFeedback(phase: Phase | undefined, target: number | null, showName = true, playedName?: string) {
  switch (phase?.kind) {
    case "holding":
      return { text: "In tune", color: GOOD };
    case "outOfTune": {
      const c = phase.cents;
      return {
        text: `${c > 0 ? "Sharp, go down" : "Flat, go up"} (${c > 0 ? "+" : ""}${c.toFixed(0)}¢)`,
        color: WARN,
      };
    }
    case "wrongNote": {
      const hint = target !== null && phase.played < target ? "go higher" : "go lower";
      const what = showName && playedName ? `That's ${playedName}` : "Wrong note";
      return { text: `${what}, ${hint}`, color: BAD };
    }
    case "listening":
      return { text: "Play", color: undefined };
    default:
      return { text: "", color: undefined };
  }
}

export function ratioColor(ratio: number) {
  return ratio >= 0.7 ? GOOD : ratio >= 0.4 ? WARN : BAD;
}

export function signed(n: number, digits = 0) {
  return `${n > 0 ? "+" : ""}${n.toFixed(digits)}`;
}
