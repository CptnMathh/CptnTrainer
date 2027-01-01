# CptnTrainer — how the project is organised

This page is the map of the source: where things live, which thread runs what,
and where to put a new feature. It describes the code as it is; the last
section lists what is known to be untidy and how it should be split.

The Editor Mode (`spooner.rs`, `spooner/`, `scenes.rs`, `race.rs`, `thumbs.rs`,
`game/objects_data.inc`, `game/actions/editor_game.rs`, `editor_tools.rs`) and the
Nexus and Horizon layouts (`nova.rs`, `horizon.rs`) are kept outside this
repository. `build.rs` compiles them in when their files are present (cfg
`editor`, `visuals`); otherwise `src/public/` and
`game/actions/public_editor*.rs` stand in. A change to what the public code calls
must keep both builds compiling.

## Layout

| Path | What it is |
| --- | --- |
| `CptnTrainer-src/Trainer src/` | The trainer: one `cdylib` (`CptnTrainer.dll`) made of this crate and the `CptnTrainer-menu` library. It is not shipped alone: the injector embeds it (`include_bytes!`), which is why `CptnTrainer-Injector.exe` weighs about 50 MB and is the only file users need. |
| `CptnTrainer-src/Trainer src/src/` | The DLL side: `lib.rs` (entry, guard, unload), `hooks.rs` (input hooks), `overlay.rs` (the overlay window), `recorder.rs` (screen recorder), `version_proxy.rs` and `winmm_proxy.rs` (the DLL doubles as a proxy). |
| `CptnTrainer-src/Trainer src/CptnTrainer-menu/` | The menu library: model, tree, painter, settings, and under `src/game/` everything that touches the title. |
| `CptnTrainer-src/DLL Injector/` | The injector (GUI, update check, log viewer) and its `proxy/` crate. |
| `Logs Reader/` | Scripts that show the trainer's log. |
| `docs/images/` | Pictures used by the READMEs (`README*.md`). |

`gauges.rs` draws the illustrated speedometers and `gaugekit.rs` is their drawing
kit; `app.rs` shows them, `game/actions.rs` (`dashboard`) reads what they show.

In the menu library, `nova.rs` draws the Nova layout (one draw list, painted
by `overlay.rs`), `spooner/` is Editor Mode's screen and library, `thumbs.rs`
keeps the object thumbnails and `game/actions/editor_tools.rs` takes them.

Private game data (`previews.bin`, `peds.txt`, `data/*.txt`, ...) is listed in
`.gitignore` on purpose. Without it the build succeeds with a warning for each
missing file, and the matching menu entries are empty.

`installed.rs` finds the modded vehicles (reads files only, no game); VISE is
not part of the trainer. Editor Mode
keeps edits of the map's own props apart from what it makes: a map prop is
moved or hidden, never deleted, and an edit waits in `GAME_PENDING` until the
world has streamed its prop in (`game/actions.rs`, "props of the map").

## The threads

* **Menu / HUD thread** (`menu/app.rs`). One frame loop: reads the keyboard and
  pads (`poll.rs`, `input.rs`), moves the menu (`model.rs`), polls the Emote
  Wheel and the Editor Mode, and builds draw lists (`overlay::Cmd`) that
  `paint.rs` / `overlay.rs` turn into pictures. `src/overlay.rs` (DLL side)
  shows them over the game's window. Everything the trainer says goes through
  `toast.rs`: one stack of cards in the bottom right corner, in a small window
  of its own over the menu.
* **The title's script thread** (`game/scriptthread.rs`). A hook on a native
  every script calls lets our code run there: this is where natives are called.
  `game/actions.rs` keeps jobs for it (editor, race, scene loading, vehicles,
  emotes) and per-frame ticks.
* **The title's own thread** (the cheat update hook found by `game/sites.rs`).
  `ask(Request::...)` only queues a request; the title performs it later.
  Anything that must happen *now* belongs to a script-thread job instead.
* **Low-level input hooks** (`src/hooks.rs`). They decide what the title still
  sees of the keyboard, mouse and pads while the menu, the editor, the Emote
  Wheel or its Locker own them.

Lock order, where more than one lock is taken: editor, then scenes; race: editor,
then live state.

## Boot

The trainer stays dormant (touches nothing of the game) until the player ped
holds still. Then `game/mod.rs` finds the title's image, `game/sites.rs` looks
for each place it needs by byte pattern and logs `config: sites N/M found`; a
missing site is logged with what it was for, and if the hook's own sites are
missing the log says `hook off` and the game actions do not start. A different
build of the title is the usual cause: the patterns in `sites.rs` are written
for specific code.

## Input, in one place

A key or pad button is read by `poll.rs`, mapped by `input.rs`, consumed by the
owner of the moment (menu, Editor Mode, Emote Wheel, Locker) and hidden from
the title by `src/hooks.rs`. A button that is not consumed always reaches the
game. The Emote Wheel is shown by RB + B on a pad (a quick press toggles it; B, `Esc` or picking an emote also close it)
or by `Z`; `holdkey.rs` tells a short press (the game's) from a long one.

## Adding a feature

1. A row: add the page item in `tree.rs` (an id such as `fun.emote_locker`, a
   label, a help text).
2. Its text in the other languages: `lang.rs`, English key to translation.
3. What it does: a match arm for the id in `game/actions.rs` (`apply`, and `value`
   for what the row shows), and an `available` rule (what it needs from the title)
   next to the others.
4. Whatever state it keeps: a module of its own (like `race.rs`, `scenes.rs`,
   `emotewheel.rs`) with a pure core that can be unit-tested without the game.

## Conventions

* Every source file starts with the licence header; do not remove it.
* Each module opens with a `//!` paragraph saying what it is for.
* An `unsafe` block carries a `// SAFETY:` line saying why it is sound (most do;
  new ones must).
* Pure logic (geometry, parsing, state machines) is separated from code that
  reads the game, so it can be tested natively: `wheelgfx.rs`, `holdkey.rs`,
  `race.rs`, `scenes.rs` are examples. Game code cannot be tested outside the
  game.
* Release builds are kept at zero warnings.
* Line endings: most files are CRLF in the working tree; see the last section.

## Line endings and lockfiles

* `.gitattributes` keeps LF in the repository; `.cmd` and `.bat` are checked
  out with CRLF, which `cmd.exe` needs.
* The three `Cargo.lock` files are committed. When a version number or a
  dependency changes, commit the lockfile with it.

## Known debts

* `CptnTrainer-menu/src/game/actions.rs` is about 22,000 lines. It should become a
  `game/actions/` folder split by feature area (player and world, vehicles,
  Editor Mode and races, emotes, weapons, requests to the title thread), one
  area per change, built after each, with the shared statics moved with the
  functions that use them.
* `CptnTrainer-menu/src/emotewheel.rs` is about 4,000 lines and holds five things: asset
  packs, audio, the favourites store, the Locker and the wheel (input and
  drawing). It should become `emotewheel/` with one file for each.
* Two local branches (`pr33-review`, `pr41-review`) are review leftovers.
* `docs/images/emotes/` shows the previous look of the Emote Wheel.
