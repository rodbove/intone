# Intone

Desktop trainer for instrument intonation and note reading.

## Development

1. Run `npm install`.
2. Run `npm run tauri dev`.

## Structure

- `crates/intone-core`: pitch detection, note tracking, music theory, practice rules. No audio or UI code.
- `src-tauri`: Tauri shell, audio input, commands, events.
- `src`: React + TypeScript screens.
