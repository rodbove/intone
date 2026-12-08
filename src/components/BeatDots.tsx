export function BeatDots({ beat, beatsPerBar, countIn }: { beat: number; beatsPerBar: number; countIn: boolean }) {
  if (beatsPerBar <= 0) return null;
  const current = ((beat % beatsPerBar) + beatsPerBar) % beatsPerBar;
  return (
    <div className={`beats ${countIn ? "beats--count-in" : ""}`}>
      {Array.from({ length: beatsPerBar }, (_, i) => (
        <span key={i} className={`beats__dot ${i === current ? "beats__dot--on" : ""} ${i === 0 ? "beats__dot--accent" : ""}`} />
      ))}
    </div>
  );
}
