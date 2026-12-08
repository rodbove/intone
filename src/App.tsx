import "@fontsource/noto-music/music.css";
import { SetupBar } from "./components/SetupBar";
import { useAudio } from "./hooks/useAudio";
import { usePersisted } from "./hooks/usePersisted";
import { FreePlay } from "./pages/FreePlay";
import { Practice } from "./pages/Practice";
import { Bend, DEFAULT_BEND, type BendSettings } from "./pages/Bend";
import { DEFAULT_SCALES, Scales, type ScalesConfig } from "./pages/Scales";
import { DEFAULT_LONG_TONES, LongTones, type LongToneConfig } from "./pages/LongTones";
import type { PracticeConfig } from "./lib/engine";
import "./App.css";

type Tab = "free" | "practice" | "longTones" | "scales" | "bend";

const TABS: { id: Tab; label: string }[] = [
  { id: "free", label: "Free play" },
  { id: "practice", label: "Practice" },
  { id: "longTones", label: "Long tones" },
  { id: "scales", label: "Scales" },
  { id: "bend", label: "Bends" },
];

const DEFAULT_PRACTICE: PracticeConfig = {
  low: 60,
  high: 84,
  accidentals: true,
  spelling: "flats",
  toleranceCents: 15,
  holdSecs: 0.6,
};

export default function App() {
  const audio = useAudio();
  const { frame, status, error, settings } = audio;
  const [tab, setTab] = usePersisted<Tab>("tab", "free");
  const [practiceConfig, setPracticeConfig] = usePersisted<PracticeConfig>("practice", DEFAULT_PRACTICE);
  const [showName, setShowName] = usePersisted("showTargetName", true);
  const [bend, setBend] = usePersisted<BendSettings>("bend", DEFAULT_BEND);
  const [scales, setScales] = usePersisted<ScalesConfig>("scales", DEFAULT_SCALES);
  const [longTones, setLongTones] = usePersisted<LongToneConfig>("longTones", DEFAULT_LONG_TONES);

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
        {TABS.map((t) => (
          <button key={t.id} className={tab === t.id ? "active" : ""} onClick={() => setTab(t.id)}>
            {t.label}
          </button>
        ))}
      </nav>

      <section className="panel">
        {tab === "free" && <FreePlay frame={frame} settings={settings} />}
        {tab === "longTones" && (
          <LongTones
            frame={frame}
            settings={settings}
            config={longTones}
            onConfig={(patch) => setLongTones((c) => ({ ...c, ...patch }))}
          />
        )}
        {tab === "bend" && (
          <Bend
            frame={frame}
            settings={settings}
            config={bend}
            onConfig={(patch) => setBend((c) => ({ ...c, ...patch }))}
          />
        )}
        {tab === "scales" && (
          <Scales
            frame={frame}
            settings={settings}
            config={scales}
            onConfig={(patch) => setScales((c) => ({ ...c, ...patch }))}
          />
        )}
        {tab === "practice" && (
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
