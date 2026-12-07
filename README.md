<div align="center">

# CptnTrainer v1.0.0 SOON adding like 3 000 stuff on actuel last version v0.2.12

**A standalone in-game trainer for Windows.**

Inject, press `F5`, or `RB + A` on a controller and control the game from a full in-game menu.

![Platform](https://img.shields.io/badge/platform-Windows-0078D6?style=flat-square&logo=windows&logoColor=white)
![Status](https://img.shields.io/badge/Fonctionality-90%25-green)
![Stars](https://img.shields.io/github/stars/CptnMathh/CptnTrainer?style=flat-square)
![Issues](https://img.shields.io/github/issues/CptnMathh/CptnTrainer?style=flat-square)

If this project helps you, please consider leaving a star. It keeps the work going.

# DEMO

**[▶ See Trainer in interactive online demo](https://cptnmathh.github.io/CptnTrainer/)**

You can preview all the menu here, sorry it's doesnt give money in real life... WIP

</div>



--- 
🔒 Source Code Policy

<details>
<summary>🇬🇧 English</summary>

CptnTrainer is currently not open source. This is a deliberate decision to protect the time, effort, and work invested in the project.

I understand that source code availability is important to some users, particularly for security verification and ensuring that the software does not contain malicious code. These concerns are legitimate, and compiled applications can also be inspected and analyzed through other methods.

DLL injectors are also commonly flagged by Windows Defender and other antivirus software, even when they are legitimate applications. This is an unfortunate limitation of this type of software.

CptnTrainer is still a relatively small project, with approximately 14–15 GitHub stars. At this stage, publishing the source code would expose it to potential misuse, unauthorized redistribution, commercial exploitation, or even someone claiming ownership of work they didn’t create.

Someone could take the entire codebase, release or sell their own trainer, build a larger GitHub presence around it, and potentially receive more recognition than the original project.

This policy may change in the future. If CptnTrainer grows, gains recognition, and establishes a solid community, I may reconsider making the project open source.

Until then:

* Compiled releases will remain publicly available.
* Community testing and bug reports are welcome.
* The source code will remain private.
* The open-source development branch will remain several versions behind the public releases.

This isn’t about hiding anything malicious. It’s about protecting independent development and ensuring that the work behind CptnTrainer remains properly credited.

</details>
<details>
<summary>🇫🇷 Français</summary>

CptnTrainer n’est actuellement pas open source. Il s’agit d’une décision volontaire visant à protéger le temps, les efforts et le travail investis dans ce projet.

Je comprends que l’accès au code source soit important pour certains utilisateurs, notamment pour vérifier la sécurité du logiciel et s’assurer qu’il ne contient aucun code malveillant. Ces préoccupations sont légitimes, mais il existe également d’autres méthodes pour inspecter et analyser une application compilée.

Les injecteurs de DLL sont également fréquemment signalés par Windows Defender et d’autres antivirus, même lorsqu’il s’agit de logiciels parfaitement légitimes. C’est une contrainte malheureusement courante pour ce type de programme.

CptnTrainer reste un projet relativement modeste, avec environ 14 à 15 étoiles sur GitHub. À ce stade, publier le code source l’exposerait à des risques de réutilisation abusive, de redistribution non autorisée, d’exploitation commerciale ou même d’appropriation du travail par quelqu’un d’autre.

N’importe qui pourrait récupérer l’intégralité du code, publier ou vendre son propre trainer, développer une présence GitHub plus importante et potentiellement obtenir davantage de reconnaissance que le projet original.

Cette politique pourra évoluer à l’avenir. Si CptnTrainer se développe, gagne en visibilité et construit une communauté solide, je pourrai envisager de rendre le projet open source.

En attendant :

* Les releases compilées resteront accessibles publiquement.
* Les tests communautaires et les rapports de bugs sont les bienvenus.
* Le code source restera privé.
* La branche de développement open source restera plusieurs versions en retard par rapport aux versions Release publiques.

Il ne s’agit pas de cacher quoi que ce soit de malveillant, mais simplement de protéger le travail d’un développeur indépendant et de garantir que le travail réalisé autour de CptnTrainer soit correctement reconnu.

</details>

---

## Table of Contents

- [Overview](#overview)
- [Usage](#usage)
- [Features](#features)
  - [Menu](#menu)
  - [Player](#player)
  - [Weapon](#weapon)
  - [Vehicle](#vehicle)
  - [Teleport](#teleport)
  - [World](#world)
  - [Display Panels](#display-panels)
  - [Injector](#injector)
- [Status](#status)
- [Feedback](#feedback)

---

## Overview

CptnTrainer is a standalone injector that loads a trainer DLL into a running `.exe` and opens a full menu directly inside the game.

- No game files to modify.
- No game folder touched.
- No traditional installation required.
- Settings, saved positions and logs stored separately.

---

## Usage

0. `CptnTrainer-Injector.exe` and `CptnTrainer.dll` on same folder
1. Run `CptnTrainer-Injector.exe`.
2. Select the running game process using the arrow keys.
3. Press `Enter` to inject `CptnTrainer.dll`.
4. Open the in-game menu:

| Device | Input |
|---|---|
| Keyboard | `F5` |
| Gamepad | `RB + A` |

> [!NOTE]
> All files written by the trainer (settings, saved positions, logs) are stored in:
>
> `%LOCALAPPDATA%\victory\CptnTrainer\`

---

## Features

### Menu

A reorganized menu designed around frequently used features:

**Player → Weapon → Vehicle → Teleport → World → Weather & Time → Misc → Settings**

- Keyboard navigation: arrow keys, Enter, Backspace and Delete.
- Gamepad navigation: D-pad and A/B buttons.
- Dedicated submenus for complex features.
- Experimental features marked with `[WIP]`.
- While the menu is open, only supported navigation inputs are captured by the trainer. Other inputs remain available to the game.

### Player

- **God Mode** — prevent player damage.
- **Heal & Armour** — restore health and armour.
- **Invisible** — hide the player model and prevent NPC reactions.
- **Noiseless** — make NPCs completely ignore the player.
- **No Ragdoll** — prevent ragdoll effects.
- **Unlimited Stamina**.
- **Wanted Level** — control the wanted level.
- **Character Attributes** — edit Lucia and Jason's attributes:
  - Max Health
  - Max Stamina
  - Max Focus
  - Values from 0 to 100, in steps of 10.
- **Noclip** — freely move around the world.
  - Keyboard controls.
  - Gamepad support: left stick for movement, right stick and triggers for vertical movement.

#### Money Management

- **Current Cash** — add cash using the game's native reward system.
- **Bank Balance** — directly modify the game's bank balance.
- Memory scanning only runs when confirming the operation, never while the menu is open.
- Optimized memory search for faster execution.

### Weapon

A complete weapon management system with all **106 weapons** from the game's catalog.

#### Give Weapon

Weapons are organized into 14 categories:

| Category | Category |
|---|---|
| Pistols | Revolvers |
| SMGs | Shotguns |
| Assault Rifles | Tactical Rifles |
| Snipers | Machine Guns |
| Launchers | Explosives |
| Special | Melee |
| Sports | Equipment |

- Actual in-game weapon names.
- Dedicated weapon selection submenu.
- Weapon slots are cleared before granting a new weapon to prevent conflicts when replacing an existing weapon.
- Ammunition options.
- Weapon damage options.

### Vehicle

#### Vehicle Spawning

- Cars
- Bikes
- Motorcycles
- Boats
- Aircraft
- Trucks
- Emergency vehicles
- Military vehicles

Vehicles spawn approximately 4 meters in front of the player, on the ground, for supported cars, bikes and motorcycles.

Other vehicle types retain their native spawning behaviour.

#### Vehicle Options

- Vehicle God Mode.
- Boost.
- Fuel.
- Nitro.
- Repair.
- Clean.
- Flip.

### Teleport

Bundled coordinate lists, organized by category:

- Cities
- Collection Cards
- WAiNK Scan Spots
- Unique Vehicles
- Vice City Shops
- Easter Eggs

Additional options:

- Save and reload your own position.
- Teleport to the map waypoint.
- Hop forward.
- Collection progress tracking, saved between sessions in `CptnTrainer-Spots.txt`.

### World

- Time of day.
- Weather control.
- Disable traffic and pedestrians.
- Moon gravity.
- Reveal map.
- Additional world options.

### Display Panels

| Panel | Description |
|---|---|
| **FPS** | Real in-game frame rate, plus frame-generation rate while generation is active. |
| **CptnTrainer Details** | CPU, GPU and RAM usage, GPU 3D load and VRAM, console and build information, upscaler, frame-generation and ray-tracing state, window resolution and panel performance cost. |
| **Logs** | Writes `CptnTrainer-logs.txt` while enabled. |
| **Save Screenshot** | Captures the next frame as a PNG, without the trainer menu. |

The Details panel automatically adjusts to its content and is always rendered underneath the main menu.

The trainer menu and display panels are excluded from supported screen-capture methods.

### Injector

- Select the running game process using `↑ / ↓`.
- Press `Enter` to confirm and inject.
- Only visible application windows are listed.
- System and background processes are excluded.
- No manual PID entry required.
- Double-injection protection.
- Supports different game ports and loaders, including FoxHound and Darner.
- Uninject and reinject support without restarting the game.

---

## Status

> [!WARNING]
> This project is a work in progress. Some features are experimental and may change between game builds.

- Features marked **[WIP]** rely on assumptions about the game's internals. They may have no effect or, in rare cases, cause the game to crash.
- Features known to cause crashes are greyed out, but unexpected issues may still occur.
- Some panels may display `-` when the game does not expose the required information to an injected trainer (for example, scene/output resolution or live GPU counters).
- Game updates may break existing features or require compatibility fixes.

---

## Feedback

If something crashes, misbehaves or looks wrong, please [open an issue](../../issues) describing:

- What you were doing.
- Which feature you were using.
- What you expected to happen.
- What actually happened.

### Logs

Including your log file helps considerably.

First, enable logging in:

`Main Menu → Settings → Other → Logs`

Then attach the following file to your issue:

```text
%LOCALAPPDATA%\victory\CptnTrainer\CptnTrainer-logs.txt
```

### Testing Appreciated

The following features are particularly useful to test:

- Giving weapons and switching between occupied weapon slots.
- Spawning cars, bikes and motorcycles.
- Using Noclip with a gamepad.
- Editing the Bank Balance.
- Selecting and injecting the game process.
- Uninjecting and reinjecting the trainer.

Feedback and bug reports help improve CptnTrainer and its compatibility with future game builds.
