import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { NoteInfo } from "../lib/engine";
import { signatureAccidental } from "../lib/notes";

export type ScoreItem = {
  note: Pick<NoteInfo, "staffPosition" | "accidental" | "letter"> | null;
  color?: string;
  label?: string;
};

type Props = {
  items: ScoreItem[];
  keySignature: number | null;
  active?: number;
  spacing?: number;
};

const S = 9;
const INK = "#e8e6e3";
const ACTIVE_BG = "rgba(96, 165, 250, 0.18)";
const ACC: Record<number, string> = { [-2]: "𝄫", [-1]: "♭", 0: "♮", 1: "♯", 2: "𝄪" };
const SHARP_POS = [8, 5, 9, 6, 3, 7, 4];
const FLAT_POS = [4, 7, 3, 6, 2, 5, 1];
const CLEF_W = 36;
const FLAT_LIFT = 7;

function accY(symbol: string, y: number) {
  return symbol === "♭" || symbol === "𝄫" ? y - FLAT_LIFT : y;
}
const SIG_W = 9;

function shownAccidental(note: NonNullable<ScoreItem["note"]>, signature: number | null) {
  const expected = signature === null ? 0 : signatureAccidental(signature, note.letter);
  return note.accidental === expected ? null : ACC[note.accidental];
}

function ledgers(pos: number) {
  const out: number[] = [];
  for (let p = -2; p >= pos; p -= 2) out.push(p);
  for (let p = 10; p <= pos; p += 2) out.push(p);
  return out;
}

function Line({
  items,
  offset,
  signature,
  active,
  width,
  spacing,
  posMin,
  posMax,
  labels,
}: {
  items: ScoreItem[];
  offset: number;
  signature: number | null;
  active?: number;
  width: number;
  spacing: number;
  posMin: number;
  posMax: number;
  labels: boolean;
}) {
  const top = (posMax - 8) * (S / 2) + 30;
  const height = top + (8 - posMin) * (S / 2) + 26 + (labels ? 14 : 0);
  const y = (pos: number) => top + (8 - pos) * (S / 2);
  const sigCount = signature ? Math.abs(signature) : 0;
  const x0 = CLEF_W + sigCount * SIG_W + 14;
  const sigPos = signature && signature > 0 ? SHARP_POS : FLAT_POS;
  return (
    <svg className="score__line" width={width} height={height} viewBox={`0 0 ${width} ${height}`}>
      {[0, 2, 4, 6, 8].map((p) => (
        <line key={p} x1={4} x2={width - 4} y1={y(p)} y2={y(p)} stroke={INK} strokeWidth={0.9} />
      ))}
      <text x={8} y={y(2)} className="score__clef" fill={INK}>
        𝄞
      </text>
      {sigPos.slice(0, sigCount).map((p, i) => (
        <text key={i} x={CLEF_W + 6 + i * SIG_W} y={accY(signature! > 0 ? "♯" : "♭", y(p))} className="score__acc" fill={INK}>
          {signature! > 0 ? "♯" : "♭"}
        </text>
      ))}
      {items.map((item, i) => {
        const x = x0 + spacing / 2 + i * spacing;
        const index = offset + i;
        const color = item.color ?? INK;
        const isActive = index === active;
        return (
          <g key={index}>
            {isActive && (
              <rect x={x - spacing / 2 + 1} y={4} width={spacing - 2} height={height - 8} rx={5} fill={ACTIVE_BG} />
            )}
            {item.note ? (
              <>
                {ledgers(item.note.staffPosition).map((lp) => (
                  <line key={lp} x1={x - 9} x2={x + 9} y1={y(lp)} y2={y(lp)} stroke={color} strokeWidth={1} />
                ))}
                <ellipse
                  cx={x}
                  cy={y(item.note.staffPosition)}
                  rx={5.8}
                  ry={4}
                  fill={isActive ? color : "none"}
                  stroke={color}
                  strokeWidth={1.6}
                  transform={`rotate(-20 ${x} ${y(item.note.staffPosition)})`}
                />
                {(() => {
                  const symbol = shownAccidental(item.note, signature);
                  return (
                    symbol && (
                      <text x={x - 13} y={accY(symbol, y(item.note.staffPosition))} className="score__acc" fill={color}>
                        {symbol}
                      </text>
                    )
                  );
                })()}
              </>
            ) : (
              <text x={x} y={y(4)} className="score__rest" fill={color}>
                𝄽
              </text>
            )}
            {labels && item.label && (
              <text x={x} y={height - 8} className="score__label" fill={item.color ?? "#9aa0a6"}>
                {item.label}
              </text>
            )}
          </g>
        );
      })}
    </svg>
  );
}

export function ScoreStaff({ items, keySignature, active, spacing = 34 }: Props) {
  const ref = useRef<HTMLDivElement>(null);
  const lineRefs = useRef<(HTMLDivElement | null)[]>([]);
  const [width, setWidth] = useState(600);

  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    const ro = new ResizeObserver(() => setWidth(el.clientWidth));
    ro.observe(el);
    setWidth(el.clientWidth);
    return () => ro.disconnect();
  }, []);

  const sigCount = keySignature ? Math.abs(keySignature) : 0;
  const usable = width - (CLEF_W + sigCount * SIG_W + 14) - 8;
  const perLine = Math.max(1, Math.floor(usable / spacing));
  const lines: ScoreItem[][] = [];
  for (let i = 0; i < items.length; i += perLine) lines.push(items.slice(i, i + perLine));

  const positions = items.flatMap((it) => (it.note ? [it.note.staffPosition] : []));
  const posMin = Math.min(-2, ...positions);
  const posMax = Math.max(10, ...positions);
  const labels = items.some((it) => it.label);
  const activeLine = active !== undefined ? Math.floor(active / perLine) : -1;

  useEffect(() => {
    if (activeLine >= 0) lineRefs.current[activeLine]?.scrollIntoView({ block: "nearest", behavior: "smooth" });
  }, [activeLine]);

  return (
    <div className="score" ref={ref}>
      {lines.map((line, i) => (
        <div key={i} ref={(el) => void (lineRefs.current[i] = el)}>
          <Line
            items={line}
            offset={i * perLine}
            signature={keySignature}
            active={active}
            width={width}
            spacing={spacing}
            posMin={posMin}
            posMax={posMax}
            labels={labels}
          />
        </div>
      ))}
      {items.length === 0 && <div className="score__empty">No notes</div>}
    </div>
  );
}
