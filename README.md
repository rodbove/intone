# Intone

Desktop trainer for instrument intonation and note reading.

## Features

- Free play: shows the note you play, its staff position, the cents deviation, and the pitch steadiness.
- Practice: shows a random target note. Play it in tune and hold it to score. Reading mode shows the staff only, with no note names.
- Long tones: hold each note for a number of bars or seconds, with an optional rest between notes and between rounds. Notes come from your own list, a scale or a random pick. The app measures how long you stay in tune and how steady you are.
- Scales: view 22 scales and modes with their key signature and degrees. Practice them up, down, in 3rds, 4ths, 5ths, groups, triads, 7th chords or from the root. The app waits for each note, or follows a tempo with a metronome click.
- Bends: bend a note down by a set depth and come back, hold a bend steady, or follow a moving target line. The app measures the pitch in cents from the start note, so a bend never counts as a new note.
- Transposition for alto, tenor, soprano and baritone sax, or concert pitch.
- Letter names (C D E) or solfège (Dó Ré Mi), with sharps or flats.
- Settings, input device and practice options are saved between sessions.

## Shortcuts

| Key | Action |
|---|---|
| Space | Start or stop |
| S or → | Skip the note |
| H | Hear the target note |
| N | Turn reading mode (staff only, no note names) on or off |

Long tones and Scales also use Space to start or stop. Scales uses S to skip a note and N to show or hide the note name. Bends uses S to skip a rep and H to hear the start note and the bent pitch.

## Development

1. Run `npm install`.
2. Run `npm run tauri dev`.
3. Allow microphone access when the system asks.

Run the tests with `cargo test --workspace`.

## Packaging

- macOS (local): run `npm run dmg`. The script writes the `.dmg` to `target/release/bundle/dmg/`. The app has an ad-hoc signature only, so macOS can block the first launch. Right-click the app and select **Open** to start it.
- All platforms: push a tag such as `v0.1.0`. The Release workflow builds macOS (Apple Silicon and Intel), Windows and Linux packages into a draft GitHub release.
- The CI workflow runs format, lint, frontend build and tests on macOS, Windows and Linux for each push to `master`.

## Structure

- `crates/intone-core`: pitch detection, note tracking, music theory, steadiness, practice rules. No audio or UI code.
- `src-tauri`: Tauri shell, audio input and output, commands, events.
- `src`: React + TypeScript screens.
- `src-tauri/icons/source.svg`: app icon source. Run `npx tauri icon src-tauri/icons/source.svg` to regenerate the icons.
