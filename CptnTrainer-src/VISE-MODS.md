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

## Mods installed beside the game

Mods already in a runner are found where they are: `scripts\` and `plugins\`
beside the game exe (often `bin\`), and `mods\stream\` there or one folder up.
CptnTrainer then copies VISE beside the exe and starts it from there, so its
`vise.log` is there too. It never replaces a file it did not write
(`cptntrainer-vise.txt` lists them). Not for an Administrator game.

## Tied to CptnTrainer

No `xinput1_4.dll` is installed, so only CptnTrainer starts this VISE, and its
`vise_core.dll` refuses to start in a game where the trainer is not running.
Uninstall in the injector removes what CptnTrainer copied beside the game; your
mods stay. This does not stop anyone using the public VISE with the same mods.

## Limits

- Game build 1.0.2.1 only, like VISE.
- Entries that a mod adds to the VISE menu do not appear.
- Uninjecting CptnTrainer leaves VISE running until the game exits.
- `mods\` file overrides load late after an inject into a running game.
- A plugin is native code with the game's rights: add only mods you trust.
