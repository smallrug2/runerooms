# RuneRooms — Design Doc

## Vision

An original social VR/screen game where players build rooms, hang out with
friends, and play player-made games together. Inspired by the *idea* of
social room-building games in general — all names, art, code, and branding
in this project are original.

## Principles

1. **Original everything.** No assets, code, logos, or names from any
   existing game. Clean-room development only.
2. **Screen first, VR later.** The game must be fully playable on a flat
   screen; VR (OpenXR) is an added mode, not a requirement.
3. **Rust end to end.** Client, server, and shared protocol in Rust.
4. **Small, working steps.** Every milestone ships something playable.

## Architecture (prototype)

```
game/
  shared/   Protocol types (ClientMsg / ServerMsg), JSON over TCP
  server/   Tokio TCP server: rooms, players, movement, chat
  client/   Macroquad 3D client: WASD + mouse, chat, player sync
```

- Transport: TCP, one JSON message per line (simple to debug).
- Server is authoritative for the player list; clients send movement.
- Future: UDP movement channel + TCP for chat/accounts, or a move to a
  game networking library (e.g. Lightyear/renet) when Bevy replaces
  Macroquad for VR.

## MVP scope (current)

- [x] Join a hub room with a display name
- [x] Move around a 3D room (WASD + mouse look)
- [x] See other players move in real time
- [x] Text chat
- [x] Website describing the project

## Next milestones

1. **Accounts** — persistent profiles (SQLite on the server), friends list
2. **Builder** — place/move/delete blocks and props, save rooms to disk
3. **Rooms browser** — list public rooms, join by name/code
4. **Avatars** — simple customizable avatar (colors, hats) saved per account
5. **VR** — OpenXR via Bevy, Quest/PCVR
6. **Games** — scripting hooks for player-made mini-games and quests

## Non-goals (for now)

- Copying any existing game's content, rooms, or economy
- Token/currency systems
- Mobile ports (until PC/VR are solid)
