# Contributing to CptnTrainer

Thanks for helping. CptnTrainer is a trainer for single-player use.

## Rules for every change

1. **Optimized**: nothing heavy on the render path or in the input hooks.
2. **Crash-safe**: check a pointer, a handle and a native's answer before using it. A wrong game build must switch a feature off, not crash.
3. **Works on every port**: do not rely on one runner's layout.
4. **Menu stays organised**: useful first, rarely used last. Mark untested features `[WIP]`.
5. **Six languages**: every text shown to the player goes through `lang::tr` and gets an entry in all the tables of `lang.rs` (English is the key; Turkish, French, Spanish, Simplified and Traditional Chinese).

## Set up and build (Windows)

You need Rust (stable, MSVC), Git, and the Visual Studio C++ and CMake tools.

```cmd
git clone https://github.com/CptnMathh/CptnTrainer.git
CptnTrainer\CptnTrainer-src\"BUILD ALL.cmd"
```

`BUILD ALL.cmd` builds the trainer DLL, then the injector, and copies both binaries to the repository root.

Some game data is private and listed in `.gitignore`. Without it the build succeeds with a warning per missing file, and the matching menu lists are empty.

## Test

```cmd
cd "CptnTrainer-src\Trainer src\CptnTrainer-menu"
cargo test
```

The tests that read private data fail without it. GitHub runs the Windows build and the tests that need no private data on every pull request.

Game code cannot be tested outside the game: say in your pull request what you tried in game.

## Find your way

[ARCHITECTURE.md](ARCHITECTURE.md) says where things live, which thread runs what and how to add a feature.

## Pull requests

- Work on a branch, one subject per pull request.
- Explain **what** changed and **how**, so it can be reviewed quickly.
- Fill in the checklist of the pull request template.
- Never commit binaries, private game data, keys or `discord-app.id`.

## Bugs

[Open an issue](https://github.com/CptnMathh/CptnTrainer/issues) with what you did, what you expected, what happened, and `%LOCALAPPDATA%\victory\CptnTrainer\CptnTrainer.log` (turn on `Settings → Other → Logs` first).

## Contributors

Thanks to everyone whose pull request is part of the trainer.

| Contributor | Pull requests |
|---|---|
| [CptnMathh](https://github.com/CptnMathh) | Project author and maintainer |
| [SPIN0ZAi](https://github.com/SPIN0ZAi) | [#33](https://github.com/CptnMathh/CptnTrainer/pull/33) Special & Standout vehicles · [#39](https://github.com/CptnMathh/CptnTrainer/pull/39) vehicle summon and care · [#41](https://github.com/CptnMathh/CptnTrainer/pull/41) emote wheel, locker, party mode and HUD · [#47](https://github.com/CptnMathh/CptnTrainer/pull/47) injection into elevated games · [#49](https://github.com/CptnMathh/CptnTrainer/pull/49) running alongside ViceHook · [#59](https://github.com/CptnMathh/CptnTrainer/pull/59) Tequila port |
| [zamblas](https://github.com/zamblas) (André Pereira) | [#43](https://github.com/CptnMathh/CptnTrainer/pull/43) repository hygiene and reproducible builds |
| [bugycugy](https://github.com/bugycugy) (Buğra Çağlar) | [#20](https://github.com/CptnMathh/CptnTrainer/pull/20) Turkish language · [#44](https://github.com/CptnMathh/CptnTrainer/pull/44) and [#63](https://github.com/CptnMathh/CptnTrainer/pull/63) Turkish updates |
| [woshicaidan](https://github.com/woshicaidan) | [#16](https://github.com/CptnMathh/CptnTrainer/pull/16) Simplified and Traditional Chinese · [#45](https://github.com/CptnMathh/CptnTrainer/pull/45) Chinese rewrite |

## License

By contributing you agree that your work is published under the [GNU AGPL v3 with additional attribution terms](LICENSE). Keep the notice at the top of every file.

The **Editor Mode is the exception**: it is proprietary, all rights reserved ([LICENSE-EDITOR](LICENSE-EDITOR)). Its sources, and those of the Nexus and Horizon layouts, are not in this repository: `src/public/` and `game/actions/public_editor*.rs` stand in for them. Do not copy the Editor from an older copy of this repository or from a build. A change to what the public code calls in those parts must keep the stand-ins compiling. Work brought from another project must keep its notice and be listed in [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.md).
