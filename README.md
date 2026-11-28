# RuneRooms

An original social room-building game in development by **smallrug2** — build rooms, hang out with friends, play together.

> RuneRooms is an independent original project. It is **not affiliated with Rec Room Inc., Snap Inc., or any other game studio**, and it uses no assets, code, or branding from any other game. All code and art in this repo are original.

## What's in this repo

| Path | What it is |
|---|---|
| `index.html`, `styles.css`, `app.js` | Project website (GitHub Pages ready) |
| `game/` | Rust workspace: shared protocol, multiplayer server, game client |
| `docs/DESIGN.md` | Design doc and roadmap |
| `docs/BUILDING.md` | How to download/build for Windows, macOS, Linux |
| `.github/workflows/build.yml` | Automatic Windows/macOS/Linux builds |

## Run the prototype

### Download (Windows / macOS / Linux)

Prebuilt binaries for all three platforms are built automatically on every push:

- **Windows:** `runerooms-windows` artifact — `runerooms-client.exe` + `runerooms-server.exe`
- **macOS:** `runerooms-macos` artifact
- **Linux:** `runerooms-linux` artifact

Get them from the [Actions tab](https://github.com/smallrug2/runerooms/actions) (latest "Build RuneRooms" run) or from [Releases](https://github.com/smallrug2/runerooms/releases). Full details: [docs/BUILDING.md](docs/BUILDING.md).

### Build from source

You need Rust: <https://rustup.rs>

```sh
# terminal 1 — server
cd game
cargo run -p runerooms-server

# terminal 2 — client
cargo run -p runerooms-client
```

- Move: **W A S D** · Look: **mouse** · Chat: **Enter**
- Client options: `RUNEROOMS_ADDR=host:port`, `RUNEROOMS_NAME=yourname`
- Server option: `RUNEROOMS_PORT=7777`
- Open a second client to test multiplayer.

## Run the tests

```sh
cd game
cargo test
```

## Roadmap

1. **MVP (now):** hub room, movement, chat, multiplayer sync
2. **Accounts:** profiles, friends, saved avatar
3. **Builder:** place blocks/props, save and publish rooms
4. **Rooms browser:** discover and join public rooms
5. **VR:** OpenXR support for Quest / PCVR
6. **Games:** quests and player-made mini-games

## License

MIT — see `LICENSE`.
