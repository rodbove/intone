import { CentsMeter } from "../components/CentsMeter";
import { PitchHistory } from "../components/PitchHistory";
import { Staff } from "../components/Staff";
import { INSTRUMENTS, type AudioFrame, type Settings } from "../lib/engine";
import { useLastNote } from "../hooks/useLastNote";

function steadinessLabel(spread: number) {
  if (spread < 3) return "very steady";
  if (spread < 6) return "steady";
  if (spread < 12) return "wobbly";
  return "unstable";
}

export function FreePlay({ frame, settings }: { frame: AudioFrame | null; settings: Settings }) {
  const last = useLastNote(frame);
  const active = frame?.written != null;
  const instrument = INSTRUMENTS.find((i) => i.value === settings.instrument)!;
  const historyCents = frame?.frequency != null ? (frame?.cents ?? null) : null;
  const hz =
    frame?.midi != null && frame.cents != null
      ? settings.a4 * Math.pow(2, (frame.midi + frame.cents / 100 - 69) / 12)
      : null;

  return (
    <div className="free">
      <div className="free__main">
        <div className={`note-name ${active ? "" : "note-name--idle"}`}>{last?.written?.name ?? "–"}</div>
        <div className="note-sub">
          {last
            ? settings.instrument === "concert"
              ? hz
                ? `${hz.toFixed(2)} Hz`
                : ""
              : `Written for ${instrument.label} · sounds ${last.concert?.name} (concert)${hz ? ` · ${hz.toFixed(2)} Hz` : ""}`
            : "Play a note"}
        </div>
        <CentsMeter cents={active ? frame!.cents : null} />
        <div className="note-sub">
          {active && frame?.steadiness
            ? `Last 2 s: avg ${frame.steadiness.meanCents >= 0 ? "+" : ""}${frame.steadiness.meanCents.toFixed(1)}¢, spread ±${frame.steadiness.spreadCents.toFixed(1)}¢ (${steadinessLabel(frame.steadiness.spreadCents)})`
            : " "}
        </div>
        <div className="free__history">
          <span className="caption">Pitch stability (last 5 s, cents from nearest note)</span>
          <PitchHistory cents={historyCents} tick={frame} />
        </div>
      </div>
      <div className="free__staff">
        <Staff notes={last?.written ? [{ note: last.written, color: active ? undefined : "#6b6f76" }] : []} />
      </div>
    </div>
  );
}
