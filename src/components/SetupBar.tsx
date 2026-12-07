import {
  INSTRUMENTS,
  type AudioFrame,
  type AudioStatus,
  type InputDevice,
  type Instrument,
  type Naming,
  type Settings,
  type Spelling,
} from "../lib/engine";
import { LevelMeter } from "./LevelMeter";

type Props = {
  devices: InputDevice[];
  status: AudioStatus | null;
  frame: AudioFrame | null;
  settings: Settings;
  onSelect: (deviceId: string, channel: number) => void;
  onRefresh: () => void;
  onSettings: (patch: Partial<Settings>) => void;
};

export function SetupBar({ devices, status, frame, settings, onSelect, onRefresh, onSettings }: Props) {
  const current = devices.find((d) => d.id === status?.deviceId);
  const channels = status?.channels ?? current?.channels ?? 1;

  return (
    <section className="setup">
      <label className="field field--wide">
        <span>Input</span>
        <div className="row">
          <select value={status?.deviceId ?? ""} onChange={(e) => onSelect(e.target.value, 0)}>
            {!status && <option value="">No input</option>}
            {devices.map((d) => (
              <option key={d.id} value={d.id}>
                {d.name}
                {d.isDefault ? " (default)" : ""}
              </option>
            ))}
          </select>
          <button className="icon" onClick={onRefresh} title="Refresh devices">
            ↻
          </button>
        </div>
      </label>

      <label className="field">
        <span>Channel</span>
        <select
          value={status?.channel ?? 0}
          disabled={!status}
          onChange={(e) => status && onSelect(status.deviceId, Number(e.target.value))}
        >
          {Array.from({ length: channels }, (_, i) => (
            <option key={i} value={i}>
              {i + 1}
            </option>
          ))}
        </select>
      </label>

      <label className="field field--wide">
        <span>Instrument</span>
        <select
          value={settings.instrument}
          onChange={(e) => onSettings({ instrument: e.target.value as Instrument })}
        >
          {INSTRUMENTS.map((i) => (
            <option key={i.value} value={i.value}>
              {i.label}
            </option>
          ))}
        </select>
      </label>

      <label className="field">
        <span>A4</span>
        <input
          type="number"
          min={415}
          max={466}
          step={0.5}
          value={settings.a4}
          onChange={(e) => {
            const v = Number(e.target.value);
            if (v >= 400 && v <= 480) onSettings({ a4: v });
          }}
        />
      </label>

      <label className="field">
        <span>Names</span>
        <select value={settings.naming} onChange={(e) => onSettings({ naming: e.target.value as Naming })}>
          <option value="letters">C D E</option>
          <option value="solfege">Dó Ré Mi</option>
        </select>
      </label>

      <label className="field">
        <span>Accidentals</span>
        <select
          value={settings.spelling}
          onChange={(e) => onSettings({ spelling: e.target.value as Spelling })}
        >
          <option value="flats">Flats (B♭)</option>
          <option value="sharps">Sharps (A♯)</option>
        </select>
      </label>

      <label className="field field--wide">
        <span>Noise gate · {settings.gateDb} dB</span>
        <input
          type="range"
          min={-80}
          max={-10}
          value={settings.gateDb}
          onChange={(e) => onSettings({ gateDb: Number(e.target.value) })}
        />
      </label>

      <div className="field field--wide">
        <span>Level</span>
        <LevelMeter levelDb={frame?.levelDb ?? -120} gateDb={settings.gateDb} />
      </div>
    </section>
  );
}
