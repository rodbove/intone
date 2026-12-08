#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

const LETTERS: [&str; 7] = ["C", "D", "E", "F", "G", "A", "B"];
const SOLFEGE: [&str; 7] = ["Dó", "Ré", "Mi", "Fá", "Sol", "Lá", "Si"];
pub(crate) const LETTER_PC: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
const SHARP_SPELL: [(u8, i8); 12] = [
    (0, 0),
    (0, 1),
    (1, 0),
    (1, 1),
    (2, 0),
    (3, 0),
    (3, 1),
    (4, 0),
    (4, 1),
    (5, 0),
    (5, 1),
    (6, 0),
];
const FLAT_SPELL: [(u8, i8); 12] = [
    (0, 0),
    (1, -1),
    (1, 0),
    (2, -1),
    (2, 0),
    (3, 0),
    (4, -1),
    (4, 0),
    (5, -1),
    (5, 0),
    (6, -1),
    (6, 0),
];
const TREBLE_BOTTOM_LINE_STEP: i32 = 4 * 7 + 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct Note {
    pub letter: u8,
    pub accidental: i8,
    pub octave: i8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum Spelling {
    Sharps,
    Flats,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum Naming {
    Letters,
    Solfege,
}

impl Note {
    pub fn from_midi(midi: i32, spelling: Spelling) -> Self {
        let table = match spelling {
            Spelling::Sharps => &SHARP_SPELL,
            Spelling::Flats => &FLAT_SPELL,
        };
        let (letter, accidental) = table[midi.rem_euclid(12) as usize];
        Self {
            letter,
            accidental,
            octave: (midi.div_euclid(12) - 1) as i8,
        }
    }

    pub fn midi(&self) -> i32 {
        (self.octave as i32 + 1) * 12 + LETTER_PC[self.letter as usize] + self.accidental as i32
    }

    pub fn staff_position(&self) -> i32 {
        self.octave as i32 * 7 + self.letter as i32 - TREBLE_BOTTOM_LINE_STEP
    }

    pub fn name(&self, naming: Naming) -> String {
        let base = match naming {
            Naming::Letters => LETTERS[self.letter as usize],
            Naming::Solfege => SOLFEGE[self.letter as usize],
        };
        let acc = match self.accidental {
            -2 => "𝄫",
            -1 => "♭",
            1 => "♯",
            2 => "𝄪",
            _ => "",
        };
        format!("{base}{acc}{}", self.octave)
    }
}

pub fn is_natural(midi: i32) -> bool {
    SHARP_SPELL[midi.rem_euclid(12) as usize].1 == 0
}

pub fn freq_to_midi(freq: f64, a4: f64) -> f64 {
    69.0 + 12.0 * (freq / a4).log2()
}

pub fn midi_to_freq(midi: f64, a4: f64) -> f64 {
    a4 * 2f64.powf((midi - 69.0) / 12.0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum Instrument {
    AltoSax,
    TenorSax,
    SopranoSax,
    BaritoneSax,
    Concert,
}

impl Instrument {
    pub const ALL: [Instrument; 5] = [
        Instrument::AltoSax,
        Instrument::TenorSax,
        Instrument::SopranoSax,
        Instrument::BaritoneSax,
        Instrument::Concert,
    ];

    pub fn transposition(&self) -> i32 {
        match self {
            Instrument::AltoSax => 9,
            Instrument::TenorSax => 14,
            Instrument::SopranoSax => 2,
            Instrument::BaritoneSax => 21,
            Instrument::Concert => 0,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Instrument::AltoSax => "Alto sax (E♭)",
            Instrument::TenorSax => "Tenor sax (B♭)",
            Instrument::SopranoSax => "Soprano sax (B♭)",
            Instrument::BaritoneSax => "Baritone sax (E♭)",
            Instrument::Concert => "Concert pitch (C)",
        }
    }

    pub fn written_from_concert(&self, concert_midi: i32) -> i32 {
        concert_midi + self.transposition()
    }

    pub fn concert_from_written(&self, written_midi: i32) -> i32 {
        written_midi - self.transposition()
    }
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct NoteInfo {
    pub midi: i32,
    pub name: String,
    pub letter: u8,
    pub accidental: i8,
    pub octave: i8,
    pub staff_position: i32,
}

impl NoteInfo {
    pub fn new(midi: i32, spelling: Spelling, naming: Naming) -> Self {
        Self::from_note(Note::from_midi(midi, spelling), naming)
    }

    pub fn from_note(note: Note, naming: Naming) -> Self {
        Self {
            midi: note.midi(),
            name: note.name(naming),
            letter: note.letter,
            accidental: note.accidental,
            octave: note.octave,
            staff_position: note.staff_position(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spells_with_sharps_and_flats() {
        assert_eq!(
            Note::from_midi(61, Spelling::Sharps).name(Naming::Letters),
            "C♯4"
        );
        assert_eq!(
            Note::from_midi(61, Spelling::Flats).name(Naming::Letters),
            "D♭4"
        );
        assert_eq!(
            Note::from_midi(70, Spelling::Flats).name(Naming::Solfege),
            "Si♭4"
        );
    }

    #[test]
    fn round_trips_midi() {
        for m in 20..110 {
            assert_eq!(Note::from_midi(m, Spelling::Sharps).midi(), m);
            assert_eq!(Note::from_midi(m, Spelling::Flats).midi(), m);
        }
    }

    #[test]
    fn places_notes_on_treble_staff() {
        assert_eq!(Note::from_midi(64, Spelling::Sharps).staff_position(), 0);
        assert_eq!(Note::from_midi(77, Spelling::Sharps).staff_position(), 8);
        assert_eq!(Note::from_midi(60, Spelling::Sharps).staff_position(), -2);
        assert_eq!(Note::from_midi(58, Spelling::Flats).staff_position(), -3);
    }

    #[test]
    fn converts_frequency_and_midi() {
        assert!((freq_to_midi(440.0, 440.0) - 69.0).abs() < 1e-12);
        assert!((midi_to_freq(60.0, 440.0) - 261.6256).abs() < 1e-3);
        assert!((freq_to_midi(442.0, 442.0) - 69.0).abs() < 1e-12);
    }

    #[test]
    fn transposes_alto_sax() {
        let concert_eb4 = 63;
        let written = Instrument::AltoSax.written_from_concert(concert_eb4);
        assert_eq!(
            Note::from_midi(written, Spelling::Sharps).name(Naming::Letters),
            "C5"
        );
        assert_eq!(
            Instrument::AltoSax.concert_from_written(written),
            concert_eb4
        );
    }

    #[test]
    fn builds_note_info_for_display() {
        let info = NoteInfo::new(70, Spelling::Flats, Naming::Letters);
        assert_eq!(info.name, "B♭4");
        assert_eq!(info.accidental, -1);
        assert_eq!(info.staff_position, 4);
    }

    #[test]
    fn detects_naturals() {
        assert!(is_natural(60));
        assert!(!is_natural(61));
        assert!(is_natural(64));
        assert!(is_natural(65));
    }
}
