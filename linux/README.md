# CptnTrainer with VODKA on Linux (experimental)

Use the Windows trainer through [VODKA's Linux runner](https://github.com/skuza-oss/vodka/blob/main/linux/README.md) and Proton. This helper uses VODKA's extra mod directory for one launch. It does not run the injector or modify the game, VODKA installation or global shell configuration.

## Setup

1. Get the game working with VODKA first. Prepare shaders normally. The helper targets VODKA 0.7.7 and requires Bash and GNU coreutils.
2. Download `CptnTrainer-Injector.exe` from [Release-v3.3.0](https://github.com/CptnMathh/CptnTrainer/releases/tag/Release-v3.3.0). Only use mods you trust. They run with access to your files.
3. From the CptnTrainer repository root, run the commands below. Replace both example paths. Use the same Proton settings as your usual launch.

```bash
bash linux/vodka.sh install "$HOME/Downloads/CptnTrainer-Injector.exe"
vodka="$HOME/Games/vodka"
game="$HOME/Games/Grand Theft Auto VI"
bash linux/vodka.sh run "$vodka" --print-env "$game" -- --console series-s
bash linux/vodka.sh run "$vodka" "$game" -- --console series-s
```

The preview checks paths without starting Proton. Once gameplay begins, press **F4**, **Insert** or **RB + A**. The menu may be unavailable during loading. In-game behavior still needs testing.

## Files and rollback

Under `$XDG_DATA_HOME/cptntrainer/vodka` (default `~/.local/share/cptntrainer/vodka`):

- `mods/CptnTrainer.dll` is the trainer. Keep this folder dedicated to trusted files. VODKA may also load its normal mods.
- `data/` holds separate game settings and saves. Expect first-time setup.
- `vodka.log` records the latest run. Copy it before retrying and redact personal information before sharing.

The shader cache and Proton prefix remain shared. Trainer preferences live under `%LOCALAPPDATA%\\victory\\CptnTrainer` in that prefix. To play without this trainer, close the game and launch normally. To uninstall, remove only the helper's DLL. Keep the data folder to retain progress.

## Release maintenance

The v3.3.0 installer embeds the DLL as raw bytes. The helper checks the entire asset against GitHub's SHA-256 before reading a fixed byte range, then verifies the DLL before installing it. Other versions fail closed. Do not reuse the offsets for a new build. Publishing the standalone DLL from `BUILD ALL.cmd` would remove the need for release-specific extraction.

Run `bash linux/test-vodka.sh /path/to/CptnTrainer-Injector.exe` to test installation and argument handling in a temporary directory without launching the game.
