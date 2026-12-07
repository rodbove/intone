import { useRef } from "react";
import type { AudioFrame } from "../lib/engine";

export function useLastNote(frame: AudioFrame | null) {
  const last = useRef<Pick<AudioFrame, "written" | "concert"> | null>(null);
  if (frame?.written) last.current = { written: frame.written, concert: frame.concert };
  return last.current;
}
