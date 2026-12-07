import type { Naming, Spelling } from "./engine";

const LETTERS = ["C", "C♯", "D", "E♭", "E", "F", "F♯", "G", "A♭", "A", "B♭", "B"];
const SHARPS = ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"];
const FLATS = ["C", "D♭", "D", "E♭", "E", "F", "G♭", "G", "A♭", "A", "B♭", "B"];
const SOLFEGE: Record<string, string> = { C: "Dó", D: "Ré", E: "Mi", F: "Fá", G: "Sol", A: "Lá", B: "Si" };

export function noteLabel(midi: number, naming: Naming, spelling?: Spelling) {
  const table = spelling === "sharps" ? SHARPS : spelling === "flats" ? FLATS : LETTERS;
  const base = table[((midi % 12) + 12) % 12];
  const octave = Math.floor(midi / 12) - 1;
  const name = naming === "solfege" ? SOLFEGE[base[0]] + base.slice(1) : base;
  return `${name}${octave}`;
}
