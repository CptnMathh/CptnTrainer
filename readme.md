# CptnTrainer

An unofficial trainer menu preview for the GTA 6 title — a faithful,
fully interactive recreation of the in-game trainer's menu, running
entirely in the browser. Every page, item, toggle, number, choice and
submenu of the real trainer is here; nothing touches the game — it is
a visual and navigational demo.

## Live preview

**https://cptnmathh.github.io/CptnTrainer/**

## Controls

| Input | Action |
|---|---|
| `↑` / `↓` | Move the selection (wraps around) |
| `→` | Open a submenu / flip a toggle ON / raise a value |
| `←` | Back on actions & submenus / toggle OFF / lower a value |
| `Enter` / `Space` | Activate the selected item |
| `B` / `Esc` | Back — closes the menu on the main page |
| `F5` / `Insert` | Open / close the menu |
| Mouse | Hover shows the gradient outline, click selects, click again activates |

## Features mirrored from the trainer

- **54 pages, ~1 300 items**: Player, Weapon (14 categories), Vehicle
  (full spawn tree), Teleport (all spots), World, Weather & Time,
  Misc, Settings.
- **Settings > Menu works live**: Visual (Base / New layout), Toggle
  style (ON/OFF / CheckBox), Colours (Discord / Base / GTA 6 New with
  animated RGB outline), Banner (Old / New artwork), Density and
  Opacity — persisted in `localStorage`.
- Same navigation semantics as the trainer: `→` only opens submenus,
  `←` goes back on one-shots and submenus, values step on the arrows,
  and the big grants (stats, cash, relationship) pick-then-apply on
  Enter.
- The ⚠ marker on *Reveal map*, the dimmed *Explosive ammo* with its
  reason, scroll arrows on long lists, and the help line under the
  rows.

Built by [CptnMath](https://github.com/CptnMathh).
