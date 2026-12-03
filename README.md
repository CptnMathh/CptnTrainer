# CptnTrainer

**If this project helps you, please leave a star on GitHub — it keeps
the work going.**

A standalone game trainer: a small injector that puts a trainer DLL
into any running `.exe`, opening a full menu inside the game — no
files to modify, no game folder touched, nothing to install.

## How it works

1. Run `trainer.exe`.
2. Pick the running application (visible windows only — system and
   background processes are never listed).
3. The trainer injects `victory_trainer.dll` into it.
4. Press **F5** — or hold the **D-pad LEFT** for 2 seconds on a
   gamepad — to open the menu.

Everything the trainer writes stays in
`%LOCALAPPDATA%\victory\CptnTrainer\` — your settings, your saved
positions, your logs.

## Features

### Menu
- Full trainer menu in-game: player, vehicle, weapons, world, time,
  weather, teleport, misc and settings pages.
- Keyboard navigation (arrows, Enter, Backspace, Delete) and gamepad
  (d-pad + A/B). While the menu is open, only those inputs are taken
  by the trainer — the game keeps everything else live.

### Teleport
- Cities, collection cards, WAiNK scan spots, unique vehicles, Vice
  City shops and easter eggs — bundled coordinate lists, one entry
  per spot.
- Save and reload your own position, teleport to the map waypoint,
  or hop forward.

### Player & world
- God mode, heal, armour, invisible, no ragdoll, unlimited stamina,
  wanted-level control, money (cash/bank/add/drop), weapons and
  ammo.
- Vehicle spawns (cars, bikes, boats, air, trucks, emergency, army),
  god mode, boost, fuel/nitro, repair, clean, flip.
- Time of day, weather, no traffic/peds, moon gravity and more.

### Panels (Display page)
- **FPS panel** — the real in-game frame rate, plus the frame-gen
  rate while generation is active.
- **CptnTrainer Details** — CPU/GPU/RAM with GPU 3D % and VRAM,
  console and build info, upscaler/frame-gen/ray-tracing state,
  window resolution and the panel's own cost. Sized to its content,
  always under the menu.
- **Logs** — writes `CptnTrainer-logs.txt` while on.
- **Save screenshot** — captures the next frame as a PNG, without
  the menu.

## Status — please read

**This is a work in progress [WIP].** Some features are experimental:

- Items marked **[WIP]** are guesses against the game's internals —
  they may do nothing, or in rare cases **crash the game**. Anything
  known to crash is greyed out, but new issues are still possible.
- Some panels show `-` when the game doesn't expose the data to an
  injected trainer (scene/output resolution, live GPU counters).

**Your feedback matters.** If something crashes, misbehaves or looks
off, open an issue with what you did and what you saw — logs in
`%LOCALAPPDATA%\victory\CptnTrainer\CptnTrainer-logs.txt` help a lot.

https://github.com/CptnMathh/CptnTrainer
