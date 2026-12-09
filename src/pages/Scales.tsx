import { useEffect, useMemo, useState } from "react";
import { BeatDots } from "../components/BeatDots";
import { CentsMeter } from "../components/CentsMeter";
import { ScoreStaff, type ScoreItem } from "../components/ScoreStaff";
import { useDrill } from "../hooks/useDrill";
import {
  engine,
  type AudioFrame,
  type Direction,
  type DrillConfig,
  type DrillSpec,
  type NoteInfo,
  type PitchClass,
  type ScaleInfo,
  type ScaleKind,
  type Settings,
} from "../lib/engine";
import { BAD, GOOD, WARN, phaseFeedback } from "../lib/feedback";
import { pitchClassLabel, ROOTS, signatureLabel } from "../lib/notes";
import { DIRECTIONS, PATTERNS, SCALE_GROUPS } from "../lib/scales";

export type ScalesConfig = {
  root: PitchClass;
  scale: ScaleKind;
  octave: number;
  octaves: number;
  pattern: string;
  direction: Direction;
  pace: "wait" | "tempo";
  bpm: number;
  noteValue: number;
  beatsPerBar: number;
  countIn: number;
  holdSecs: number;
  toleranceCents: number;
  rounds: number;
  roundRest: number;
  click: boolean;
  volume: number;
  labels: "none" | "names" | "degrees";
  showName: boolean;
  seed: number;
};

export const DEFAULT_SCALES: ScalesConfig = {
  root: { letter: 0, accidental: 0 },
  scale: "major",
  octave: 4,
  octaves: 1,
  pattern: "straight",
  direction: "upDown",
  pace: "wait",
  bpm: 80,
  noteValue: 1,
  beatsPerBar: 4,
  countIn: 1,
  holdSecs: 0.25,
  toleranceCents: 25,
  rounds: 1,
  roundRest: 2,
  click: true,
  volume: 0.6,
  labels: "degrees",
  showName: true,
  seed: 1,
};

const NOTE_VALUES = [
  { value: 2, label: "Half notes" },
  { value: 1, label: "Quarter notes" },
  { value: 0.5, label: "Eighth notes" },
];

type Props = {
  frame: AudioFrame | null;
  settings: Settings;
  config: ScalesConfig;
  onConfig: (patch: Partial<ScalesConfig>) => void;
};

function toSpec(c: ScalesConfig): DrillSpec {
  const pattern = PATTERNS.find((p) => p.id === c.pattern)?.pattern ?? { kind: "straight" };
  return {
    source: {
      kind: "scale",
      root: c.root,
      scale: c.scale,
      octave: c.octave,
      octaves: c.octaves,
      pattern,
      direction: c.direction,
    },
    beatsPerNote: c.pace === "tempo" ? c.noteValue : 1,
    restBeats: 0,
    seed: c.seed,
  };
}

function toConfig(c: ScalesConfig): DrillConfig {
  return {
    pacing:
      c.pace === "tempo"
        ? { kind: "timed", bpm: c.bpm, beatsPerBar: c.beatsPerBar, countInBars: c.countIn }
        : { kind: "wait", holdSecs: c.holdSecs },
    toleranceCents: c.toleranceCents,
    rounds: c.rounds,
    roundRestBeats: c.rounds === 1 ? 0 : c.pace === "tempo" ? c.roundRest * c.beatsPerBar : c.roundRest,
  };
}

function degreeOf(note: Pick<NoteInfo, "letter" | "accidental">, info: ScaleInfo | null) {
  return info?.degrees.find((d) => d.note.letter === note.letter && d.note.accidental === note.accidental)?.degree;
}

function shortName(note: NoteInfo) {
  return note.name.replace(/-?\d+$/, "");
}

export function Scales({ frame, settings, config: c, onConfig }: Props) {
  const spec = useMemo(() => toSpec(c), [c]);
  const drillConfig = useMemo(() => toConfig(c), [c]);
  const click = { enabled: c.click, volume: c.volume };
  const { steps, live, running, start, stop, error } = useDrill(frame, spec, drillConfig, click, settings.naming);
  const [info, setInfo] = useState<ScaleInfo | null>(null);

  useEffect(() => {
    engine.scaleInfo(c.root, c.scale, c.octave).then(setInfo);
  }, [c.root.letter, c.root.accidental, c.scale, c.octave, settings.naming]);

  const toggle = () => (running ? stop() : start());

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const el = e.target as HTMLElement;
      if (["INPUT", "SELECT", "TEXTAREA"].includes(el.tagName) || e.metaKey || e.ctrlKey) return;
      if (e.code === "Space") {
        e.preventDefault();
        toggle();
      } else if (running && (e.key === "s" || e.key === "ArrowRight")) {
        engine.drillSkip();
      } else if (e.key === "n") {
        onConfig({ showName: !c.showName });
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  const keySignature = info?.keySignature ?? null;
  const first = info?.degrees[0]?.note;
  const topRoot = first
    ? { ...first, octave: first.octave + 1, staffPosition: first.staffPosition + 7, midi: first.midi + 12 }
    : null;
  const scaleNotes: NoteInfo[] = info ? [...info.degrees.map((d) => d.note), ...(topRoot ? [topRoot] : [])] : [];
  const scaleItems: ScoreItem[] = scaleNotes.map((n, i) => ({
    note: n,
    label: c.showName ? `${shortName(n)} · ${info!.degrees[i % info!.degrees.length].degree}` : info!.degrees[i % info!.degrees.length].degree,
  }));

  const index = live?.index ?? -1;
  const target = live?.current ?? null;
  const countIn = live?.phase === "countIn";
  const pause = live?.phase === "break";
  const feedback = target ? phaseFeedback(live?.stepPhase, target.midi, c.showName, frame?.written?.name) : null;

  const items: ScoreItem[] = steps.map((s, i) => {
    const r = live?.results[i];
    const color =
      r?.status === "hit" ? (r.firstTry ? GOOD : WARN) : r?.status === "miss" ? BAD : undefined;
    const label = !s.note
      ? undefined
      : c.labels === "names"
        ? shortName(s.note)
        : c.labels === "degrees"
          ? degreeOf(s.note, info)
          : undefined;
    return { note: s.note, color, label };
  });

  const summary = live?.phase === "finished" ? live.summary : running ? live?.summary : null;
  const hear = () => engine.playNotes(scaleNotes.map((n) => n.midi), 0.45);

  return (
    <div className="drill">
      <aside className="practice__side drill__side">
        <fieldset className="box" disabled={running}>
          <legend>Scale</legend>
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
            <span>Type</span>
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
        </fieldset>

        <fieldset className="box" disabled={running}>
          <legend>Exercise</legend>
          <label className="form-row">
            <span>Pattern</span>
            <select value={c.pattern} onChange={(e) => onConfig({ pattern: e.target.value })}>
              {PATTERNS.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.label}
                </option>
              ))}
            </select>
          </label>
          <label className="form-row">
            <span>Direction</span>
            <select value={c.direction} onChange={(e) => onConfig({ direction: e.target.value as Direction })}>
              {DIRECTIONS.map((d) => (
                <option key={d.value} value={d.value}>
                  {d.label}
                </option>
              ))}
            </select>
          </label>
          {c.direction === "random" && (
            <button className="secondary" onClick={() => onConfig({ seed: c.seed + 1 })}>
              Shuffle again
            </button>
          )}
          <label className="form-row">
            <span>Pace</span>
            <select value={c.pace} onChange={(e) => onConfig({ pace: e.target.value as ScalesConfig["pace"] })}>
              <option value="wait">Wait for me</option>
              <option value="tempo">Follow the tempo</option>
            </select>
          </label>
          {c.pace === "tempo" ? (
            <>
              <label className="form-row">
                <span>Tempo</span>
                <div className="unit">
                  <input
                    type="number"
                    min={30}
                    max={240}
                    value={c.bpm}
                    onChange={(e) => onConfig({ bpm: Math.min(240, Math.max(30, Number(e.target.value) || 30)) })}
                  />
                  <span>bpm</span>
                </div>
              </label>
              <label className="form-row">
                <span>Notes</span>
                <select value={c.noteValue} onChange={(e) => onConfig({ noteValue: Number(e.target.value) })}>
                  {NOTE_VALUES.map((v) => (
                    <option key={v.value} value={v.value}>
                      {v.label}
                    </option>
                  ))}
                </select>
              </label>
              <label className="form-row">
                <span>Count-in</span>
                <select value={c.countIn} onChange={(e) => onConfig({ countIn: Number(e.target.value) })}>
                  {[0, 1, 2].map((n) => (
                    <option key={n} value={n}>
                      {n} {n === 1 ? "bar" : "bars"}
                    </option>
                  ))}
                </select>
              </label>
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
            </>
          ) : (
            <label className="form-row">
              <span>Hold each</span>
              <div className="unit">
                <input
                  type="number"
                  min={0.1}
                  max={2}
                  step={0.05}
                  value={c.holdSecs}
                  onChange={(e) => onConfig({ holdSecs: Math.min(2, Math.max(0.1, Number(e.target.value) || 0.1)) })}
                />
                <span>s</span>
              </div>
            </label>
          )}
          <label className="form-row">
            <span>Tolerance ±</span>
            <div className="unit">
              <input
                type="number"
                min={3}
                max={50}
                value={c.toleranceCents}
                onChange={(e) =>
                  onConfig({ toleranceCents: Math.min(50, Math.max(3, Number(e.target.value) || 3)) })
                }
              />
              <span>¢</span>
            </div>
          </label>
          <label className="form-row">
            <span>Repeat</span>
            <select value={c.rounds} onChange={(e) => onConfig({ rounds: Number(e.target.value) })}>
              <option value={1}>Once</option>
              <option value={2}>2 times</option>
              <option value={3}>3 times</option>
              <option value={0}>Until I stop</option>
            </select>
          </label>
          {c.rounds !== 1 && (
            <label className="form-row">
              <span>Rest between rounds</span>
              <div className="unit">
                <input
                  type="number"
                  min={0}
                  max={c.pace === "tempo" ? 8 : 30}
                  value={c.roundRest}
                  onChange={(e) =>
                    onConfig({ roundRest: Math.min(c.pace === "tempo" ? 8 : 30, Math.max(0, Number(e.target.value) || 0)) })
                  }
                />
                <span>{c.pace === "tempo" ? "bars" : "s"}</span>
              </div>
            </label>
          )}
        </fieldset>

        <fieldset className="box">
          <legend>Display</legend>
          <label className="form-row">
            <span>Under notes</span>
            <select value={c.labels} onChange={(e) => onConfig({ labels: e.target.value as ScalesConfig["labels"] })}>
              <option value="degrees">Degrees</option>
              <option value="names">Note names</option>
              <option value="none">Nothing (reading)</option>
            </select>
          </label>
          <label className="check">
            <input type="checkbox" checked={c.showName} onChange={(e) => onConfig({ showName: e.target.checked })} />
            Show target note name
          </label>
        </fieldset>

        <div className="buttons">
          <button className="primary" onClick={toggle} disabled={!running && steps.length === 0}>
            {running ? "Stop" : "Start"}
          </button>
          <button className="secondary" onClick={() => engine.drillSkip()} disabled={!running || c.pace !== "wait"}>
            Skip
          </button>
          <button className="secondary" onClick={hear} disabled={running}>
            🔊 Hear
          </button>
        </div>
        <div className="hint">Space start/stop · S skip · N toggle name</div>
        {error && <div className="error">{error}</div>}
      </aside>

      <div className="drill__main">
        <section className="card">
          <div className="card__head">
            <b>
              {pitchClassLabel(c.root.letter, c.root.accidental, settings.naming)}{" "}
              {SCALE_GROUPS.flatMap((g) => g.kinds).find((k) => k.value === c.scale)?.label}
            </b>
            <span className="caption">
              {signatureLabel(keySignature)} · {info?.degrees.map((d) => d.degree).join(" ")}
            </span>
          </div>
          <ScoreStaff items={scaleItems} keySignature={keySignature} spacing={44} />
        </section>

        <section className="card">
          <div className="drill__now">
            <div className="drill__current">
              <div className="caption">{countIn ? "Get ready" : pause ? "Rest" : running ? "Play" : "Exercise"}</div>
              <div className="drill__name">
                {pause ? "–" : running && target ? (c.showName ? target.name : "?") : `${steps.length} notes`}
              </div>
            </div>
            <div className="drill__meta">
              <BeatDots beat={live?.beat ?? 0} beatsPerBar={running ? (live?.beatsPerBar ?? 0) : 0} countIn={countIn} />
              {summary && (
                <div className="caption">
                  <span style={{ color: GOOD }}>{summary.hits} hit</span> ·{" "}
                  <span style={{ color: BAD }}>{summary.misses} missed</span> · {summary.firstTry} first try
                  {live && live.rounds !== 1 && running ? ` · round ${live.round + 1}` : ""}
                </div>
              )}
              {live?.lastRound && running && (
                <div className="caption">
                  Last round: {live.lastRound.hits}/{live.lastRound.hits + live.lastRound.misses}
                </div>
              )}
            </div>
          </div>
          <div className="practice__status" style={{ color: feedback?.color }}>
            {pause ? "Next round soon" : running && !countIn ? feedback?.text : live?.phase === "finished" ? "Done" : " "}
          </div>
          <CentsMeter cents={running && frame?.written ? frame.cents : null} tolerance={c.toleranceCents} />
          <ScoreStaff items={items} keySignature={keySignature} active={running && !pause ? index : undefined} />
        </section>
      </div>
    </div>
  );
}
