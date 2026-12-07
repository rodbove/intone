import { useEffect, useRef } from "react";

const LENGTH = 200;

export function PitchHistory({ cents, tick }: { cents: number | null; tick: unknown }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const values = useRef<(number | null)[]>(Array(LENGTH).fill(null));

  useEffect(() => {
    values.current.push(cents);
    if (values.current.length > LENGTH) values.current.shift();
    draw();
  }, [tick]);

  function draw() {
    const c = canvas.current;
    if (!c) return;
    const dpr = window.devicePixelRatio || 1;
    const w = c.clientWidth;
    const h = c.clientHeight;
    if (c.width !== w * dpr || c.height !== h * dpr) {
      c.width = w * dpr;
      c.height = h * dpr;
    }
    const g = c.getContext("2d")!;
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    g.clearRect(0, 0, w, h);
    const mid = h / 2;
    const yOf = (v: number) => mid - (Math.max(-50, Math.min(50, v)) / 50) * (mid - 4);

    g.fillStyle = "rgba(74,222,128,0.12)";
    g.fillRect(0, yOf(10), w, yOf(-10) - yOf(10));
    g.strokeStyle = "#50555d";
    g.setLineDash([4, 4]);
    g.beginPath();
    g.moveTo(0, mid);
    g.lineTo(w, mid);
    g.stroke();
    g.setLineDash([]);

    g.strokeStyle = "#60a5fa";
    g.lineWidth = 2;
    g.beginPath();
    let drawing = false;
    const step = w / (LENGTH - 1);
    values.current.forEach((v, i) => {
      if (v === null) {
        drawing = false;
        return;
      }
      const px = i * step;
      const py = yOf(v);
      if (drawing) g.lineTo(px, py);
      else g.moveTo(px, py);
      drawing = true;
    });
    g.stroke();

    g.fillStyle = "#6b6f76";
    g.font = "10px sans-serif";
    g.fillText("+50¢", 4, 12);
    g.fillText("-50¢", 4, h - 5);
  }

  return <canvas ref={canvas} className="pitch-history" />;
}
