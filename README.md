<div align="center">

# CptnTrainer

**A standalone in-game trainer for Windows.**
Inject, press F5, and control the game from a full in-game menu.

![Platform](https://img.shields.io/badge/platform-Windows-0078D6?style=flat-square&logo=windows&logoColor=white)
![Status](https://img.shields.io/badge/status-WIP-orange?style=flat-square)
![Stars](https://img.shields.io/github/stars/CptnMathh/CptnTrainer?style=flat-square)
![Issues](https://img.shields.io/github/issues/CptnMathh/CptnTrainer?style=flat-square)

If this project helps you, please consider leaving a star. It keeps the work going.

</div>

---

## Table of Contents

- [Overview](#overview)
- [Usage](#usage)
- [Features](#features)
- [Status](#status)
- [Feedback](#feedback)

---

## Overview

CptnTrainer is a small injector that loads a trainer DLL into any running `.exe` and opens a full menu directly inside the game.

- No files to modify
- No game folder touched
- Nothing to install

---

## Usage

1. Run `trainer.exe`.
2. Select the running application. Only visible windows are listed; system and background processes are never shown.
3. The trainer injects `victory_trainer.dll` into the selected process.
4. Open the menu:

| Device   | Input                             |
|----------|-----------------------------------|
| Keyboard | `F5`                              |
| Gamepad  | Hold `D-pad LEFT` for 2 seconds   |

> [!NOTE]
> All files written by the trainer (settings, saved positions, logs) are stored in `%LOCALAPPDATA%\victory\CptnTrainer\`.

---

## Features

### Menu

- Full in-game menu with pages for player, vehicle, weapons, world, time, weather, teleport, misc and settings.
- Keyboard navigation: arrow keys, Enter, Backspace, Delete.
- Gamepad navigation: D-pad and A/B buttons.
- While the menu is open, only these inputs are captured by the trainer. All other inputs remain available to the game.

### Teleport

- Bundled coordinate lists, one entry per location:
  - Cities
  - Collection cards
  - WAiNK scan spots
  - Unique vehicles
  - Vice City shops
  - Easter eggs
- Save and reload your own position.
- Teleport to the map waypoint.
- Hop forward.

### Player

- God mode, heal, armour
- Invisibility, no ragdoll, unlimited stamina
- Wanted-level control
- Money: cash, bank, add, drop
- Weapons and ammo

### Vehicles

- Spawn: cars, bikes, boats, aircraft, trucks, emergency, army
- God mode, boost, fuel and nitro
- Repair, clean, flip

### World

- Time of day
- Weather
- Disable traffic and pedestrians
- Moon gravity
- Additional options

### Display Panels

| Panel                  | Description |
|------------------------|-------------|
| **FPS**                | Real in-game frame rate, plus the frame-generation rate while generation is active. |
| **CptnTrainer Details**| CPU, GPU and RAM usage with GPU 3D load and VRAM; console and build info; upscaler, frame-gen and ray-tracing state; window resolution; the panel's own cost. Sized to its content and always drawn under the menu. |
| **Logs**               | Writes `CptnTrainer-logs.txt` while enabled. |
| **Save screenshot**    | Captures the next frame as a PNG, without the menu. |

---

## Status

> [!WARNING]
> This project is a work in progress. Some features are experimental.

- Items marked **[WIP]** are based on assumptions about the game's internals. They may have no effect or, in rare cases, crash the game. Features known to crash are greyed out, but new issues are still possible.
- Some panels display `-` when the game does not expose the data to an injected trainer (scene/output resolution, live GPU counters).

---

## Feedback

If something crashes, misbehaves or looks wrong, please [open an issue](../../issues) describing what you did and what you observed.

Including your log file helps considerably:
(you have to active it in MainMenu>Settings>Other>logs)
```
%LOCALAPPDATA%\victory\CptnTrainer\CptnTrainer-logs.txt
```
