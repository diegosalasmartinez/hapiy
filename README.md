# Hapiy

A minimal screen recorder for Windows. Pick a monitor, choose which audio
sources to include, and record. Each audio source is written to its own track,
so voice, system sound and individual apps can be balanced or removed later in
any editor.

Hapiy deliberately does one thing. There are no scenes, overlays or streaming
options.

> **Status:** early development. Expect rough edges.

## Features

- Full-screen capture of any connected monitor, with a live preview.
- System sound, a microphone and individual apps as separate audio tracks.
- Per-app audio, so a call or a browser can be recorded without
  notifications or music from other apps.
- Live level meters for every source, before and during a recording, and a
  boost of up to +12 dB for quiet microphones.
- MP4 output at 30 or 60 fps with hardware H.264 encoding. With more than one
  source, the first audio track mixes them all, so players that only play the
  first track still play everything.
- Recordings survive crashes: the file is written in self-contained fragments
  and finished automatically the next time Hapiy starts.
- Hapiy's own window hides from screen capture while recording, so it never
  appears in the video.
- Start and stop from anywhere with <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>R</kbd>.
- Pause and resume with <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>P</kbd>. Paused time is left out of
  the file, so it plays straight through.
- Slate, Light and Graphite themes, or follow the Windows setting, and a choice
  of interface font, including Atkinson Hyperlegible for easier reading.

## Requirements

- Windows 10 version 2004 or later. Per-app audio and keeping Hapiy's window
  out of recordings rely on APIs introduced in that release.
- Windows 11 for a title bar that matches the app theme and for recording
  without the yellow capture border. Windows 10 uses the standard title bar
  and shows the border.

## Development

Prerequisites:

- [Rust](https://www.rust-lang.org/tools/install) (stable, MSVC toolchain)
- [Node.js](https://nodejs.org/) 20 or later and [pnpm](https://pnpm.io/)
- The [Tauri prerequisites for Windows](https://tauri.app/start/prerequisites/)

```sh
pnpm install
pnpm tauri dev      # run with hot reload
pnpm tauri build    # produce an installer in src-tauri/target/release/bundle
```

### Tests

```sh
pnpm build                                        # typecheck and build the frontend
cargo test --manifest-path src-tauri/Cargo.toml   # run the Rust tests
```

CI runs both on Windows for every pull request and push to `main`.

## Project structure

| Path         | Contents                                                   |
| ------------ | ---------------------------------------------------------- |
| `src/`       | User interface (React and TypeScript)                      |
| `src-tauri/` | Native side (Rust): Windows audio, capture and window APIs |

## License

[MIT](LICENSE)
