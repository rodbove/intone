import type { Pattern, ScaleKind } from "./engine";

export const SCALE_GROUPS: { label: string; kinds: { value: ScaleKind; label: string }[] }[] = [
  {
    label: "Major modes",
    kinds: [
      { value: "major", label: "Major (Ionian)" },
      { value: "dorian", label: "Dorian" },
      { value: "phrygian", label: "Phrygian" },
      { value: "lydian", label: "Lydian" },
      { value: "mixolydian", label: "Mixolydian" },
      { value: "naturalMinor", label: "Natural minor (Aeolian)" },
      { value: "locrian", label: "Locrian" },
    ],
  },
  {
    label: "Minor",
    kinds: [
      { value: "harmonicMinor", label: "Harmonic minor" },
      { value: "melodicMinor", label: "Melodic minor" },
    ],
  },
  {
    label: "Jazz modes",
    kinds: [
      { value: "lydianDominant", label: "Lydian dominant" },
      { value: "halfDiminished", label: "Half diminished (Locrian ♮2)" },
      { value: "altered", label: "Altered" },
      { value: "phrygianDominant", label: "Phrygian dominant" },
      { value: "bebopDominant", label: "Bebop dominant" },
    ],
  },
  {
    label: "Pentatonic and blues",
    kinds: [
      { value: "majorPentatonic", label: "Major pentatonic" },
      { value: "minorPentatonic", label: "Minor pentatonic" },
      { value: "blues", label: "Blues" },
      { value: "majorBlues", label: "Major blues" },
    ],
  },
  {
    label: "Symmetric",
    kinds: [
      { value: "wholeTone", label: "Whole tone" },
      { value: "diminishedHalfWhole", label: "Diminished (half-whole)" },
      { value: "diminishedWholeHalf", label: "Diminished (whole-half)" },
      { value: "chromatic", label: "Chromatic" },
    ],
  },
];

export const PATTERNS: { id: string; label: string; pattern: Pattern }[] = [
  { id: "straight", label: "Scale", pattern: { kind: "straight" } },
  { id: "2nds", label: "2nds (pairs)", pattern: { kind: "intervals", size: 2, alternate: false } },
  { id: "3rds", label: "3rds", pattern: { kind: "intervals", size: 3, alternate: false } },
  { id: "3rds-alt", label: "3rds, alternating", pattern: { kind: "intervals", size: 3, alternate: true } },
  { id: "4ths", label: "4ths", pattern: { kind: "intervals", size: 4, alternate: false } },
  { id: "4ths-alt", label: "4ths, alternating", pattern: { kind: "intervals", size: 4, alternate: true } },
  { id: "5ths", label: "5ths", pattern: { kind: "intervals", size: 5, alternate: false } },
  { id: "6ths", label: "6ths", pattern: { kind: "intervals", size: 6, alternate: false } },
  { id: "octaves", label: "Octaves", pattern: { kind: "intervals", size: 8, alternate: false } },
  { id: "groups3", label: "Groups of 3", pattern: { kind: "groups", size: 3 } },
  { id: "groups4", label: "Groups of 4", pattern: { kind: "groups", size: 4 } },
  { id: "triads", label: "Triads on each degree", pattern: { kind: "triads" } },
  { id: "sevenths", label: "7th chords on each degree", pattern: { kind: "sevenths" } },
  { id: "fromRoot", label: "Each degree from the root", pattern: { kind: "fromRoot" } },
];

export const DIRECTIONS = [
  { value: "up", label: "Up" },
  { value: "down", label: "Down" },
  { value: "upDown", label: "Up and down" },
  { value: "random", label: "Random order" },
] as const;
