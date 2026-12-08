import { useEffect, useRef } from "react";
import { bendRange } from "./BendMeter";

const LENGTH = 320;

type Point = { cents: number | null; target: number | null };

type Props = {
  cents: number | null;
  target: number | null;
  depth: number;
  tolerance: number;
  tick: unknown;
};

export function BendGraph({ cents, target, depth, tolerance, tick }: Props) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const points = useRef<Point[]>(Array.from({ length: LENGTH }, () => ({ cents: null, target: null })));

  useEffect(() => {
    points.current.push({ cents, target });
    if (points.current.length > LENGTH) points.current.shift();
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
    const { max, min } = bendRange(depth);
    const yOf = (v: number) => 8 + ((max - Math.max(min, Math.min(max, v))) / (max - min)) * (h - 16);
    const step = w / (LENGTH - 1);

    g.strokeStyle = "#33363c";
    g.fillStyle = "#6b6f76";
    g.font = "10px sans-serif";
    for (let v = max; v >= min; v -= 50) {
      g.beginPath();
      g.moveTo(0, yOf(v));
      g.lineTo(w, yOf(v));
      g.stroke();
      g.fillText(`${v > 0 ? "+" : ""}${v}¢`, 4, v === max ? yOf(v) + 12 : yOf(v) - 3);
    }

    g.fillStyle = "rgba(74,222,128,0.16)";
    let run: number[] = [];
    const flush = () => {
      if (run.length === 0) return;
      g.beginPath();
      run.forEach((i, k) => {
        const x = i * step;
        const yTop = yOf(points.current[i].target! + tolerance);
        if (k === 0) g.moveTo(x, yTop);
        else g.lineTo(x, yTop);
      });
      [...run].reverse().forEach((i) => g.lineTo(i * step, yOf(points.current[i].target! - tolerance)));
      g.closePath();
      g.fill();
      run = [];
    };
    points.current.forEach((p, i) => {
      if (p.target === null) flush();
      else run.push(i);
    });
    flush();

    const line = (key: keyof Point, color: string, width: number, dash: number[]) => {
      g.strokeStyle = color;
      g.lineWidth = width;
      g.setLineDash(dash);
      g.beginPath();
      let drawing = false;
      points.current.forEach((p, i) => {
        const v = p[key];
        if (v === null) {
          drawing = false;
          return;
        }
        if (drawing) g.lineTo(i * step, yOf(v));
        else g.moveTo(i * step, yOf(v));
        drawing = true;
      });
      g.stroke();
      g.setLineDash([]);
    };
    line("target", "#60a5fa", 1.5, [5, 4]);
    line("cents", "#4ade80", 2.2, []);
  }

  return <canvas ref={canvas} className="bend-graph" />;
}
