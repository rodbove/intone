import { useCallback, useEffect, useState } from "react";
import {
  engine,
  type AudioFrame,
  type AudioStatus,
  type InputDevice,
  type Settings,
} from "../lib/engine";
import { getPref, setPref } from "../lib/prefs";

type SavedInput = { deviceId: string; channel: number };

export function useAudio() {
  const [devices, setDevices] = useState<InputDevice[]>([]);
  const [status, setStatus] = useState<AudioStatus | null>(null);
  const [frame, setFrame] = useState<AudioFrame | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);

  const open = useCallback(async (deviceId: string | null, channel: number, remember: boolean) => {
    try {
      const s = await engine.selectInput(deviceId, channel);
      setStatus(s);
      setError(null);
      if (remember) setPref("input", { deviceId: s.deviceId, channel: s.channel } satisfies SavedInput);
    } catch (e) {
      setStatus(null);
      setError(String(e));
    }
  }, []);

  const select = useCallback(
    (deviceId: string | null, channel: number) => open(deviceId, channel, true),
    [open],
  );

  const refreshDevices = useCallback(async () => {
    try {
      const list = await engine.listInputDevices();
      setDevices(list);
      return list;
    } catch (e) {
      setError(String(e));
      return [];
    }
  }, []);

  const updateSettings = useCallback((patch: Partial<Settings>) => {
    setSettings((prev) => {
      if (!prev) return prev;
      const next = { ...prev, ...patch };
      engine.setSettings(next);
      setPref("settings", next);
      return next;
    });
  }, []);

  useEffect(() => {
    const unlisten = [engine.onFrame(setFrame), engine.onError(setError)];

    (async () => {
      const saved = await getPref<Settings>("settings", await engine.getSettings());
      await engine.setSettings(saved);
      setSettings(saved);

      const list = await refreshDevices();
      const current = await engine.status();
      if (current) {
        setStatus(current);
        return;
      }
      const input = await getPref<SavedInput | null>("input", null);
      if (input && list.some((d) => d.id === input.deviceId)) {
        await open(input.deviceId, input.channel, false);
      } else {
        await open(null, 0, false);
      }
    })();

    return () => unlisten.forEach((p) => p.then((f) => f()));
  }, []);

  return { devices, status, frame, error, settings, select, refreshDevices, updateSettings };
}
