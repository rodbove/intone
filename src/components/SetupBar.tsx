import type { AudioFrame, AudioStatus, InputDevice } from "../lib/engine";
import { LevelMeter } from "./LevelMeter";

type Props = {
  devices: InputDevice[];
  status: AudioStatus | null;
  frame: AudioFrame | null;
  gateDb: number;
  onSelect: (deviceId: string, channel: number) => void;
  onRefresh: () => void;
  onGate: (db: number) => void;
};

export function SetupBar({ devices, status, frame, gateDb, onSelect, onRefresh, onGate }: Props) {
  const current = devices.find((d) => d.id === status?.deviceId);
  const channels = status?.channels ?? current?.channels ?? 1;

  return (
    <section className="setup">
      <label className="field">
        <span>Input</span>
        <div className="row">
          <select
            value={status?.deviceId ?? ""}
            onChange={(e) => onSelect(e.target.value, 0)}
          >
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

      <label className="field field--narrow">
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

      <label className="field">
        <span>Noise gate · {gateDb} dB</span>
        <input
          type="range"
          min={-80}
          max={-10}
          value={gateDb}
          onChange={(e) => onGate(Number(e.target.value))}
        />
      </label>

      <div className="field">
        <span>Level</span>
        <LevelMeter levelDb={frame?.levelDb ?? -120} gateDb={gateDb} />
      </div>
    </section>
  );
}
