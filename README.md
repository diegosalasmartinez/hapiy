# Hapiy

A minimal screen recorder for Windows. Pick a monitor, choose which audio
sources to include, and record. Each audio source is written to its own track,
so voice, system sound and individual apps can be balanced or removed later in
any editor.

Hapiy deliberately does one thing. There are no scenes, overlays or streaming
options.

> **Status:** early development. Source selection and settings work; the
> recording engine is in progress.

## Features

- Full-screen capture of any connected monitor, with a live preview.
- System sound, a microphone and individual apps as separate audio tracks.
- Per-app audio, so a call or a browser tab can be recorded without
  notifications or music from other apps.
- MP4 or MKV output at 30 or 60 fps, with an optional extra track that mixes
  all audio for players that only play the first track.
- Slate, Light and Graphite themes, or follow the Windows setting.

## Requirements

- Windows 10 version 2004 or later. Per-app audio relies on the process
  loopback API introduced in that release.
- Windows 11 for a title bar that matches the app theme. Windows 10 uses the
  standard light or dark title bar.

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

## Project structure

| Path         | Contents                                                   |
| ------------ | ---------------------------------------------------------- |
| `src/`       | User interface (React and TypeScript)                      |
| `src-tauri/` | Native side (Rust): Windows audio, capture and window APIs |

## License

[MIT](LICENSE)
