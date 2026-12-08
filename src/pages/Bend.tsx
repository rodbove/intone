import { useEffect, useMemo } from "react";
import { BendGraph } from "../components/BendGraph";
import { BendMeter } from "../components/BendMeter";
import { Staff, type StaffNote } from "../components/Staff";
import { engine, type AudioFrame, type BendConfig, type BendKind, type CurveShape, type Settings, type Spelling } from "../lib/engine";
import { GOOD, ratioColor, signed } from "../lib/feedback";
import { noteLabel, noteRef } from "../lib/notes";

export type BendSettings = {
  kind: BendKind;
  shape: CurveShape;
  base: number;
  spelling: Spelling;
  depthCents: number;
  toleranceCents: number;
  holdSecs: number;
  reps: number;
};

export const DEFAULT_BEND: BendSettings = {
  kind: "bendReturn",
  shape: "ramp",
  base: 74,
  spelling: "flats",
  depthCents: 50,
  toleranceCents: 15,
  holdSecs: 1,
  reps: 5,
};

const RANGE = Array.from({ length: 32 }, (_, i) => 58 + i);
const KINDS: { value: BendKind; label: string; hold: number }[] = [
  { value: "bendReturn", label: "Bend and return", hold: 1 },
  { value: "hold", label: "Hold the bend", hold: 5 },
  { value: "follow", label: "Follow the line", hold: 1 },
];
const SHAPES: { value: CurveShape; label: string }[] = [
  { value: "ramp", label: "Ramp down and up" },
  { value: "wave", label: "Slow wave" },
  { value: "steps", label: "Steps" },
];
const DEPTHS = [
  { value: 25, label: "25¢ (eighth tone)" },
  { value: 50, label: "50¢ (quarter tone)" },
  { value: 75, label: "75¢" },
  { value: 100, label: "100¢ (semitone)" },
  { value: 150, label: "150¢" },
  { value: 200, label: "200¢ (whole tone)" },
];

type Props = {
  frame: AudioFrame | null;
  settings: Settings;
  config: BendSettings;
  onConfig: (patch: Partial<BendSettings>) => void;
};

function toConfig(c: BendSettings): BendConfig {
  return {
    base: noteRef(c.base, c.spelling),
    kind: c.kind,
    shape: c.shape,
    depthCents: c.depthCents,
    toleranceCents: c.toleranceCents,
    holdSecs: c.holdSecs,
    reps: c.reps,
  };
}

function secs(v: number | null) {
  return v === null ? "–" : `${v.toFixed(1)} s`;
}

export function Bend({ frame, settings, config: c, onConfig }: Props) {
  const view = frame?.bend;
  const running = view?.running ?? false;
  const bendConfig = useMemo(() => toConfig(c), [c]);
  const live = view && (running || view.phase.kind === "finished") ? view : null;
  const depth = live?.config.depthCents ?? c.depthCents;
  const tolerance = live?.config.toleranceCents ?? c.toleranceCents;
  const kind = live?.config.kind ?? c.kind;

  const toggle = () => (running ? engine.bendStop() : engine.bendStart(bendConfig));
  const hear = () => engine.bendReference(bendConfig);

  useEffect(() => () => void engine.bendStop(), []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const el = e.target as HTMLElement;
      if (["INPUT", "SELECT", "TEXTAREA"].includes(el.tagName) || e.metaKey || e.ctrlKey) return;
      if (e.code === "Space") {
        e.preventDefault();
        toggle();
      } else if (running && (e.key === "s" || e.key === "ArrowRight")) {
        engine.bendSkip();
      } else if (e.key === "h") {
        hear();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  const baseName = live?.base.name ?? noteLabel(c.base, settings.naming, c.spelling);
  const bendName = live?.bendNote?.name;
  const phase = live?.phase;
  let instruction = "Press Start";
  let progress = 0;
  switch (phase?.kind) {
    case "anchor":
      instruction = `Play ${baseName} in tune`;
      progress = phase.progress;
      break;
    case "bend":
      instruction = `Bend down ${depth}¢${bendName ? ` to ${bendName}` : ""}${phase.progress > 0 ? ", hold it" : ""}`;
      progress = phase.progress;
      break;
    case "return":
      instruction = `Back up to ${baseName}`;
      progress = phase.progress;
      break;
    case "sustain":
      instruction = "Hold the bend steady";
      progress = phase.progress;
      break;
    case "follow":
      instruction = "Follow the blue line";
      progress = phase.progress;
      break;
    case "rest":
      instruction = "Rest";
      break;
    case "finished":
      instruction = "Done";
      progress = 1;
      break;
  }

  const cents = running ? (live?.cents ?? null) : null;
  const target = running && phase?.kind !== "rest" ? (live?.target ?? 0) : null;
  const inBand = cents !== null && target !== null && Math.abs(cents - target) <= tolerance;

  const staffNote = (midi: number, spelling: Spelling) => {
    const r = noteRef(midi, spelling);
    return { ...r, staffPosition: r.octave * 7 + r.letter - 30 };
  };
  const semis = depth / 100;
  const idleBend = Number.isInteger(semis) && semis >= 1 ? staffNote(c.base - semis, "flats") : null;
  const staffNotes: StaffNote[] = [{ note: live?.base ?? staffNote(c.base, c.spelling), caption: "start" }];
  const bendTo = live ? live.bendNote : idleBend;
  if (bendTo) staffNotes.push({ note: bendTo, caption: "bend to", color: "#60a5fa" });

  const results = live?.results ?? [];
  const reps = live?.config.reps ?? c.reps;

  return (
    <div className="drill">
      <aside className="practice__side drill__side">
        <fieldset className="box" disabled={running}>
          <legend>Exercise</legend>
          <label className="form-row">
            <span>Type</span>
            <select
              value={c.kind}
              onChange={(e) => {
                const k = KINDS.find((x) => x.value === e.target.value)!;
                onConfig({ kind: k.value, holdSecs: k.hold });
              }}
            >
              {KINDS.map((k) => (
                <option key={k.value} value={k.value}>
                  {k.label}
                </option>
              ))}
            </select>
          </label>
          {c.kind === "follow" && (
            <label className="form-row">
              <span>Line</span>
              <select value={c.shape} onChange={(e) => onConfig({ shape: e.target.value as CurveShape })}>
                {SHAPES.map((s) => (
                  <option key={s.value} value={s.value}>
                    {s.label}
                  </option>
                ))}
              </select>
            </label>
          )}
          <label className="form-row">
            <span>Note (written)</span>
            <select value={c.base} onChange={(e) => onConfig({ base: Number(e.target.value) })}>
              {RANGE.map((m) => (
                <option key={m} value={m}>
                  {noteLabel(m, settings.naming, c.spelling)}
                </option>
              ))}
            </select>
          </label>
          <label className="form-row">
            <span>Depth</span>
            <select value={c.depthCents} onChange={(e) => onConfig({ depthCents: Number(e.target.value) })}>
              {DEPTHS.map((d) => (
                <option key={d.value} value={d.value}>
                  {d.label}
                </option>
              ))}
            </select>
          </label>
          <label className="form-row">
            <span>Tolerance ±</span>
            <div className="unit">
              <input
                type="number"
                min={3}
                max={50}
                value={c.toleranceCents}
                onChange={(e) => onConfig({ toleranceCents: Math.min(50, Math.max(3, Number(e.target.value) || 3)) })}
              />
              <span>¢</span>
            </div>
          </label>
          {c.kind !== "follow" && (
            <label className="form-row">
              <span>{c.kind === "hold" ? "Hold for" : "Hold the bend"}</span>
              <div className="unit">
                <input
                  type="number"
                  min={0.2}
                  max={30}
                  step={0.1}
                  value={c.holdSecs}
                  onChange={(e) => onConfig({ holdSecs: Math.min(30, Math.max(0.2, Number(e.target.value) || 0.2)) })}
                />
                <span>s</span>
              </div>
            </label>
          )}
          <label className="form-row">
            <span>Repeat</span>
            <select value={c.reps} onChange={(e) => onConfig({ reps: Number(e.target.value) })}>
              {[1, 3, 5, 10].map((n) => (
                <option key={n} value={n}>
                  {n} {n === 1 ? "time" : "times"}
                </option>
              ))}
              <option value={0}>Until I stop</option>
            </select>
          </label>
        </fieldset>

        <div className="buttons">
          <button className="primary" onClick={toggle}>
            {running ? "Stop" : "Start"}
          </button>
          <button className="secondary" onClick={() => engine.bendSkip()} disabled={!running}>
            Skip
          </button>
          <button className="secondary" onClick={hear}>
            🔊 Hear it
          </button>
        </div>
        <div className="hint">Space start/stop · S skip · H hear the bend</div>
        <div className="caption bend__tip">
          Bend with your jaw and air, not by biting. Keep the throat open. Low notes and palm keys bend most easily.
        </div>
      </aside>

      <div className="drill__main">
        <div className="drill__now">
          <div className="drill__current">
            <div className="caption">
              {running && reps !== 1 ? `Rep ${(live?.rep ?? 0) + 1}${reps ? ` of ${reps}` : ""}` : "Bend"}
            </div>
            <div className="bend__instruction" style={{ color: phase?.kind === "finished" ? GOOD : undefined }}>
              {instruction}
            </div>
          </div>
          <div className="drill__meta">
            <div className="bend__value" style={{ color: cents === null ? "#4b4f56" : inBand ? GOOD : "#facc15" }}>
              {cents === null ? "–" : `${signed(cents)}¢`}
            </div>
            <div className="caption">{target !== null ? `target ${signed(target)}¢` : " "}</div>
          </div>
        </div>
        <div className="progress">
          <div className="progress__fill" style={{ width: `${progress * 100}%` }} />
        </div>

        <div className="bend__row">
          <BendMeter cents={cents} target={target ?? 0} depth={depth} tolerance={tolerance} />
          <div className="bend__graph">
            <BendGraph cents={cents} target={target} depth={depth} tolerance={tolerance} tick={frame} />
          </div>
          <div className="bend__staff">
            <Staff notes={staffNotes} />
          </div>
        </div>

        {results.length > 0 && (
          <div className="results">
            <table>
              <thead>
                {kind === "bendReturn" ? (
                  <tr>
                    <th>Rep</th>
                    <th>Reach the bend</th>
                    <th>Bend average</th>
                    <th>Steadiness</th>
                    <th>Return</th>
                  </tr>
                ) : kind === "hold" ? (
                  <tr>
                    <th>Rep</th>
                    <th>In the band</th>
                    <th>Average</th>
                    <th>Spread</th>
                  </tr>
                ) : (
                  <tr>
                    <th>Rep</th>
                    <th>On the line</th>
                    <th>Average error</th>
                  </tr>
                )}
              </thead>
              <tbody>
                {results.map((r, i) => (
                  <tr key={i}>
                    <td>{i + 1}</td>
                    {!r.complete ? (
                      <td colSpan={4} className="caption">
                        Skipped
                      </td>
                    ) : kind === "bendReturn" ? (
                      <>
                        <td>{secs(r.reachSecs)}</td>
                        <td>{r.meanCents !== null ? `${signed(r.meanCents)}¢` : "–"}</td>
                        <td>{r.spreadCents !== null ? `±${r.spreadCents.toFixed(1)}¢` : "–"}</td>
                        <td>{secs(r.returnSecs)}</td>
                      </>
                    ) : kind === "hold" ? (
                      <>
                        <td style={{ color: ratioColor(r.inBand) }}>{Math.round(r.inBand * 100)}%</td>
                        <td>{r.meanCents !== null ? `${signed(r.meanCents)}¢` : "–"}</td>
                        <td>{r.spreadCents !== null ? `±${r.spreadCents.toFixed(1)}¢` : "–"}</td>
                      </>
                    ) : (
                      <>
                        <td style={{ color: ratioColor(r.inBand) }}>{Math.round(r.inBand * 100)}%</td>
                        <td>{r.meanError !== null ? `${r.meanError.toFixed(1)}¢` : "–"}</td>
                      </>
                    )}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>
    </div>
  );
}
