import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type InputDevice = {
  id: string;
  name: string;
  channels: number;
  isDefault: boolean;
};

export type AudioStatus = {
  deviceId: string;
  deviceName: string;
  channel: number;
  channels: number;
  sampleRate: number;
};

export type Instrument = "altoSax" | "tenorSax" | "sopranoSax" | "baritoneSax" | "concert";
export type Spelling = "sharps" | "flats";
export type Naming = "letters" | "solfege";

export type Settings = {
  instrument: Instrument;
  spelling: Spelling;
  naming: Naming;
  a4: number;
  gateDb: number;
};

export type NoteInfo = {
  midi: number;
  name: string;
  letter: number;
  accidental: number;
  octave: number;
  staffPosition: number;
};

export type SteadinessStats = {
  meanCents: number;
  spreadCents: number;
  samples: number;
};

export type TargetSpelling = "sharps" | "flats" | "mixed";

export type PracticeConfig = {
  low: number;
  high: number;
  accidentals: boolean;
  spelling: TargetSpelling;
  toleranceCents: number;
  holdSecs: number;
};

export type Phase =
  | { kind: "idle" }
  | { kind: "listening" }
  | { kind: "holding"; progress: number }
  | { kind: "outOfTune"; cents: number }
  | { kind: "wrongNote"; played: number }
  | { kind: "success" };

export type Score = {
  correct: number;
  firstTry: number;
  streak: number;
  bestStreak: number;
};

export type PracticeView = {
  running: boolean;
  target: NoteInfo | null;
  targetConcert: NoteInfo | null;
  phase: Phase;
  played: NoteInfo | null;
  score: Score;
  config: PracticeConfig;
};

export type PitchClass = { letter: number; accidental: number };
export type NoteRef = PitchClass & { octave: number };

export type ScaleKind =
  | "major"
  | "dorian"
  | "phrygian"
  | "lydian"
  | "mixolydian"
  | "naturalMinor"
  | "locrian"
  | "harmonicMinor"
  | "melodicMinor"
  | "lydianDominant"
  | "halfDiminished"
  | "altered"
  | "phrygianDominant"
  | "majorPentatonic"
  | "minorPentatonic"
  | "blues"
  | "majorBlues"
  | "bebopDominant"
  | "wholeTone"
  | "diminishedHalfWhole"
  | "diminishedWholeHalf"
  | "chromatic";

export type Pattern =
  | { kind: "straight" }
  | { kind: "intervals"; size: number; alternate: boolean }
  | { kind: "groups"; size: number }
  | { kind: "triads" }
  | { kind: "sevenths" }
  | { kind: "fromRoot" };

export type Direction = "up" | "down" | "upDown" | "random";

export type NoteSource =
  | {
      kind: "random";
      low: number;
      high: number;
      count: number;
      accidentals: boolean;
      spelling: TargetSpelling;
    }
  | {
      kind: "scale";
      root: PitchClass;
      scale: ScaleKind;
      octave: number;
      octaves: number;
      pattern: Pattern;
      direction: Direction;
    }
  | { kind: "custom"; notes: NoteRef[] };

export type DrillSpec = {
  source: NoteSource;
  beatsPerNote: number;
  restBeats: number;
  seed: number;
};

export type Pacing =
  | { kind: "wait"; holdSecs: number }
  | { kind: "timed"; bpm: number; beatsPerBar: number; countInBars: number };

export type DrillConfig = {
  pacing: Pacing;
  toleranceCents: number;
  rounds: number;
  roundRestBeats: number;
};

export type ClickConfig = { enabled: boolean; volume: number };

export type StepInfo = { note: NoteInfo | null; beats: number };
export type DrillStarted = { id: number; steps: StepInfo[] };

export type StepStatus = "pending" | "active" | "hit" | "miss" | "rest";

export type StepResult = {
  status: StepStatus;
  firstTry: boolean;
  onNote: number;
  inTune: number;
  meanCents: number | null;
  spreadCents: number | null;
};

export type DrillSummary = { hits: number; misses: number; firstTry: number; inTune: number };

export type DrillView = {
  id: number;
  running: boolean;
  phase: "idle" | "countIn" | "playing" | "break" | "finished";
  index: number;
  progress: number;
  beat: number;
  beatsPerBar: number;
  round: number;
  rounds: number;
  stepPhase: Phase;
  current: NoteInfo | null;
  results: StepResult[];
  summary: DrillSummary;
  lastRound: DrillSummary | null;
};

export type ScaleInfo = {
  keySignature: number | null;
  degrees: { note: NoteInfo; degree: string }[];
};

export type BendKind = "bendReturn" | "hold" | "follow";
export type CurveShape = "ramp" | "wave" | "steps";

export type BendConfig = {
  base: NoteRef;
  kind: BendKind;
  shape: CurveShape;
  depthCents: number;
  toleranceCents: number;
  holdSecs: number;
  reps: number;
};

export type BendPhase =
  | { kind: "idle" }
  | { kind: "anchor"; progress: number }
  | { kind: "bend"; progress: number }
  | { kind: "return"; progress: number }
  | { kind: "sustain"; progress: number }
  | { kind: "follow"; progress: number }
  | { kind: "rest" }
  | { kind: "finished" };

export type RepResult = {
  complete: boolean;
  reachSecs: number | null;
  returnSecs: number | null;
  meanCents: number | null;
  spreadCents: number | null;
  inBand: number;
  meanError: number | null;
};

export type BendView = {
  running: boolean;
  phase: BendPhase;
  rep: number;
  target: number;
  cents: number | null;
  base: NoteInfo;
  bendNote: NoteInfo | null;
  results: RepResult[];
  config: BendConfig;
};

export type AudioFrame = {
  levelDb: number;
  gateDb: number;
  frequency: number | null;
  clarity: number | null;
  midi: number | null;
  cents: number | null;
  concert: NoteInfo | null;
  written: NoteInfo | null;
  steadiness: SteadinessStats | null;
  practice: PracticeView;
  drill: DrillView;
  bend: BendView;
};

export const INSTRUMENTS: { value: Instrument; label: string }[] = [
  { value: "altoSax", label: "Alto sax (E♭)" },
  { value: "tenorSax", label: "Tenor sax (B♭)" },
  { value: "sopranoSax", label: "Soprano sax (B♭)" },
  { value: "baritoneSax", label: "Baritone sax (E♭)" },
  { value: "concert", label: "Concert pitch (C)" },
];

export const engine = {
  listInputDevices: () => invoke<InputDevice[]>("list_input_devices"),
  selectInput: (deviceId: string | null, channel: number) =>
    invoke<AudioStatus>("select_input", { deviceId, channel }),
  status: () => invoke<AudioStatus | null>("audio_status"),
  getSettings: () => invoke<Settings>("get_settings"),
  setSettings: (settings: Settings) => invoke<void>("set_settings", { settings }),
  practiceStart: (config: PracticeConfig) => invoke<void>("practice_start", { config }),
  practiceStop: () => invoke<void>("practice_stop"),
  practiceSkip: () => invoke<void>("practice_skip"),
  practiceResetScore: () => invoke<void>("practice_reset_score"),
  practiceSetConfig: (config: PracticeConfig) => invoke<void>("practice_set_config", { config }),
  playReference: () => invoke<void>("play_reference"),
  drillBuild: (spec: DrillSpec) => invoke<StepInfo[]>("drill_build", { spec }),
  drillStart: (spec: DrillSpec, config: DrillConfig, click: ClickConfig) =>
    invoke<DrillStarted>("drill_start", { spec, config, click }),
  drillStop: () => invoke<void>("drill_stop"),
  drillSkip: () => invoke<void>("drill_skip"),
  playNotes: (written: number[], noteSecs: number) => invoke<void>("play_notes", { written, noteSecs }),
  bendStart: (config: BendConfig) => invoke<void>("bend_start", { config }),
  bendStop: () => invoke<void>("bend_stop"),
  bendSkip: () => invoke<void>("bend_skip"),
  bendReference: (config: BendConfig) => invoke<void>("bend_reference", { config }),
  scaleInfo: (root: PitchClass, scale: ScaleKind, octave: number) =>
    invoke<ScaleInfo>("scale_info", { root, scale, octave }),
  onFrame: (cb: (f: AudioFrame) => void): Promise<UnlistenFn> =>
    listen<AudioFrame>("audio-frame", (e) => cb(e.payload)),
  onError: (cb: (message: string) => void): Promise<UnlistenFn> =>
    listen<string>("audio-error", (e) => cb(e.payload)),
};
