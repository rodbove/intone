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

export type AudioFrame = {
  levelDb: number;
  gateDb: number;
  frequency: number | null;
  clarity: number | null;
  midi: number | null;
  cents: number | null;
};

export const engine = {
  listInputDevices: () => invoke<InputDevice[]>("list_input_devices"),
  selectInput: (deviceId: string | null, channel: number) =>
    invoke<AudioStatus>("select_input", { deviceId, channel }),
  status: () => invoke<AudioStatus | null>("audio_status"),
  setGate: (db: number) => invoke<void>("set_gate", { db }),
  setA4: (hz: number) => invoke<void>("set_a4", { hz }),
  onFrame: (cb: (f: AudioFrame) => void): Promise<UnlistenFn> =>
    listen<AudioFrame>("audio-frame", (e) => cb(e.payload)),
  onError: (cb: (message: string) => void): Promise<UnlistenFn> =>
    listen<string>("audio-error", (e) => cb(e.payload)),
};
