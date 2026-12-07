# Intone

Desktop trainer for instrument intonation and note reading.

## Features

- Free play: shows the note you play, its staff position, the cents deviation, and the pitch steadiness.
- Practice: shows a random target note. Play it in tune and hold it to score.
- Transposition for alto, tenor, soprano and baritone sax, or concert pitch.
- Letter names (C D E) or solfège (Dó Ré Mi), with sharps or flats.
- Settings, input device and practice options are saved between sessions.

## Practice shortcuts

| Key | Action |
|---|---|
| Space | Start or stop |
| S or → | Skip the note |
| H | Hear the target note |
| N | Show or hide the note name |

## Development

1. Run `npm install`.
2. Run `npm run tauri dev`.
3. Allow microphone access when the system asks.

Run the tests with `cargo test --workspace`.

## Structure

- `crates/intone-core`: pitch detection, note tracking, music theory, steadiness, practice rules. No audio or UI code.
- `src-tauri`: Tauri shell, audio input and output, commands, events.
- `src`: React + TypeScript screens.
- `src-tauri/icons/source.svg`: app icon source. Run `npx tauri icon src-tauri/icons/source.svg` to regenerate the icons.
