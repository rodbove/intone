import type { NoteInfo } from "../lib/engine";

export type StaffNote = {
  note: Pick<NoteInfo, "staffPosition" | "accidental">;
  color?: string;
  caption?: string;
};

const S = 10;
const POS_MIN = -9;
const POS_MAX = 21;
const HEIGHT = ((POS_MAX - POS_MIN) / 2 + 3) * S;
const WIDTH = 190;
const X0 = 8;
const X1 = WIDTH - 8;
const INK = "#e8e6e3";
const ACC = { [-2]: "𝄫", [-1]: "♭", 0: "", 1: "♯", 2: "𝄪" } as Record<number, string>;
const FLAT_LIFT = 9.5;

function y(pos: number) {
  return HEIGHT / 2 - (pos - (POS_MIN + POS_MAX) / 2) * (S / 2);
}

function ledgerPositions(pos: number) {
  const out: number[] = [];
  for (let p = -2; p >= pos; p -= 2) out.push(p);
  for (let p = 10; p <= pos; p += 2) out.push(p);
  return out;
}

function Note({ note, color = INK, caption }: StaffNote, x: number) {
  const pos = note.staffPosition;
  const ny = y(pos);
  const up = pos < 4;
  const stemX = up ? x + 6 : x - 6;
  return (
    <g key={`${x}`}>
      {ledgerPositions(pos).map((lp) => (
        <line key={lp} x1={x - 10} x2={x + 10} y1={y(lp)} y2={y(lp)} stroke={color} strokeWidth={1} />
      ))}
      <ellipse cx={x} cy={ny} rx={6.6} ry={4.4} fill={color} transform={`rotate(-22 ${x} ${ny})`} />
      <line
        x1={stemX}
        x2={stemX}
        y1={up ? ny - 1.5 : ny + 1.5}
        y2={up ? ny - 34 : ny + 34}
        stroke={color}
        strokeWidth={1.2}
      />
      {note.accidental !== 0 && (
        <text x={x - 16} y={note.accidental < 0 ? ny - FLAT_LIFT : ny} className="staff__accidental" fill={color}>
          {ACC[note.accidental]}
        </text>
      )}
      {caption && (
        <text x={x} y={HEIGHT - 6} className="staff__caption" fill={color}>
          {caption}
        </text>
      )}
    </g>
  );
}

export function Staff({ notes }: { notes: StaffNote[] }) {
  const xs = notes.length === 1 ? [118] : notes.map((_, i) => 95 + i * 50);
  return (
    <svg className="staff" viewBox={`0 0 ${WIDTH} ${HEIGHT}`} preserveAspectRatio="xMidYMid meet">
      {[0, 2, 4, 6, 8].map((p) => (
        <line key={p} x1={X0} x2={X1} y1={y(p)} y2={y(p)} stroke={INK} strokeWidth={0.9} />
      ))}
      <text x={X0 + 4} y={y(2)} className="staff__clef" fill={INK}>
        𝄞
      </text>
      {notes.map((n, i) => Note(n, xs[i]))}
    </svg>
  );
}
