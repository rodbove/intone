import { SetupBar } from "./components/SetupBar";
import { useAudio } from "./hooks/useAudio";
import "./App.css";

export default function App() {
  const audio = useAudio();
  const { frame, status, error } = audio;

  return (
    <main className="app">
      <SetupBar
        devices={audio.devices}
        status={status}
        frame={frame}
        gateDb={audio.gateDb}
        onSelect={audio.select}
        onRefresh={audio.refreshDevices}
        onGate={audio.changeGate}
      />

      <section className="readout">
        <div className="readout__hz">{frame?.frequency ? `${frame.frequency.toFixed(2)} Hz` : "–"}</div>
        <div className="readout__meta">
          midi {frame?.midi ?? "–"} · cents {frame?.cents != null ? frame.cents.toFixed(1) : "–"} · clarity{" "}
          {frame?.clarity != null ? frame.clarity.toFixed(2) : "–"}
        </div>
      </section>

      <footer className="statusbar">
        {error
          ? `Audio error: ${error}`
          : status
            ? `Listening: ${status.deviceName} · ch ${status.channel + 1} · ${status.sampleRate} Hz`
            : "No input"}
      </footer>
    </main>
  );
}
