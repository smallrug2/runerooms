# Building RuneRooms

RuneRooms is written in Rust, so the same code builds natively on
**Windows (.exe), macOS, and Linux**.

## Easiest: download a prebuilt copy

Every push to `main` builds all three platforms automatically with
GitHub Actions.

1. Go to the repo's **Actions** tab:
   <https://github.com/smallrug2/runerooms/actions>
2. Open the latest **"Build RuneRooms"** run.
3. Download the artifact for your system:
   - `runerooms-windows` — `runerooms-client.exe` + `runerooms-server.exe`
   - `runerooms-macos` — `runerooms-client` + `runerooms-server`
   - `runerooms-linux` — `runerooms-client` + `runerooms-server`

Versioned releases (with the same zips attached) live at:
<https://github.com/smallrug2/runerooms/releases>

## Run it

1. Start the server first: `runerooms-server` (or `.exe` on Windows)
2. Start the client: `runerooms-client` (or `.exe` on Windows)
3. WASD to move, mouse to look, Enter to chat. Open a second client
   to test multiplayer.

Notes:
- **Windows:** SmartScreen may warn because the exe is unsigned —
  choose "More info" → "Run anyway".
- **macOS:** the binary is unsigned — right-click → Open the first time.
- **Linux:** if the client complains about missing libraries, install
  your distro's X11/GL/ALSA runtime packages (e.g. on Ubuntu:
  `libx11-6 libxi6 libgl1 libasound2`).

## Build it yourself

You need Rust: <https://rustup.rs>

```sh
cd game
cargo build --release -p runerooms-server -p runerooms-client
```

Binaries land in `game/target/release/`:

- Windows: `runerooms-client.exe`, `runerooms-server.exe`
- macOS / Linux: `runerooms-client`, `runerooms-server`

On Linux, building also needs the dev packages:
`libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev` (Ubuntu names).
