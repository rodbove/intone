import { useCallback, useEffect, useState } from "react";
import { engine, type AudioFrame, type AudioStatus, type InputDevice } from "../lib/engine";

export function useAudio() {
  const [devices, setDevices] = useState<InputDevice[]>([]);
  const [status, setStatus] = useState<AudioStatus | null>(null);
  const [frame, setFrame] = useState<AudioFrame | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [gateDb, setGateDb] = useState(-50);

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

  const changeGate = useCallback((db: number) => {
    setGateDb(db);
    engine.setGate(db);
  }, []);

  useEffect(() => {
    const unlisten = [engine.onFrame(setFrame), engine.onError(setError)];
    refreshDevices();
    engine.status().then((s) => (s ? setStatus(s) : select(null, 0)));
    engine.setGate(gateDb);
    return () => unlisten.forEach((p) => p.then((f) => f()));
  }, []);

  return { devices, status, frame, error, gateDb, select, refreshDevices, changeGate };
}
