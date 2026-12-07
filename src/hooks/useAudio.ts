import { useCallback, useEffect, useState } from "react";
import {
  engine,
  type AudioFrame,
  type AudioStatus,
  type InputDevice,
  type Settings,
} from "../lib/engine";

export function useAudio() {
  const [devices, setDevices] = useState<InputDevice[]>([]);
  const [status, setStatus] = useState<AudioStatus | null>(null);
  const [frame, setFrame] = useState<AudioFrame | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);

  const select = useCallback(async (deviceId: string | null, channel: number) => {
    try {
      setStatus(await engine.selectInput(deviceId, channel));
      setError(null);
    } catch (e) {
      setStatus(null);
      setError(String(e));
    }
  }, []);

  const refreshDevices = useCallback(async () => {
    try {
      setDevices(await engine.listInputDevices());
    } catch (e) {
      setError(String(e));
    }
  }, []);

  const updateSettings = useCallback((patch: Partial<Settings>) => {
    setSettings((prev) => {
      if (!prev) return prev;
      const next = { ...prev, ...patch };
      engine.setSettings(next);
      return next;
    });
  }, []);

  useEffect(() => {
    const unlisten = [engine.onFrame(setFrame), engine.onError(setError)];
    refreshDevices();
    engine.getSettings().then(setSettings);
    engine.status().then((s) => (s ? setStatus(s) : select(null, 0)));
    return () => unlisten.forEach((p) => p.then((f) => f()));
  }, []);

  return { devices, status, frame, error, settings, select, refreshDevices, updateSettings };
}
