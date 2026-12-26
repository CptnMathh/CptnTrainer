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
| `F4` / `Insert` | Open / close the menu |
| Mouse | Hover shows the gradient outline, click selects, click again activates |

## What it shows

The menu of **CptnTrainer 3.5.0**, generated from the trainer's own code:
Favourites, Player, Vehicle (with Mod vehicles), NPC, Weapon, Teleport,
World, Weather & Time, Fun, Misc and Settings (with Installed mods).

The mod entries are demo examples. Editor Mode and anything that needs the
game only exist in the trainer itself.

## Update the preview

1. On `main`, in `CptnTrainer-src/Trainer src/CptnTrainer-menu`:
   `cargo run --example dump_tree > tree.js`
2. Copy `tree.js` here and run `python build.py`.

## License

[GNU AGPL v3 with additional attribution terms](https://github.com/CptnMathh/CptnTrainer/blob/main/LICENSE).

Built by [CptnMath](https://github.com/CptnMathh).
