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

const SHARP_ORDER = [3, 0, 4, 1, 5, 2, 6];
const FLAT_ORDER = [6, 2, 5, 1, 4, 0, 3];

export function signatureAccidental(signature: number, letter: number) {
  const order = signature > 0 ? SHARP_ORDER : FLAT_ORDER;
  return order.slice(0, Math.abs(signature)).includes(letter) ? Math.sign(signature) : 0;
}

export function signatureLabel(signature: number | null) {
  if (signature === null) return "No key signature (accidentals)";
  if (signature === 0) return "No sharps or flats";
  const n = Math.abs(signature);
  return `${n} ${signature > 0 ? "sharp" : "flat"}${n > 1 ? "s" : ""}`;
}

const LETTER_NAMES = ["C", "D", "E", "F", "G", "A", "B"];
const ACC_NAMES: Record<number, string> = { [-2]: "𝄫", [-1]: "♭", 0: "", 1: "♯", 2: "𝄪" };

export function pitchClassLabel(letter: number, accidental: number, naming: Naming) {
  const base = LETTER_NAMES[letter];
  const name = naming === "solfege" ? SOLFEGE[base] : base;
  return `${name}${ACC_NAMES[accidental] ?? ""}`;
}

export const ROOTS: { letter: number; accidental: number }[] = [
  [0, 0],
  [0, 1],
  [1, -1],
  [1, 0],
  [1, 1],
  [2, -1],
  [2, 0],
  [3, 0],
  [3, 1],
  [4, -1],
  [4, 0],
  [4, 1],
  [5, -1],
  [5, 0],
  [5, 1],
  [6, -1],
  [6, 0],
].map(([letter, accidental]) => ({ letter, accidental }));

export function noteRef(midi: number, spelling: Spelling) {
  const pc = ((midi % 12) + 12) % 12;
  const name = (spelling === "sharps" ? SHARPS : FLATS)[pc];
  const letter = LETTER_NAMES.indexOf(name[0]);
  const accidental = name.length > 1 ? (name[1] === "♯" ? 1 : -1) : 0;
  return { letter, accidental, octave: Math.floor(midi / 12) - 1 };
}
