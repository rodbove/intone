import { useEffect, useMemo, useState } from "react";
import { BeatDots } from "../components/BeatDots";
import { CentsMeter } from "../components/CentsMeter";
import { ScoreStaff, type ScoreItem } from "../components/ScoreStaff";
import { useDrill } from "../hooks/useDrill";
import type {
  AudioFrame,
  Direction,
  DrillConfig,
  DrillSpec,
  PitchClass,
  ScaleKind,
  Settings,
  Spelling,
  TargetSpelling,
} from "../lib/engine";
import { BAD, GOOD, phaseFeedback, ratioColor, signed } from "../lib/feedback";
import { noteLabel, noteRef, pitchClassLabel, ROOTS } from "../lib/notes";
import { DIRECTIONS, SCALE_GROUPS } from "../lib/scales";

export type LongToneConfig = {
  source: "random" | "scale" | "custom";
  low: number;
  high: number;
  count: number;
  accidentals: "none" | TargetSpelling;
  root: PitchClass;
  scale: ScaleKind;
  octave: number;
  octaves: number;
  order: Direction;
  custom: number[];
  customSpelling: Spelling;
  unit: "bars" | "seconds";
  bars: number;
  bpm: number;
  beatsPerBar: number;
  seconds: number;
  rest: number;
  roundRest: number;
  countIn: number;
  rounds: number;
  toleranceCents: number;
  click: boolean;
  volume: number;
  seed: number;
};

export const DEFAULT_LONG_TONES: LongToneConfig = {
  source: "custom",
  low: 60,
  high: 79,
  count: 4,
  accidentals: "none",
  root: { letter: 4, accidental: 0 },
  scale: "major",
  octave: 4,
  octaves: 1,
  order: "up",
  custom: [67, 71],
  customSpelling: "flats",
  unit: "bars",
  bars: 4,
  bpm: 60,
  beatsPerBar: 4,
  seconds: 8,
  rest: 0,
  roundRest: 4,
  countIn: 1,
  rounds: 0,
  toleranceCents: 15,
  click: true,
  volume: 0.6,
  seed: 1,
};

const RANGE = Array.from({ length: 37 }, (_, i) => 55 + i);
const ROUNDS = [
  { value: 1, label: "Once" },
  { value: 2, label: "2 times" },
  { value: 3, label: "3 times" },
  { value: 5, label: "5 times" },
  { value: 0, label: "Until I stop" },
];

type Props = {
  frame: AudioFrame | null;
  settings: Settings;
  config: LongToneConfig;
  onConfig: (patch: Partial<LongToneConfig>) => void;
};

export function toSpec(c: LongToneConfig): DrillSpec {
  const source: DrillSpec["source"] =
    c.source === "random"
      ? {
          kind: "random",
          low: c.low,
          high: c.high,
          count: c.count,
          accidentals: c.accidentals !== "none",
          spelling: c.accidentals === "none" ? "flats" : c.accidentals,
        }
      : c.source === "scale"
        ? {
            kind: "scale",
            root: c.root,
            scale: c.scale,
            octave: c.octave,
            octaves: c.octaves,
            pattern: { kind: "straight" },
            direction: c.order,
          }
        : { kind: "custom", notes: c.custom.map((m) => noteRef(m, c.customSpelling)) };
  return {
    source,
    beatsPerNote: c.unit === "bars" ? c.bars * c.beatsPerBar : c.seconds,
    restBeats: c.rest,
    seed: c.seed,
  };
}

function toConfig(c: LongToneConfig): DrillConfig {
  return {
    pacing: {
      kind: "timed",
      bpm: c.unit === "bars" ? c.bpm : 60,
      beatsPerBar: c.unit === "bars" ? c.beatsPerBar : 4,
      countInBars: c.countIn,
    },
    toleranceCents: c.toleranceCents,
    rounds: c.rounds,
    roundRestBeats: c.rounds === 1 ? 0 : c.roundRest,
  };
}

function NumberRow({
  label,
  value,
  min,
  max,
  step = 1,
  unit,
  onChange,
}: {
  label: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  unit?: string;
  onChange: (v: number) => void;
}) {
  return (
    <label className="form-row">
      <span>{label}</span>
      <div className="unit">
        <input
          type="number"
          min={min}
          max={max}
          step={step}
          value={value}
          onChange={(e) => {
            const v = Number(e.target.value);
            if (!Number.isNaN(v)) onChange(Math.min(max, Math.max(min, v)));
          }}
        />
        {unit && <span>{unit}</span>}
      </div>
    </label>
  );
}

export function LongTones({ frame, settings, config: c, onConfig }: Props) {
  const spec = useMemo(() => toSpec(c), [c]);
  const drillConfig = useMemo(() => toConfig(c), [c]);
  const click = { enabled: c.click, volume: c.volume };
  const { steps, live, running, start, stop, error } = useDrill(frame, spec, drillConfig, click, settings.naming);
  const [pick, setPick] = useState(67);

  const toggle = () => (running ? stop() : start());

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const el = e.target as HTMLElement;
      if (["INPUT", "SELECT", "TEXTAREA"].includes(el.tagName) || e.metaKey || e.ctrlKey) return;
      if (e.code === "Space") {
        e.preventDefault();
        toggle();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  const index = live?.index ?? -1;
  const step = live && running ? steps[index] : undefined;
  const target = live?.current ?? null;
  const resting = running && live?.phase === "playing" && step && !step.note;
  const countIn = live?.phase === "countIn";
  const pause = live?.phase === "break";
  const nextNote = pause ? steps.find((s) => s.note)?.note : running ? steps.slice(index + 1).find((s) => s.note)?.note ?? steps.find((s) => s.note)?.note : null;
  const feedback = target ? phaseFeedback(live?.stepPhase, target.midi, true, frame?.written?.name) : null;

  const items: ScoreItem[] = steps.map((s, i) => {
    const r = live?.results[i];
    let color: string | undefined;
    if (r?.status === "hit") color = ratioColor(r.inTune);
    if (r?.status === "miss") color = BAD;
    return { note: s.note, color };
  });

  const beatSecs = c.unit === "bars" ? 60 / c.bpm : 1;
  const remaining = pause ? c.roundRest * (1 - (live?.progress ?? 0)) : step ? step.beats * (1 - (live?.progress ?? 0)) : 0;
  const position = pause
    ? `Next round in ${Math.ceil(remaining * beatSecs)} s`
    : step
    ? c.unit === "bars" && step.note
      ? `Bar ${Math.min(c.bars, Math.floor((live?.progress ?? 0) * c.bars) + 1)} of ${c.bars}`
      : `${Math.ceil(remaining * beatSecs)} s left`
    : "";

  const finishedRound = live?.phase === "finished" ? live.summary : live?.lastRound;
  const results = live
    ? steps
        .map((s, i) => ({ s, r: live.results[i] }))
        .filter(({ s, r }) => s.note && r && (r.status === "hit" || r.status === "miss" || r.status === "active"))
    : [];

  const addCustom = () => onConfig({ custom: [...c.custom, pick] });

  return (
    <div className="drill">
      <aside className="practice__side drill__side">
        <fieldset className="box" disabled={running}>
          <legend>Notes</legend>
          <label className="form-row">
            <span>Source</span>
            <select value={c.source} onChange={(e) => onConfig({ source: e.target.value as LongToneConfig["source"] })}>
              <option value="custom">Chosen by me</option>
              <option value="scale">From a scale</option>
              <option value="random">Random</option>
            </select>
          </label>

          {c.source === "custom" && (
            <>
              <div className="row">
                <select value={pick} onChange={(e) => setPick(Number(e.target.value))}>
                  {RANGE.map((m) => (
                    <option key={m} value={m}>
                      {noteLabel(m, settings.naming, c.customSpelling)}
                    </option>
                  ))}
                </select>
                <button className="secondary" onClick={addCustom}>
                  Add
                </button>
              </div>
              <div className="chips">
                {c.custom.map((m, i) => (
                  <span key={i} className="chip">
                    {noteLabel(m, settings.naming, c.customSpelling)}
                    <button
                      aria-label="Remove"
                      onClick={() => onConfig({ custom: c.custom.filter((_, j) => j !== i) })}
                    >
                      ×
                    </button>
                  </span>
                ))}
                {c.custom.length === 0 && <span className="caption">Add notes to play</span>}
              </div>
              <label className="form-row">
                <span>Spelling</span>
                <select
                  value={c.customSpelling}
                  onChange={(e) => onConfig({ customSpelling: e.target.value as Spelling })}
                >
                  <option value="flats">Flats</option>
                  <option value="sharps">Sharps</option>
                </select>
              </label>
            </>
          )}

          {c.source === "scale" && (
            <>
              <label className="form-row">
                <span>Root</span>
                <select
                  value={`${c.root.letter}:${c.root.accidental}`}
                  onChange={(e) => {
                    const [letter, accidental] = e.target.value.split(":").map(Number);
                    onConfig({ root: { letter, accidental } });
                  }}
                >
                  {ROOTS.map((r) => (
                    <option key={`${r.letter}:${r.accidental}`} value={`${r.letter}:${r.accidental}`}>
                      {pitchClassLabel(r.letter, r.accidental, settings.naming)}
                    </option>
                  ))}
                </select>
              </label>
              <label className="form-row">
                <span>Scale</span>
                <select value={c.scale} onChange={(e) => onConfig({ scale: e.target.value as ScaleKind })}>
                  {SCALE_GROUPS.map((g) => (
                    <optgroup key={g.label} label={g.label}>
                      {g.kinds.map((k) => (
                        <option key={k.value} value={k.value}>
                          {k.label}
                        </option>
                      ))}
                    </optgroup>
                  ))}
                </select>
              </label>
              <label className="form-row">
                <span>Start octave</span>
                <select value={c.octave} onChange={(e) => onConfig({ octave: Number(e.target.value) })}>
                  {[3, 4, 5].map((o) => (
                    <option key={o} value={o}>
                      {o}
                    </option>
                  ))}
                </select>
              </label>
              <label className="form-row">
                <span>Octaves</span>
                <select value={c.octaves} onChange={(e) => onConfig({ octaves: Number(e.target.value) })}>
                  {[1, 2].map((o) => (
                    <option key={o} value={o}>
                      {o}
                    </option>
                  ))}
                </select>
              </label>
              <label className="form-row">
                <span>Order</span>
                <select value={c.order} onChange={(e) => onConfig({ order: e.target.value as Direction })}>
                  {DIRECTIONS.map((d) => (
                    <option key={d.value} value={d.value}>
                      {d.label}
                    </option>
                  ))}
                </select>
              </label>
            </>
          )}

          {c.source === "random" && (
            <>
              <label className="form-row">
                <span>Lowest</span>
                <select value={c.low} onChange={(e) => onConfig({ low: Number(e.target.value) })}>
                  {RANGE.map((m) => (
                    <option key={m} value={m}>
                      {noteLabel(m, settings.naming)}
                    </option>
                  ))}
                </select>
              </label>
              <label className="form-row">
                <span>Highest</span>
                <select value={c.high} onChange={(e) => onConfig({ high: Number(e.target.value) })}>
                  {RANGE.map((m) => (
                    <option key={m} value={m}>
                      {noteLabel(m, settings.naming)}
                    </option>
                  ))}
                </select>
              </label>
              <NumberRow label="Notes" value={c.count} min={1} max={32} onChange={(count) => onConfig({ count })} />
              <label className="form-row">
                <span>Accidentals</span>
                <select
                  value={c.accidentals}
                  onChange={(e) => onConfig({ accidentals: e.target.value as LongToneConfig["accidentals"] })}
                >
                  <option value="none">None</option>
                  <option value="flats">Flats</option>
                  <option value="sharps">Sharps</option>
                  <option value="mixed">Mixed</option>
                </select>
              </label>
            </>
          )}
          {(c.source === "random" || (c.source === "scale" && c.order === "random")) && (
            <button className="secondary" onClick={() => onConfig({ seed: c.seed + 1 })}>
              New notes
            </button>
          )}
        </fieldset>

        <fieldset className="box" disabled={running}>
          <legend>Timing</legend>
          <label className="form-row">
            <span>Length unit</span>
            <select value={c.unit} onChange={(e) => onConfig({ unit: e.target.value as LongToneConfig["unit"] })}>
              <option value="bars">Bars</option>
              <option value="seconds">Seconds</option>
            </select>
          </label>
          {c.unit === "bars" ? (
            <>
              <NumberRow label="Each note" value={c.bars} min={1} max={32} unit="bars" onChange={(bars) => onConfig({ bars })} />
              <NumberRow label="Tempo" value={c.bpm} min={30} max={200} unit="bpm" onChange={(bpm) => onConfig({ bpm })} />
              <label className="form-row">
                <span>Time signature</span>
                <select value={c.beatsPerBar} onChange={(e) => onConfig({ beatsPerBar: Number(e.target.value) })}>
                  {[2, 3, 4, 5, 6, 7].map((b) => (
                    <option key={b} value={b}>
                      {b}/4
                    </option>
                  ))}
                </select>
              </label>
            </>
          ) : (
            <NumberRow label="Each note" value={c.seconds} min={1} max={120} unit="s" onChange={(seconds) => onConfig({ seconds })} />
          )}
          <NumberRow
            label="Rest between notes"
            value={c.rest}
            min={0}
            max={32}
            unit={c.unit === "bars" ? "beats" : "s"}
            onChange={(rest) => onConfig({ rest })}
          />
          <NumberRow label="Count-in" value={c.countIn} min={0} max={4} unit="bars" onChange={(countIn) => onConfig({ countIn })} />
          <label className="form-row">
            <span>Repeat</span>
            <select value={c.rounds} onChange={(e) => onConfig({ rounds: Number(e.target.value) })}>
              {ROUNDS.map((r) => (
                <option key={r.value} value={r.value}>
                  {r.label}
                </option>
              ))}
            </select>
          </label>
          {c.rounds !== 1 && (
            <NumberRow
              label="Rest between rounds"
              value={c.roundRest}
              min={0}
              max={64}
              unit={c.unit === "bars" ? "beats" : "s"}
              onChange={(roundRest) => onConfig({ roundRest })}
            />
          )}
          <NumberRow
            label="Tolerance ±"
            value={c.toleranceCents}
            min={3}
            max={50}
            unit="¢"
            onChange={(toleranceCents) => onConfig({ toleranceCents })}
          />
          <label className="check">
            <input type="checkbox" checked={c.click} onChange={(e) => onConfig({ click: e.target.checked })} />
            Metronome click
          </label>
          {c.click && (
            <input
              type="range"
              min={0}
              max={1}
              step={0.05}
              value={c.volume}
              onChange={(e) => onConfig({ volume: Number(e.target.value) })}
            />
          )}
        </fieldset>

        <div className="buttons">
          <button className="primary" onClick={toggle} disabled={!running && steps.length === 0}>
            {running ? "Stop" : "Start"}
          </button>
        </div>
        <div className="hint">Space start/stop</div>
        {error && <div className="error">{error}</div>}
      </aside>

      <div className="drill__main">
        <div className="drill__now">
          <div className="drill__current">
            <div className="caption">{countIn ? "Get ready" : pause ? "Rest" : resting ? "Breathe" : running ? "Now" : "Notes"}</div>
            <div className="drill__name">
              {countIn ? (steps.find((s) => s.note)?.note?.name ?? "–") : resting || pause ? "–" : (target?.name ?? "–")}
            </div>
          </div>
          <div className="drill__meta">
            <BeatDots beat={live?.beat ?? 0} beatsPerBar={running ? (live?.beatsPerBar ?? 0) : 0} countIn={countIn} />
            <div className="caption">
              {countIn ? "Count-in" : position}
              {running && live && live.rounds !== 1 ? ` · round ${live.round + 1}${live.rounds ? ` of ${live.rounds}` : ""}` : ""}
            </div>
            {nextNote && <div className="caption">Next: {nextNote.name}</div>}
          </div>
        </div>
        <div className="progress">
          <div className="progress__fill" style={{ width: `${(running && (step || pause) ? (live?.progress ?? 0) : 0) * 100}%` }} />
        </div>
        <div className="practice__status" style={{ color: feedback?.color }}>
          {running && !resting && !countIn && !pause ? feedback?.text : live?.phase === "finished" ? "Done" : " "}
        </div>
        <CentsMeter cents={running && frame?.written ? frame.cents : null} tolerance={c.toleranceCents} />

        <ScoreStaff items={items} keySignature={null} active={running && !pause ? index : undefined} spacing={40} />

        {(finishedRound || results.length > 0) && (
          <div className="results">
            {finishedRound && (
              <div className="results__summary">
                {live?.phase === "finished" ? "Result" : "Last round"}: in tune{" "}
                <b style={{ color: ratioColor(finishedRound.inTune) }}>{Math.round(finishedRound.inTune * 100)}%</b> of
                the time
              </div>
            )}
            <table>
              <thead>
                <tr>
                  <th>Note</th>
                  <th>In tune</th>
                  <th>Average</th>
                  <th>Spread</th>
                </tr>
              </thead>
              <tbody>
                {results.map(({ s, r }, i) => (
                  <tr key={i}>
                    <td>{s.note!.name}</td>
                    <td style={{ color: ratioColor(r.inTune) }}>{Math.round(r.inTune * 100)}%</td>
                    <td>{r.meanCents !== null ? `${signed(r.meanCents)}¢` : "–"}</td>
                    <td style={{ color: r.spreadCents !== null && r.spreadCents < 6 ? GOOD : undefined }}>
                      {r.spreadCents !== null ? `±${r.spreadCents.toFixed(1)}¢` : "–"}
                    </td>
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
