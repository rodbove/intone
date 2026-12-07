import { useCallback, useEffect, useState } from "react";
import { getPref, setPref } from "../lib/prefs";

export function usePersisted<T>(key: string, fallback: T) {
  const [value, setValue] = useState<T>(fallback);
  const [ready, setReady] = useState(false);

  useEffect(() => {
    getPref(key, fallback).then((v) => {
      setValue(v);
      setReady(true);
    });
  }, [key]);

  const update = useCallback(
    (next: T | ((prev: T) => T)) => {
      setValue((prev) => {
        const v = typeof next === "function" ? (next as (p: T) => T)(prev) : next;
        setPref(key, v);
        return v;
      });
    },
    [key],
  );

  return [value, update, ready] as const;
}
