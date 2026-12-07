import { useState } from "react";
import "@fontsource/noto-music/music.css";
import { SetupBar } from "./components/SetupBar";
import { useAudio } from "./hooks/useAudio";
import { FreePlay } from "./pages/FreePlay";
import { Practice } from "./pages/Practice";
import type { PracticeConfig } from "./lib/engine";
import "./App.css";

type Tab = "free" | "practice";

export default function App() {
  const audio = useAudio();
  const { frame, status, error, settings } = audio;
  const [tab, setTab] = useState<Tab>("free");
  const [practiceConfig, setPracticeConfig] = useState<PracticeConfig>({
    low: 60,
    high: 84,
    accidentals: true,
    spelling: "flats",
    toleranceCents: 15,
    holdSecs: 0.6,
  });
  const [showName, setShowName] = useState(true);

  if (!settings) return null;

  return (
    <main className="app">
      <SetupBar
        devices={audio.devices}
        status={status}
        frame={frame}
        settings={settings}
        onSelect={audio.select}
        onRefresh={audio.refreshDevices}
        onSettings={audio.updateSettings}
      />

      <nav className="tabs">
        <button className={tab === "free" ? "active" : ""} onClick={() => setTab("free")}>
          Free play
        </button>
        <button className={tab === "practice" ? "active" : ""} onClick={() => setTab("practice")}>
          Practice
        </button>
      </nav>

      <section className="panel">
        {tab === "free" ? (
          <FreePlay frame={frame} settings={settings} />
        ) : (
          <Practice
            frame={frame}
            settings={settings}
            config={practiceConfig}
            onConfig={(patch) => setPracticeConfig((c) => ({ ...c, ...patch }))}
            showName={showName}
            onShowName={setShowName}
          />
        )}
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
