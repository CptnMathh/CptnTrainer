# WinMac / native Metal backend

This optional backend builds the existing trainer project as a Windows x64 ASI
that runs inside WinMac/Wine. WinMac renders the original menu through Metal;
the ASI does not install a DXGI Present hook or a separate overlay window.

The normal Windows DLL and injector are unchanged by default. The Cargo feature
`winmac-native` selects the host-input/rendering adapter and propagates that
feature to the shared menu. Do not use this ASI as the ordinary Windows trainer:
its initialization and rendering require a compatible WinMac host.

## Host requirement

The host must support `WinMacModInitializeV2`, `WinMacModUiV1` and
`WinMacModCaptureV1`, including selective input ownership. Stock WinMac v0.1.15
does not provide this extension. The reference integration was tested against
WinMac main `6a23a9428a9f68688a910388a1af9704c620a2ea` with the native-mod UI extension.
That host uses internal Metal bridge ABI 41 (UI call 31, HDR call 30).
The ASI uses the versioned mod API rather than those internal call numbers.
Build and install the host and its matching bridge together.

This repository builds only the trainer; it does not replace WinMac executables,
install Wine, modify launch settings, or ship host binaries.

## Build on macOS

Use an existing WinMac build environment: Rust 1.88 or newer, the
`x86_64-pc-windows-gnullvm` Rust target, Homebrew LLVM/LLD and MinGW, and Wine.
`WINMAC_ROOT` selects the host checkout; by default it is the sibling `WinMac`.
The helper uses that checkout's pinned Rust toolchain by default.
`MINGW_PREFIX`, `LLVM_PREFIX`, `LLD_PREFIX` and `RUSTUP_TOOLCHAIN` can select
existing toolchains. Missing tools/targets are reported rather than installed.
No newer Xcode requirement is introduced.

The public source omits its generated preview/model/teleport assets. If they
are already supplied, leave them in place. Otherwise, the optional recovery
tool reads the author's hash-pinned matching release as data, never executes it,
and refuses to overwrite differing assets:

```sh
ruby tools/recover-winmac-assets.rb
# Alternatively, pass the path to an already downloaded matching release.
WINMAC_ROOT=/path/to/WinMac bash tools/build-winmac.sh build
```

The build produces `target/winmac/CptnTrainer.asi`. Downloaded assets and build
products remain ignored; the trainer's dependency lockfile is tracked.
There is no separate native workspace or copy of the menu.

The equivalent feature selection with an appropriately configured Windows
cross-toolchain is:

```sh
cargo build --release --locked \
  --manifest-path "CptnTrainer-src/Trainer src/Cargo.toml" \
  --target x86_64-pc-windows-gnullvm --features winmac-native --lib
```

Omit the feature for the existing Windows DLL/injector build.

## Install and use

Quit the game first. Copy only `target/winmac/CptnTrainer.asi` into the mod folder
selected by WinMac's `WINMAC_MODS_DIR`, replacing an older copy of this trainer.
Do not load two native trainer UIs at once. Use the normal launcher afterward.
No shader caches, saves, settings or other mods need to be removed or replaced.

- **F4**, **Insert**, or **RB+A** opens/closes the menu (R1+Cross on PlayStation).
  Apple keyboards may require **fn+F4**.
- If activation is requested, enter the game world and press **F8**.
- The D-pad navigates; ordinary gameplay sticks, triggers and unrelated
  keys/buttons pass through. Held menu controls are blocked until released.
- Text entry, mouse interaction and editor modes reserve the controls they use.
- **F10 / View+Menu** remains host settings and takes priority.

The original gameplay actions, previews, teleports, scene and pose systems stay
in the shared menu. Game actions run on the script thread using the title image
and relocated TLS slot supplied by WinMac.
Windows-injector integrations are not enabled in this backend: Discord Rich
Presence, DXGI recording/screenshots, renderer-owned frame caps/sharpening,
hot-uninject and the injector's external extension interface. Unsupported
features report unavailable; use WinMac/macOS rendering and capture controls.
Use only in offline/single-player play.

## Verification

```sh
bash tools/build-winmac.sh test
bash tools/build-winmac.sh menu-test --skip tree::tests::script_features_say_why_they_are_not_there
bash tools/build-winmac.sh smoke
```

The adapter tests cover input ownership, D-pad-only navigation, gameplay
passthrough and alpha/highlight conversion. The smoke test loads the real ASI
against an inert PE fixture with game actions disabled, then verifies F4,
controller opening, selective capture and host-settings priority. Tests use a
separate Wine prefix (`target/winmac-tests/prefix`, or `CPTN_TEST_PREFIX`) and the
smoke test uses temporary trainer settings, not the player's settings.

`target/winmac/menu-frame.bin` contains the smoke test's actual menu draw frame.
A compatible WinMac checkout can validate its SDR/HDR Metal output with:

```sh
sh /path/to/WinMac/tools/macos/tests/mod-ui.sh "$PWD/target/winmac/menu-frame.bin"
```

The excluded menu test is an unchanged upstream assertion: it expects `natives`,
while the existing unavailable message is `Not available yet in this build.`
The helper does not hide that failure; running `menu-test` without the explicit
skip still runs the original test.
Automated tests do not validate every engine action. Verify activation and the
gameplay features you use in a fresh single-player session.
