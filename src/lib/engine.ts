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
  onFrame: (cb: (f: AudioFrame) => void): Promise<UnlistenFn> =>
    listen<AudioFrame>("audio-frame", (e) => cb(e.payload)),
  onError: (cb: (message: string) => void): Promise<UnlistenFn> =>
    listen<string>("audio-error", (e) => cb(e.payload)),
};
