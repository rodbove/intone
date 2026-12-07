const W = 600;
const H = 80;
const M = 24;
const CX = W / 2;
const SPAN = (W - 2 * M) / 2;
const TOP = 26;
const BOT = 52;

function x(c: number) {
  return CX + (SPAN * Math.max(-50, Math.min(50, c))) / 50;
}

function color(cents: number, tolerance: number) {
  const a = Math.abs(cents);
  return a <= tolerance ? "var(--good)" : a <= 25 ? "var(--warn)" : "var(--bad)";
}

export function CentsMeter({ cents, tolerance = 10 }: { cents: number | null; tolerance?: number }) {
  const ticks = Array.from({ length: 11 }, (_, i) => -50 + i * 10);
  return (
    <svg className="cents-meter" viewBox={`0 0 ${W} ${H}`}>
      <rect x={x(-tolerance)} y={TOP} width={x(tolerance) - x(-tolerance)} height={BOT - TOP} fill="rgba(74,222,128,0.18)" />
      {ticks.map((c) => {
        const big = c === 0 || Math.abs(c) === 50;
        return (
          <g key={c}>
            <line
              x1={x(c)}
              x2={x(c)}
              y1={big ? TOP : (TOP + BOT) / 2}
              y2={BOT}
              stroke={big ? "#e8e6e3" : "#6b6f76"}
              strokeWidth={c === 0 ? 2 : 1}
            />
            {(Math.abs(c) % 25 === 0 || Math.abs(c) === 10) && (
              <text x={x(c)} y={BOT + 16} className="cents-meter__tick">
                {c > 0 ? `+${c}` : c}
              </text>
            )}
          </g>
        );
      })}
      <text x={M} y={16} className="cents-meter__side">♭ flat</text>
      <text x={W - M} y={16} className="cents-meter__side" textAnchor="end">sharp ♯</text>
      {cents !== null && (
        <>
          <line
            x1={x(cents)}
            x2={x(cents)}
            y1={TOP - 6}
            y2={BOT + 2}
            stroke={color(cents, tolerance)}
            strokeWidth={4}
            strokeLinecap="round"
          />
          <text x={CX} y={17} className="cents-meter__value" fill={color(cents, tolerance)}>
            {cents >= 0 ? "+" : ""}
            {cents.toFixed(1)}¢
          </text>
        </>
      )}
    </svg>
  );
}
