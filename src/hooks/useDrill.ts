import { useEffect, useState } from "react";
import {
  engine,
  type AudioFrame,
  type ClickConfig,
  type DrillConfig,
  type DrillSpec,
  type DrillStarted,
  type StepInfo,
} from "../lib/engine";

export function useDrill(frame: AudioFrame | null, spec: DrillSpec, config: DrillConfig, click: ClickConfig, naming: string) {
  const [preview, setPreview] = useState<StepInfo[]>([]);
  const [started, setStarted] = useState<DrillStarted | null>(null);
  const [error, setError] = useState<string | null>(null);
  const key = JSON.stringify(spec);

  useEffect(() => {
    let alive = true;
    engine
      .drillBuild(spec)
      .then((steps) => alive && setPreview(steps))
      .catch((e) => alive && setError(String(e)));
    setStarted(null);
    return () => {
      alive = false;
    };
  }, [key, naming]);

  useEffect(() => () => void engine.drillStop(), []);

  const view = frame?.drill;
  const live = started && view && view.id === started.id ? view : null;
  const running = live?.running ?? false;

  const start = async () => {
    setError(null);
    try {
      setStarted(await engine.drillStart(spec, config, click));
    } catch (e) {
      setError(String(e));
    }
  };

  const stop = () => engine.drillStop();

  return { steps: live ? started!.steps : preview, live, running, start, stop, error };
}
