# VISE mods in CptnTrainer

CptnTrainer starts [VISE](https://github.com/letilav0/VISE) (MIT, by letilav0),
so mods made for VISE need no separate install. The VISE menu is not included.

## Build (Windows)

```powershell
cd CptnTrainer-src
./build-vise.ps1
cd "Trainer src"; cargo build --release; cd ..
cd "DLL Injector"; cargo build --release
```

Skip `build-vise.ps1` to build CptnTrainer without VISE.

## Add mods

In `%LOCALAPPDATA%\victory\CptnTrainer\vise\` (created at the first inject), or
`Program Files\CptnTrainer\vise\` when the game runs as Administrator:

| Mod | Folder |
| --- | --- |
| Luau script (`.luau`) | `scripts\` |
| VISE, ViceHook or ScriptHook-VI plugin (`.asi`) | `plugins\` |
| Loose game files | `mods\` |

`vise.log` in that folder says what loaded.

## Limits

- Game build 1.0.2.1 only, like VISE.
- Entries that a mod adds to the VISE menu do not appear.
- Uninjecting CptnTrainer leaves VISE running until the game exits.
- `mods\` file overrides load late after an inject into a running game.
- A plugin is native code with the game's rights: add only mods you trust.
