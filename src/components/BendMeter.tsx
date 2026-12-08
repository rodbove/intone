const W = 120;
const H = 360;
const TOP = 16;
const BOTTOM = H - 16;

type Props = {
  cents: number | null;
  target: number;
  depth: number;
  tolerance: number;
};

export function bendRange(depth: number) {
  return { max: 50, min: -Math.max(100, Math.ceil((depth + 50) / 50) * 50) };
}

export function BendMeter({ cents, target, depth, tolerance }: Props) {
  const { max, min } = bendRange(depth);
  const y = (c: number) => TOP + ((max - Math.max(min, Math.min(max, c))) / (max - min)) * (BOTTOM - TOP);
  const ticks: number[] = [];
  for (let c = max; c >= min; c -= 25) ticks.push(c);
  const inBand = cents !== null && Math.abs(cents - target) <= tolerance;
  return (
    <svg className="bend-meter" viewBox={`0 0 ${W} ${H}`} preserveAspectRatio="xMidYMid meet">
      <rect x={44} y={TOP} width={28} height={BOTTOM - TOP} rx={6} fill="#26292e" />
      <rect
        x={44}
        y={y(target + tolerance)}
        width={28}
        height={y(target - tolerance) - y(target + tolerance)}
        fill="rgba(74,222,128,0.25)"
      />
      <line x1={40} x2={76} y1={y(0)} y2={y(0)} stroke="#9aa0a6" strokeWidth={1.5} />
      <line x1={40} x2={76} y1={y(-depth)} y2={y(-depth)} stroke="#60a5fa" strokeWidth={1.5} strokeDasharray="4 3" />
      {ticks.map((c) => (
        <g key={c}>
          <line x1={72} x2={c % 50 === 0 ? 82 : 77} y1={y(c)} y2={y(c)} stroke="#50555d" />
          {c % 50 === 0 && (
            <text x={86} y={y(c)} className="bend-meter__tick">
              {c > 0 ? `+${c}` : c}
            </text>
          )}
        </g>
      ))}
      {cents !== null && (
        <polygon
          points={`${36},${y(cents)} ${24},${y(cents) - 7} ${24},${y(cents) + 7}`}
          fill={inBand ? "#4ade80" : "#facc15"}
        />
      )}
      {cents !== null && <rect x={44} y={y(cents) - 2} width={28} height={4} rx={2} fill={inBand ? "#4ade80" : "#facc15"} />}
    </svg>
  );
}
