<div align="center">

# 🎮 CptnTrainer

**A standalone game trainer: inject, press F5, play.** 🚀

![Platform](https://img.shields.io/badge/platform-Windows-0078D6?style=for-the-badge&logo=windows&logoColor=white)
![Status](https://img.shields.io/badge/status-WIP-orange?style=for-the-badge)
![Stars](https://img.shields.io/github/stars/CptnMathh/CptnTrainer?style=for-the-badge&color=yellow)
![Issues](https://img.shields.io/github/issues/CptnMathh/CptnTrainer?style=for-the-badge)

⭐ **If this project helps you, please leave a star on GitHub: it keeps the work going!** ⭐

</div>

---

## 📑 Table of Contents

- [👋 Overview](#-overview)
- [⚙️ How It Works](#️-how-it-works)
- [✨ Features](#-features)
- [🚧 Status](#-status)
- [💬 Feedback](#-feedback)

---

## 👋 Overview

**CptnTrainer** is a small injector that loads a trainer DLL into any running `.exe` and opens a **full menu directly inside the game**.

| | |
|---|---|
| ✅ | No files to modify |
| ✅ | No game folder touched |
| ✅ | Nothing to install |

---

## ⚙️ How It Works

1. ▶️ Run `trainer.exe`
2. 🖥️ Pick the running application
   *(visible windows only: system and background processes are never listed)*
3. 💉 The trainer injects `victory_trainer.dll` into it
4. 🎛️ Open the menu:

| Device | Input |
|---|---|
| ⌨️ Keyboard | **F5** |
| 🎮 Gamepad | Hold **D-pad LEFT** for 2 seconds |

> [!NOTE]
> 📁 Everything the trainer writes (settings, saved positions, logs) stays in:
> `%LOCALAPPDATA%\victory\CptnTrainer\`

---

## ✨ Features

### 📋 Menu

- 🧭 Full in-game trainer menu: player, vehicle, weapons, world, time, weather, teleport, misc and settings pages
- ⌨️ Keyboard navigation: arrows, Enter, Backspace, Delete
- 🎮 Gamepad navigation: D-pad + A/B
- 🔓 While the menu is open, only those inputs are taken by the trainer: **the game keeps everything else live**

### 🌍 Teleport

- 🏙️ Cities
- 🃏 Collection cards
- 📡 WAiNK scan spots
- 🚗 Unique vehicles
- 🛍️ Vice City shops
- 🥚 Easter eggs

*Bundled coordinate lists, one entry per spot.*

- 💾 Save and reload your own position
- 📍 Teleport to the map waypoint
- ⏩ Hop forward

### 🧍 Player & World

<details>
<summary><b>🛡️ Player</b></summary>

- God mode, heal, armour
- Invisible, no ragdoll, unlimited stamina
- Wanted-level control
- 💰 Money (cash / bank / add / drop)
- 🔫 Weapons and ammo

</details>

<details>
<summary><b>🚘 Vehicles</b></summary>

- Vehicle spawns: cars, bikes, boats, air, trucks, emergency, army
- God mode, boost, fuel / nitro
- Repair, clean, flip

</details>

<details>
<summary><b>🌦️ World</b></summary>

- 🕐 Time of day
- 🌦️ Weather
- 🚫 No traffic / peds
- 🌙 Moon gravity
- … and more!

</details>

### 📊 Panels (Display page)

| Panel | Description |
|---|---|
| 🖼️ **FPS** | The real in-game frame rate, plus the frame-gen rate while generation is active |
| 🔍 **CptnTrainer Details** | CPU / GPU / RAM with GPU 3D % and VRAM, console and build info, upscaler / frame-gen / ray-tracing state, window resolution and the panel's own cost. Sized to its content, always under the menu |
| 📝 **Logs** | Writes `CptnTrainer-logs.txt` while on |
| 📸 **Save screenshot** | Captures the next frame as a PNG, without the menu |

---

## 🚧 Status

> [!WARNING]
> **This is a work in progress [WIP].** Some features are experimental.

- 🧪 Items marked **[WIP]** are guesses against the game's internals. They may do nothing or, in rare cases, **crash the game** 💥. Anything known to crash is greyed out, but new issues are still possible.
- ➖ Some panels show `-` when the game doesn't expose the data to an injected trainer (scene/output resolution, live GPU counters).

---

## 💬 Feedback

If something crashes, misbehaves or looks off, **[open an issue](../../issues)** 🐛 with what you did and what you saw.

> [!TIP]
> 📄 Attach your logs, they help a lot:
> `%LOCALAPPDATA%\victory\CptnTrainer\CptnTrainer-logs.txt`

---

<div align="center">

Made with ❤️ — have fun! 🕹️

</div>
