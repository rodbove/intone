import { useEffect, useState } from "react";
import { CentsMeter } from "../components/CentsMeter";
import { Staff, type StaffNote } from "../components/Staff";
import {
  engine,
  type AudioFrame,
  type PracticeConfig,
  type Settings,
  type TargetSpelling,
} from "../lib/engine";
import { noteLabel } from "../lib/notes";

const RANGE = Array.from({ length: 49 }, (_, i) => 52 + i);
const GOOD = "#4ade80";
const WARN = "#facc15";
const BAD = "#f87171";

type Props = {
  frame: AudioFrame | null;
  settings: Settings;
  config: PracticeConfig;
  onConfig: (patch: Partial<PracticeConfig>) => void;
  showName: boolean;
  onShowName: (v: boolean) => void;
};

function statusText(frame: AudioFrame | null, showName: boolean) {
  const p = frame?.practice;
  if (!p?.running) return { text: "Press Start", color: undefined };
  switch (p.phase.kind) {
    case "listening":
      return { text: "Play it!", color: undefined };
    case "holding":
      return { text: "Hold it…", color: GOOD };
    case "outOfTune": {
      const c = p.phase.cents;
      const dir = c > 0 ? "too sharp, go down" : "too flat, go up";
      return { text: `Right note, ${dir} (${c > 0 ? "+" : ""}${c.toFixed(0)}¢)`, color: WARN };
    }
    case "wrongNote": {
      const hint = p.target && p.phase.played < p.target.midi ? "go higher" : "go lower";
      const what = showName ? `That's ${p.played?.name ?? "?"}` : "Wrong note";
      return { text: `✗ ${what}, ${hint}`, color: BAD };
    }
    case "success":
      return { text: "✓ Correct!", color: GOOD };
    default:
      return { text: "", color: undefined };
  }
}

export function Practice({ frame, settings, config, onConfig, showName, onShowName }: Props) {
  const p = frame?.practice;
  const running = p?.running ?? false;
  const [busy, setBusy] = useState(false);
  const status = statusText(frame, showName);
  const reading = !showName;
  const progress =
    p?.phase.kind === "holding" ? p.phase.progress : p?.phase.kind === "success" ? 1 : 0;

  useEffect(() => {
    if (running) engine.practiceSetConfig(config);
  }, [config]);

  const toggle = async () => {
    setBusy(true);
    await (running ? engine.practiceStop() : engine.practiceStart(config));
    setBusy(false);
  };

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const el = e.target as HTMLElement;
      if (["INPUT", "SELECT", "TEXTAREA"].includes(el.tagName) || e.metaKey || e.ctrlKey) return;
      if (e.code === "Space") {
        e.preventDefault();
        toggle();
      } else if (running && (e.key === "s" || e.key === "ArrowRight")) {
        engine.practiceSkip();
      } else if (running && e.key === "h") {
        engine.playReference();
      } else if (e.key === "n") {
        onShowName(!showName);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  const staffNotes: StaffNote[] = [];
  if (p?.target) {
    staffNotes.push({ note: p.target, caption: "target" });
    const played = frame?.written;
    if (played && running) {
      const same = played.midi === p.target.midi;
      const inTune = same && frame?.cents != null && Math.abs(frame.cents) <= config.toleranceCents;
      staffNotes.push({
        note: played,
        color: inTune ? GOOD : same ? WARN : BAD,
        caption: reading ? "you" : `you: ${played.name}`,
      });
    }
  }

  const score = p?.score;
  const pct = score && score.correct ? Math.floor((100 * score.firstTry) / score.correct) : null;

  return (
    <div className={`practice ${reading ? "practice--reading" : ""}`}>
      <aside className="practice__side">
        <fieldset className="box">
          <legend>Exercise</legend>
          <label className="form-row">
            <span>Lowest (written)</span>
            <select value={config.low} onChange={(e) => onConfig({ low: Number(e.target.value) })}>
              {RANGE.map((m) => (
                <option key={m} value={m}>
                  {noteLabel(m, settings.naming)}
                </option>
              ))}
            </select>
          </label>
          <label className="form-row">
            <span>Highest (written)</span>
            <select value={config.high} onChange={(e) => onConfig({ high: Number(e.target.value) })}>
              {RANGE.map((m) => (
                <option key={m} value={m}>
                  {noteLabel(m, settings.naming)}
                </option>
              ))}
            </select>
          </label>
          <label className="form-row">
            <span>Accidentals</span>
            <select
              value={config.accidentals ? config.spelling : "none"}
              onChange={(e) =>
                e.target.value === "none"
                  ? onConfig({ accidentals: false })
                  : onConfig({ accidentals: true, spelling: e.target.value as TargetSpelling })
              }
            >
              <option value="none">None (naturals only)</option>
              <option value="flats">Flats</option>
              <option value="sharps">Sharps</option>
              <option value="mixed">Mixed</option>
            </select>
          </label>
          <label className="form-row">
            <span>Tolerance ±</span>
            <div className="unit">
              <input
                type="number"
                min={3}
                max={50}
                value={config.toleranceCents}
                onChange={(e) => onConfig({ toleranceCents: Number(e.target.value) })}
              />
              <span>¢</span>
            </div>
          </label>
          <label className="form-row">
            <span>Hold for</span>
            <div className="unit">
              <input
                type="number"
                min={0.1}
                max={5}
                step={0.1}
                value={config.holdSecs}
                onChange={(e) => onConfig({ holdSecs: Number(e.target.value) })}
              />
              <span>s</span>
            </div>
          </label>
          <label className="form-row">
            <span>Show target</span>
            <select
              value={showName ? "name" : "staff"}
              onChange={(e) => onShowName(e.target.value === "name")}
            >
              <option value="name">Name and staff</option>
              <option value="staff">Staff only (reading)</option>
            </select>
          </label>
        </fieldset>

        <div className="buttons">
          <button className="primary" onClick={toggle} disabled={busy}>
            {running ? "Stop" : "Start"}
          </button>
          <button className="secondary" onClick={() => engine.practiceSkip()} disabled={!running}>
            Skip
          </button>
          <button className="secondary" onClick={() => engine.playReference()} disabled={!running}>
            🔊 Hear it
          </button>
        </div>
        <div className="hint">Space start/stop · S skip · H hear · N reading mode</div>

        <fieldset className="box">
          <legend>Score</legend>
          <div className="score-row">
            <span>Correct</span>
            <b>{score?.correct ?? 0}</b>
          </div>
          <div className="score-row">
            <span>First try</span>
            <b>{score && pct !== null ? `${score.firstTry}/${score.correct} (${pct}%)` : "–"}</b>
          </div>
          <div className="score-row">
            <span>Streak</span>
            <b>
              {score?.streak ?? 0} (best {score?.bestStreak ?? 0})
            </b>
          </div>
          <button className="secondary" onClick={() => engine.practiceResetScore()}>
            Reset score
          </button>
        </fieldset>
      </aside>

      {reading ? (
        <div className="practice__main practice__main--reading">
          <div className="practice__status" style={{ color: status.color }}>
            {status.text}
          </div>
          <div className="practice__reading-staff">
            <Staff notes={staffNotes} />
          </div>
          <div className="progress">
            <div className="progress__fill" style={{ width: `${progress * 100}%` }} />
          </div>
          <CentsMeter cents={frame?.written ? frame.cents : null} tolerance={config.toleranceCents} />
        </div>
      ) : (
        <>
          <div className="practice__main">
            <div className="note-name">{p?.target ? p.target.name : "–"}</div>
            <div className="note-sub">
              {p?.target && settings.instrument !== "concert"
                ? `Written · concert ${p.targetConcert?.name}`
                : " "}
            </div>
            <div className="practice__status" style={{ color: status.color }}>
              {status.text}
            </div>
            <div className="progress">
              <div className="progress__fill" style={{ width: `${progress * 100}%` }} />
            </div>
            <CentsMeter cents={frame?.written ? frame.cents : null} tolerance={config.toleranceCents} />
          </div>

          <div className="practice__staff">
            <Staff notes={staffNotes} />
          </div>
        </>
      )}
    </div>
  );
}
