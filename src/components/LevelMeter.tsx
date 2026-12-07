const FLOOR = -80;

function pct(db: number) {
  return (Math.min(0, Math.max(FLOOR, db)) - FLOOR) / -FLOOR * 100;
}

export function LevelMeter({ levelDb, gateDb }: { levelDb: number; gateDb: number }) {
  const state = levelDb > -6 ? "clip" : levelDb >= gateDb ? "open" : "closed";
  return (
    <div className="level-meter" title={`${levelDb.toFixed(1)} dBFS`}>
      <div className={`level-meter__fill level-meter__fill--${state}`} style={{ width: `${pct(levelDb)}%` }} />
      <div className="level-meter__gate" style={{ left: `${pct(gateDb)}%` }} />
    </div>
  );
}
