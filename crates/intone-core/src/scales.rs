#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::music::{LETTER_PC, Note, Spelling};

const SHARP_ORDER: [u8; 7] = [3, 0, 4, 1, 5, 2, 6];
const FLAT_ORDER: [u8; 7] = [6, 2, 5, 1, 4, 0, 3];
const SEVEN: [u8; 7] = [0, 1, 2, 3, 4, 5, 6];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct PitchClass {
    pub letter: u8,
    pub accidental: i8,
}

impl PitchClass {
    pub const fn new(letter: u8, accidental: i8) -> Self {
        Self { letter, accidental }
    }

    fn semitone(&self) -> i32 {
        LETTER_PC[self.letter as usize % 7] + self.accidental as i32
    }

    pub fn at_octave(&self, octave: i8) -> Note {
        Note {
            letter: self.letter % 7,
            accidental: self.accidental,
            octave,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum ScaleKind {
    Major,
    Dorian,
    Phrygian,
    Lydian,
    Mixolydian,
    NaturalMinor,
    Locrian,
    HarmonicMinor,
    MelodicMinor,
    LydianDominant,
    HalfDiminished,
    Altered,
    PhrygianDominant,
    MajorPentatonic,
    MinorPentatonic,
    Blues,
    MajorBlues,
    BebopDominant,
    WholeTone,
    DiminishedHalfWhole,
    DiminishedWholeHalf,
    Chromatic,
}

pub struct ScaleShape {
    pub semitones: &'static [i32],
    pub letters: &'static [u8],
    pub degrees: &'static [&'static str],
    pub signature_from: Option<ScaleKind>,
}

const fn shape(
    semitones: &'static [i32],
    letters: &'static [u8],
    degrees: &'static [&'static str],
    signature_from: Option<ScaleKind>,
) -> ScaleShape {
    ScaleShape {
        semitones,
        letters,
        degrees,
        signature_from,
    }
}

impl ScaleKind {
    pub const ALL: [ScaleKind; 22] = [
        ScaleKind::Major,
        ScaleKind::Dorian,
        ScaleKind::Phrygian,
        ScaleKind::Lydian,
        ScaleKind::Mixolydian,
        ScaleKind::NaturalMinor,
        ScaleKind::Locrian,
        ScaleKind::HarmonicMinor,
        ScaleKind::MelodicMinor,
        ScaleKind::LydianDominant,
        ScaleKind::HalfDiminished,
        ScaleKind::Altered,
        ScaleKind::PhrygianDominant,
        ScaleKind::MajorPentatonic,
        ScaleKind::MinorPentatonic,
        ScaleKind::Blues,
        ScaleKind::MajorBlues,
        ScaleKind::BebopDominant,
        ScaleKind::WholeTone,
        ScaleKind::DiminishedHalfWhole,
        ScaleKind::DiminishedWholeHalf,
        ScaleKind::Chromatic,
    ];

    pub fn shape(&self) -> ScaleShape {
        use ScaleKind::*;
        match self {
            Major => shape(
                &[0, 2, 4, 5, 7, 9, 11],
                &SEVEN,
                &["1", "2", "3", "4", "5", "6", "7"],
                Some(Major),
            ),
            Dorian => shape(
                &[0, 2, 3, 5, 7, 9, 10],
                &SEVEN,
                &["1", "2", "♭3", "4", "5", "6", "♭7"],
                Some(Dorian),
            ),
            Phrygian => shape(
                &[0, 1, 3, 5, 7, 8, 10],
                &SEVEN,
                &["1", "♭2", "♭3", "4", "5", "♭6", "♭7"],
                Some(Phrygian),
            ),
            Lydian => shape(
                &[0, 2, 4, 6, 7, 9, 11],
                &SEVEN,
                &["1", "2", "3", "♯4", "5", "6", "7"],
                Some(Lydian),
            ),
            Mixolydian => shape(
                &[0, 2, 4, 5, 7, 9, 10],
                &SEVEN,
                &["1", "2", "3", "4", "5", "6", "♭7"],
                Some(Mixolydian),
            ),
            NaturalMinor => shape(
                &[0, 2, 3, 5, 7, 8, 10],
                &SEVEN,
                &["1", "2", "♭3", "4", "5", "♭6", "♭7"],
                Some(NaturalMinor),
            ),
            Locrian => shape(
                &[0, 1, 3, 5, 6, 8, 10],
                &SEVEN,
                &["1", "♭2", "♭3", "4", "♭5", "♭6", "♭7"],
                Some(Locrian),
            ),
            HarmonicMinor => shape(
                &[0, 2, 3, 5, 7, 8, 11],
                &SEVEN,
                &["1", "2", "♭3", "4", "5", "♭6", "7"],
                Some(NaturalMinor),
            ),
            MelodicMinor => shape(
                &[0, 2, 3, 5, 7, 9, 11],
                &SEVEN,
                &["1", "2", "♭3", "4", "5", "6", "7"],
                Some(NaturalMinor),
            ),
            LydianDominant => shape(
                &[0, 2, 4, 6, 7, 9, 10],
                &SEVEN,
                &["1", "2", "3", "♯4", "5", "6", "♭7"],
                None,
            ),
            HalfDiminished => shape(
                &[0, 2, 3, 5, 6, 8, 10],
                &SEVEN,
                &["1", "2", "♭3", "4", "♭5", "♭6", "♭7"],
                None,
            ),
            Altered => shape(
                &[0, 1, 3, 4, 6, 8, 10],
                &SEVEN,
                &["1", "♭9", "♯9", "3", "♭5", "♯5", "♭7"],
                None,
            ),
            PhrygianDominant => shape(
                &[0, 1, 4, 5, 7, 8, 10],
                &SEVEN,
                &["1", "♭2", "3", "4", "5", "♭6", "♭7"],
                None,
            ),
            MajorPentatonic => shape(
                &[0, 2, 4, 7, 9],
                &[0, 1, 2, 4, 5],
                &["1", "2", "3", "5", "6"],
                Some(Major),
            ),
            MinorPentatonic => shape(
                &[0, 3, 5, 7, 10],
                &[0, 2, 3, 4, 6],
                &["1", "♭3", "4", "5", "♭7"],
                Some(NaturalMinor),
            ),
            Blues => shape(
                &[0, 3, 5, 6, 7, 10],
                &[0, 2, 3, 4, 4, 6],
                &["1", "♭3", "4", "♭5", "5", "♭7"],
                None,
            ),
            MajorBlues => shape(
                &[0, 2, 3, 4, 7, 9],
                &[0, 1, 2, 2, 4, 5],
                &["1", "2", "♭3", "3", "5", "6"],
                None,
            ),
            BebopDominant => shape(
                &[0, 2, 4, 5, 7, 9, 10, 11],
                &[0, 1, 2, 3, 4, 5, 6, 6],
                &["1", "2", "3", "4", "5", "6", "♭7", "7"],
                None,
            ),
            WholeTone => shape(
                &[0, 2, 4, 6, 8, 10],
                &[0, 1, 2, 3, 4, 6],
                &["1", "2", "3", "♯4", "♯5", "♭7"],
                None,
            ),
            DiminishedHalfWhole => shape(
                &[0, 1, 3, 4, 6, 7, 9, 10],
                &[0, 1, 2, 2, 3, 4, 5, 6],
                &["1", "♭2", "♯2", "3", "♯4", "5", "6", "♭7"],
                None,
            ),
            DiminishedWholeHalf => shape(
                &[0, 2, 3, 5, 6, 8, 9, 11],
                &[0, 1, 2, 3, 4, 5, 5, 6],
                &["1", "2", "♭3", "4", "♭5", "♭6", "6", "7"],
                None,
            ),
            Chromatic => shape(
                &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
                &[],
                &[
                    "1", "♭2", "2", "♭3", "3", "4", "♭5", "5", "♭6", "6", "♭7", "7",
                ],
                None,
            ),
        }
    }

    pub fn label(&self) -> &'static str {
        use ScaleKind::*;
        match self {
            Major => "Major (Ionian)",
            Dorian => "Dorian",
            Phrygian => "Phrygian",
            Lydian => "Lydian",
            Mixolydian => "Mixolydian",
            NaturalMinor => "Natural minor (Aeolian)",
            Locrian => "Locrian",
            HarmonicMinor => "Harmonic minor",
            MelodicMinor => "Melodic minor",
            LydianDominant => "Lydian dominant",
            HalfDiminished => "Half diminished (Locrian ♮2)",
            Altered => "Altered",
            PhrygianDominant => "Phrygian dominant",
            MajorPentatonic => "Major pentatonic",
            MinorPentatonic => "Minor pentatonic",
            Blues => "Blues",
            MajorBlues => "Major blues",
            BebopDominant => "Bebop dominant",
            WholeTone => "Whole tone",
            DiminishedHalfWhole => "Diminished (half-whole)",
            DiminishedWholeHalf => "Diminished (whole-half)",
            Chromatic => "Chromatic",
        }
    }
}

fn spell(root: PitchClass, letter_offset: u8, semitones: i32) -> (u8, i8, i8) {
    let steps = root.letter as i32 + letter_offset as i32;
    let letter = steps.rem_euclid(7) as u8;
    let carry = steps.div_euclid(7);
    let natural = LETTER_PC[letter as usize] + 12 * carry;
    let accidental = root.semitone() + semitones - natural;
    (letter, accidental as i8, carry as i8)
}

pub fn scale_degrees(root: PitchClass, kind: ScaleKind) -> Vec<(PitchClass, i8)> {
    let shape = kind.shape();
    if shape.letters.is_empty() {
        let spelling = if root.accidental < 0 || (root.letter == 3 && root.accidental == 0) {
            Spelling::Flats
        } else {
            Spelling::Sharps
        };
        let base = root.at_octave(4).midi();
        return shape
            .semitones
            .iter()
            .map(|s| {
                let n = Note::from_midi(base + s, spelling);
                (PitchClass::new(n.letter, n.accidental), n.octave - 4)
            })
            .collect();
    }
    shape
        .semitones
        .iter()
        .zip(shape.letters)
        .map(|(&s, &l)| {
            let (letter, accidental, carry) = spell(root, l, s);
            (PitchClass::new(letter, accidental), carry)
        })
        .collect()
}

pub fn scale_notes(root: PitchClass, kind: ScaleKind, octave: i8, octaves: u8) -> Vec<Note> {
    let degrees = scale_degrees(root, kind);
    let mut out = Vec::with_capacity(degrees.len() * octaves as usize + 1);
    for o in 0..octaves.max(1) as i8 {
        for (pc, carry) in &degrees {
            out.push(pc.at_octave(octave + o + carry));
        }
    }
    out.push(root.at_octave(octave + octaves.max(1) as i8));
    out
}

pub fn key_signature(root: PitchClass, kind: ScaleKind) -> Option<i8> {
    let reference = kind.shape().signature_from?;
    let degrees = scale_degrees(root, reference);
    let accidentals: Vec<(u8, i8)> = degrees
        .iter()
        .filter(|(pc, _)| pc.accidental != 0)
        .map(|(pc, _)| (pc.letter, pc.accidental))
        .collect();
    let Some(&(_, sign)) = accidentals.first() else {
        return Some(0);
    };
    if sign.abs() != 1 || accidentals.iter().any(|&(_, a)| a != sign) {
        return None;
    }
    let order = if sign > 0 { &SHARP_ORDER } else { &FLAT_ORDER };
    let count = accidentals.len();
    let expected = &order[..count];
    let ok = accidentals.iter().all(|(l, _)| expected.contains(l));
    ok.then_some(count as i8 * sign)
}

pub fn signature_accidental(signature: i8, letter: u8) -> i8 {
    let count = signature.unsigned_abs() as usize;
    let order = if signature > 0 {
        &SHARP_ORDER
    } else {
        &FLAT_ORDER
    };
    if order[..count.min(7)].contains(&letter) {
        signature.signum()
    } else {
        0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "camelCase"))]
pub enum Pattern {
    Straight,
    Intervals { size: u8, alternate: bool },
    Groups { size: u8 },
    Triads,
    Sevenths,
    FromRoot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum Direction {
    Up,
    Down,
    UpDown,
    Random,
}

fn groups(notes: &[Note], pattern: Pattern) -> Vec<Vec<Note>> {
    let n = notes.len();
    let pick = |idx: &[usize]| idx.iter().map(|&i| notes[i]).collect::<Vec<_>>();
    match pattern {
        Pattern::Straight => notes.iter().map(|&x| vec![x]).collect(),
        Pattern::Intervals { size, alternate } => {
            let step = size.max(2) as usize - 1;
            (0..n.saturating_sub(step))
                .map(|i| {
                    if alternate && i % 2 == 1 {
                        pick(&[i + step, i])
                    } else {
                        pick(&[i, i + step])
                    }
                })
                .collect()
        }
        Pattern::Groups { size } => {
            let size = size.max(2) as usize;
            (0..(n + 1).saturating_sub(size))
                .map(|i| pick(&(i..i + size).collect::<Vec<_>>()))
                .collect()
        }
        Pattern::Triads => (0..n.saturating_sub(4))
            .map(|i| pick(&[i, i + 2, i + 4]))
            .collect(),
        Pattern::Sevenths => (0..n.saturating_sub(6))
            .map(|i| pick(&[i, i + 2, i + 4, i + 6]))
            .collect(),
        Pattern::FromRoot => (1..n).map(|i| pick(&[0, i])).collect(),
    }
}

fn flatten_joined(up: Vec<Vec<Note>>, down: Vec<Vec<Note>>) -> Vec<Note> {
    let mut out: Vec<Note> = up.into_iter().flatten().collect();
    let mut rest = down.into_iter().flatten().peekable();
    if out.last().is_some() && out.last() == rest.peek() {
        rest.next();
    }
    out.extend(rest);
    out
}

pub fn exercise(notes: &[Note], pattern: Pattern, direction: Direction, seed: u64) -> Vec<Note> {
    let reversed: Vec<Note> = notes.iter().rev().copied().collect();
    match direction {
        Direction::Up => groups(notes, pattern).concat(),
        Direction::Down => groups(&reversed, pattern).concat(),
        Direction::UpDown => flatten_joined(groups(notes, pattern), groups(&reversed, pattern)),
        Direction::Random => {
            let mut g = groups(notes, pattern);
            shuffle(&mut g, seed);
            g.concat()
        }
    }
}

pub(crate) fn xorshift(state: &mut u64) -> u64 {
    let mut x = *state | 1;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

fn shuffle<T: PartialEq>(items: &mut [T], seed: u64) {
    let mut rng = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    for i in (1..items.len()).rev() {
        let j = (xorshift(&mut rng) % (i as u64 + 1)) as usize;
        items.swap(i, j);
    }
    for i in 1..items.len() {
        if items[i] == items[i - 1] && i + 1 < items.len() {
            items.swap(i, i + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::Naming;

    const C: PitchClass = PitchClass::new(0, 0);
    const D: PitchClass = PitchClass::new(1, 0);
    const F: PitchClass = PitchClass::new(3, 0);
    const G: PitchClass = PitchClass::new(4, 0);
    const A: PitchClass = PitchClass::new(5, 0);
    const EB: PitchClass = PitchClass::new(2, -1);
    const GS: PitchClass = PitchClass::new(4, 1);
    const DB: PitchClass = PitchClass::new(1, -1);

    fn names(notes: &[Note]) -> Vec<String> {
        notes.iter().map(|n| n.name(Naming::Letters)).collect()
    }

    fn spelled(root: PitchClass, kind: ScaleKind) -> String {
        names(&scale_notes(root, kind, 4, 1))
            .iter()
            .map(|n| n.trim_end_matches(char::is_numeric).to_string())
            .collect::<Vec<_>>()
            .join(" ")
    }

    mod spelling {
        use super::*;

        #[test]
        fn uses_each_letter_once_in_seven_note_scales() {
            assert_eq!(spelled(EB, ScaleKind::Major), "E♭ F G A♭ B♭ C D E♭");
            assert_eq!(spelled(D, ScaleKind::Dorian), "D E F G A B C D");
            assert_eq!(spelled(A, ScaleKind::HarmonicMinor), "A B C D E F G♯ A");
        }

        #[test]
        fn uses_double_sharps_when_needed() {
            assert_eq!(
                spelled(GS, ScaleKind::HarmonicMinor),
                "G♯ A♯ B C♯ D♯ E F𝄪 G♯"
            );
        }

        #[test]
        fn spells_pentatonic_blues_and_symmetric_scales() {
            assert_eq!(spelled(G, ScaleKind::MajorPentatonic), "G A B D E G");
            assert_eq!(spelled(C, ScaleKind::Blues), "C E♭ F G♭ G B♭ C");
            assert_eq!(spelled(C, ScaleKind::WholeTone), "C D E F♯ G♯ B♭ C");
            assert_eq!(
                spelled(C, ScaleKind::DiminishedHalfWhole),
                "C D♭ E♭ E F♯ G A B♭ C"
            );
        }

        #[test]
        fn spells_chromatic_with_flats_for_flat_roots() {
            assert_eq!(
                spelled(DB, ScaleKind::Chromatic),
                "D♭ D E♭ E F G♭ G A♭ A B♭ B C D♭"
            );
        }

        #[test]
        fn ascends_across_octaves() {
            let notes = scale_notes(A, ScaleKind::Major, 4, 2);
            assert_eq!(notes.len(), 15);
            assert!(notes.windows(2).all(|w| w[0].midi() < w[1].midi()));
            assert_eq!(notes[0].midi(), 69);
            assert_eq!(notes[14].midi(), 93);
        }

        #[test]
        fn ascends_across_octaves_for_chromatic() {
            let notes = scale_notes(A, ScaleKind::Chromatic, 4, 1);
            assert!(notes.windows(2).all(|w| w[1].midi() - w[0].midi() == 1));
        }
    }

    mod key_signatures {
        use super::*;

        #[test]
        fn counts_sharps_and_flats() {
            assert_eq!(key_signature(C, ScaleKind::Major), Some(0));
            assert_eq!(key_signature(EB, ScaleKind::Major), Some(-3));
            assert_eq!(key_signature(D, ScaleKind::Dorian), Some(0));
            assert_eq!(key_signature(F, ScaleKind::Major), Some(-1));
            assert_eq!(
                key_signature(PitchClass::new(6, 0), ScaleKind::Major),
                Some(5)
            );
        }

        #[test]
        fn uses_natural_minor_for_harmonic_minor() {
            assert_eq!(key_signature(A, ScaleKind::HarmonicMinor), Some(0));
            assert_eq!(key_signature(G, ScaleKind::MelodicMinor), Some(-2));
        }

        #[test]
        fn has_none_for_scales_outside_a_key() {
            assert_eq!(key_signature(C, ScaleKind::Blues), None);
            assert_eq!(key_signature(C, ScaleKind::WholeTone), None);
        }

        #[test]
        fn has_none_for_impossible_keys() {
            assert_eq!(key_signature(GS, ScaleKind::Major), None);
        }

        #[test]
        fn tells_the_accidental_of_each_letter() {
            assert_eq!(signature_accidental(-3, 6), -1);
            assert_eq!(signature_accidental(-3, 3), 0);
            assert_eq!(signature_accidental(2, 0), 1);
            assert_eq!(signature_accidental(0, 3), 0);
        }
    }

    mod exercises {
        use super::*;

        fn c_major() -> Vec<Note> {
            scale_notes(C, ScaleKind::Major, 4, 1)
        }

        fn letters(notes: &[Note]) -> String {
            notes
                .iter()
                .map(|n| ["C", "D", "E", "F", "G", "A", "B"][n.letter as usize])
                .collect::<Vec<_>>()
                .join("")
        }

        #[test]
        fn plays_the_scale_up_and_down_without_repeating_the_top() {
            let ex = exercise(&c_major(), Pattern::Straight, Direction::UpDown, 0);
            assert_eq!(letters(&ex), "CDEFGABCBAGFEDC");
        }

        #[test]
        fn builds_thirds() {
            let ex = exercise(
                &c_major(),
                Pattern::Intervals {
                    size: 3,
                    alternate: false,
                },
                Direction::Up,
                0,
            );
            assert_eq!(letters(&ex), "CEDFEGFAGBAC");
        }

        #[test]
        fn alternates_thirds() {
            let ex = exercise(
                &c_major(),
                Pattern::Intervals {
                    size: 3,
                    alternate: true,
                },
                Direction::Up,
                0,
            );
            assert_eq!(letters(&ex), "CEFDEGAFGBCA");
        }

        #[test]
        fn builds_groups_of_three() {
            let ex = exercise(&c_major(), Pattern::Groups { size: 3 }, Direction::Up, 0);
            assert_eq!(letters(&ex), "CDEDEFEFGFGAGABABC");
        }

        #[test]
        fn builds_triads_on_each_degree() {
            let notes = scale_notes(C, ScaleKind::Major, 4, 2);
            let ex = exercise(&notes, Pattern::Triads, Direction::Up, 0);
            assert_eq!(&letters(&ex)[..9], "CEGDFAEGB");
            assert_eq!(ex.len(), 33);
        }

        #[test]
        fn relates_each_degree_to_the_root() {
            let ex = exercise(&c_major(), Pattern::FromRoot, Direction::Up, 0);
            assert_eq!(letters(&ex), "CDCECFCGCACBCC");
        }

        #[test]
        fn descends_from_the_top() {
            let ex = exercise(&c_major(), Pattern::Straight, Direction::Down, 0);
            assert_eq!(letters(&ex), "CBAGFEDC");
            assert_eq!(ex[0].midi(), 72);
        }

        #[test]
        fn shuffles_with_a_seed() {
            let a = exercise(&c_major(), Pattern::Straight, Direction::Random, 5);
            let b = exercise(&c_major(), Pattern::Straight, Direction::Random, 5);
            assert_eq!(a, b);
            assert_eq!(a.len(), 8);
        }
    }
}
