<!-- CptnTrainer - a standalone in-game trainer
Copyright (C) 2025-2026 CptnMath

License: GNU Affero General Public License v3 with additional terms
(attribution is mandatory in any reuse, including AI-generated output).
See the LICENSE file at the repository root. This notice must not be
removed. -->

# CptnTrainer — project memory (compacted 2025-12-07)

Rust DLL trainer injected by CptnTrainer-Injector.exe. No git repo — this file
is the project memory. Verbose pre-compaction history: `FEATURE-PORT-archive.md` beside this file.

## Build / test / deploy
- Workspace: `Trainer src` (menu crate `CptnTrainer-menu`).
- `cargo test --release` → **71/71**, `cargo build --release` → zero warnings.
- DLL output: `Trainer src/target/release/CptnTrainer.dll`; deploy by copying
  over `E:\GTA 6\Trainer Injector\CptnTrainer.dll`. If busy: copy as
  `CptnTrainer.new.dll`, rename old to `CptnTrainer.old.dll`, rename new in.
- Version **3.0.0** (both Cargo.toml). User must re-inject for any change.
- In-game log: `CptnTrainer.log` (gated by persisted Logs toggle + env
  `CPTNTRAINER_LOG=off`).

## Critical architecture facts (hard-won, do not rediscover)
- Mouse freeze root cause (cycle 33): the re-centre put-back machinery in
  the LL hook (LL_USER/LL_SET, jump detection, real_set_cursor) fought the
  game's own cursor management and froze the pointer — DELETED entirely.
  WM_MOUSEMOVE is never swallowed: the raw input detour already zeroes
  mouse packets for the title while pc_open, so the camera stays still
  without touching the cursor. The LL hook now swallows ONLY buttons and
  wheel. Never reintroduce cursor repositioning — the cursor is the user's.
- vehicle.god = showroom condition (cycle 33): the flag implies the full
  car care in car_care_tick — SET_VEHICLE_FIXED once a second, continuous
  dirt/decal cleaning, engine/body/petrol health topped to 1000 once a
  second, and the invincible marks re-applied every second so a vehicle
  entered AFTER the toggle gets them too (the toggle-time application
  alone left new vehicles unprotected).
- Mouse LL hook perf (cycle 33): WindowFromPoint/GetWindowLongPtr syscalls
  ran on EVERY mouse event even menu-closed — a gaming mouse at 500-1000 Hz
  stalled the input chain (the "mouse blocks" report). Now the z-order query
  runs only while the menu is open inside the game rect, cached 48 ms;
  menu closed the hook costs two atomics. people.save_bodyswap was missing
  from the available table and fell into the default deny — greyed row;
  it is a pure settings toggle, always Ok.
- Uninject crash (cycle 33 fixes): three holes closed. (1) The money scan
  thread was DETACHED — an uninject mid-scan unmapped the module under it;
  it is now tracked and joined in actions::quit (it answers the quit flag
  inside one 4MB chunk). (2) scriptthread::uninstall outwaiting IN_FLIGHT
  used to log and PROCEED — a job still inside the module at unload is a
  guaranteed crash; shutdown now reports unclean and the module stays
  loaded inert (hooks restored, trainer invisible) rather than taking the
  game down. (3) Ordering confirmed correct: flags drain → join script
  thread → scriptthread uninstall → sites uninstall → 250ms beat → free
  stub → quiet_closures (closure page never freed, call trampoline becomes
  a bare ret, copy is position-independent, drop is a ret).
- Uninject crash (cycle 35 fix): the scriptthread hook on the game's
  PLAYER_PED_ID handler was NEVER uninstalled — after unload every script
  thread jumped into freed DLL memory each frame. scriptthread::uninstall()
  now restores the prologue (threads held), clears queued jobs, outwaits
  IN_FLIGHT; the trampoline page is deliberately NEVER freed (same
  philosophy as CLOSURE_PAGE). Order in game::shutdown: actions::quit()
  (the drain needs scriptthread) → join module-wait thread (its handle is
  now stored in WAIT_THREAD — it was never joined) → scriptthread::uninstall
  → sites::uninstall.
- Speedometer (cycle 35): continuous 64-segment overlapping arc (no visible
  squares), gradient green→amber→red, needle of overlapping dots every 2px
  with a bright tip, tremble jitter ±0.055 rad scaled by fill² (still at
  rest, shaking near top speed), HUD ticks 20/s while speedo is up.
- Clear Area (cycle 33 fix): the ambient filter at entity+0xE8 is bits
  **18-21** in 1..=5 (palmline: `(v >> 18) & 0xF`) — the trainer shifted by
  12, so almost nothing passed the filter and nothing was ever deleted.
- Freecam crash hardening (cycle 33): NaN/inf camera coordinates crash the
  renderer — birth coords and the accumulated fly position are validated
  finite/<1e7 (a runaway position turns the toggle off instead of the game).
  No camera writes during cutscenes/fades (transitions tear scripted cameras
  down behind the trainer's back). Movement keys are gated on the menu being
  closed (palmline parity — menu navigation no longer flies the camera).
- Mouse low-level hook (cycle 33): foreign click-through overlays (RTSS,
  Discord, capture tools — WS_EX_TRANSPARENT) under the cursor no longer
  release the mouse to the game: a click there falls to the title beneath,
  so the menu keeps it. Only opaque foreign windows pass the click through.
- Mouse unlock (cycle 34, the user's "the game locks the mouse"): three
  layers, all active only while the New PC menu is open and only over the
  game window — Windows and other apps are never touched.
  1. IAT detours of SetCursorPos/ClipCursor/GetRawInputData (no-op
     re-centre, unclip, emptied mouse packets) — IF the game imports
     them statically; a log line per name tells when 0 slots patched
     (dynamic resolution).
  2. The unlock beat: overlay loop calls ClipCursor(NULL) every 4 ms
     while the menu is up — a dynamically resolved confinement is
     undone at most a beat after the game re-applies it.
  3. The anti-recentre: in the LL hook, a jump landing exactly on the
     game window's centre (±2px) with a >50px teleport is the game's
     re-centre, not the player's hand — the cursor is put back where
     the player left it (LL_USER), the echo of our own restore is
     swallowed via LL_SET. Slow passes through the centre are the
     player's and pass untouched.
- Preview size byte encoding: the ui_word top byte stores percent/10 (5-30
  for 50-300%); the settings file keeps the true percent. The card grows
  with the picture (never crops), clamped scale 0.5-3.0 in preview_size().
- Animal families: typed first (Amphibians, Birds, Crustaceans, Fish,
  Reptiles), catch-all "Other Animals" LAST (ex-Mammals, deleted at user
  request). Big Head keeps only ag_beu* rows. NPC catalogue labels that
  collide after tag-stripping (variants _f_00/_f_01) keep their tail so
  "Mission & Other" rows no longer look doubled.
- **Natives run in two ways**: direct worker-thread calls (read-only tolerant
  ones, palmline pattern) and `scriptthread` posts for anything spawning or
  player-indexed. Spawning/deleting from the wrong thread crashes the game.
- `GET_PLAYER_INDEX = 0x26A8372BB81C7A4F` is the ONLY valid player-index
  native (palmline-proven). A phantom `PLAYER_ID 0xBE0F39BFDF49C015` existed
  and was removed — never reintroduce it.
- `SET_EXPLOSIVE_AMMO = 0xFC2FB742A0E6A6F3`, `SET_FIRE_AMMO = 0x080FFE81EDA3499E`
  are player-index natives — scriptthread only.
- Freecam runs fully on script threads since cycle 27; a resurrection race
  (queued tick re-creating the camera after teardown) is fixed: jobs refuse
  when the toggle is off, max one tick queued.
- Body-switch carry-over: `WEAPON_CARRY` pump regrants weapons one by one;
  the inventory request MUST use `ammo_quantity: 9999` (0 gave empty guns).
- Old body-switched peds are reset to plain civilians (clear tasks,
  rel_civilian, wander) or they stay friendly/bodyguard-flavored.
- palmline's swap.rs busy() is ported (cycle 32): CHANGE_PLAYER_TO_PED
  while SEATED IN A VEHICLE was the user's spawn-in-car crash — palmline
  refuses every swap in that state ("get out of the car first"), plus
  during character switches and cutscenes/fades. swap_busy() gates
  become_ped itself (choke point for every path), the manual entries show
  the exact reason, and the startup restore POSTPONES while driving or
  mid-switch instead of firing or burning a retry.
- Save Body Swap toggle (cycle 32): NPC > Save Body Swap, persisted as
  save_bodyswap in the .txt (default ON). Off = no body ever written, and
  turning it off erases player_body on the spot so no stale body returns.
  PROTAGONIST GUARD: player_jason (0xB7431D4F0C0A634F) and player_lucia
  (0xA6B910D64A400959) are the title's own leads — a false swap. They are
  never written (save coerces to None) and never restored (startup filter),
  whatever the toggle.
- Body auto-restore at injection: `player_body` hex in the settings .txt;
  `Back to yourself` writes None. Startup gate requires ALL of: scriptthread
  open, live local ped pointer with non-origin position, no
  IS_CUTSCENE_PLAYING, no IS_SCREEN_FADED_OUT — else postpone 120 frames
  WITHOUT consuming the 3 real retries. Restoring into a half-built world
  crashed the game before this gate.

## Preview/picture system (CPV1)
- `previews.bin` = `include_bytes!` in previews.rs. Format: `CPV1` + u32 count
  + per entry: u8 keylen, key, u16 w, u16 h, u32 zliblen, zlib RGBA.
- Lookup: binary search, only the hovered row inflated, last one cached.
- Keys: vehicles `spawn.model.<modelname>`, NPCs/animals
  `people.model_<murmur3-x64-128-low hex16 of lowercase model>`,
  weapons `gm.weapon_<hash as 8 uppercase hex>` (= the menu row id verbatim).
- `people.spawnped_<hex>` rows alias to `people.model_<hex>` in `find()` —
  do not duplicate image data.
- `menu.preview_size` aliases to `spawn.model.akane` (the live example car
  for the Picture-size slider; note: `akane` NOT `akanex` — that typo killed
  the preview for a whole cycle).
- Current pack: 530 entries — 273 vehicles, 152 people/animal portraits,
  105/106 weapon icons (only Easter Egg has none, deliberately).
- gtabites.com fallback scraped (cycle 32): 30 notable characters, CDN
  images at gtabites.b-cdn.net (paths inconsistent: most under
  /2026/cards/<slug>.jpg, some directly /characters/<slug>.jpg — 404s mean
  try the other shape). Added 11 portraits+names (Mendez, Petra Navarro,
  Raymond, Shanese, Stefanie, Cal Hampton, Drequan Priest, Raul Bautista,
  Roxy, Bae-Luxe, Phil Cassidy). npc_display.inc is at 39 rows.
- NPC portrait coverage is at its realistic ceiling: the ~2180 uncovered
  models are anonymous crowd archetypes (a_f_m_aa_*), and most remaining
  cs_* are unnamed-in-marketing background roles no showcase site covers.
- Picture size slider 50–300% persisted as `ui_preview_size`; scales every
  menu picture live at draw time.
- Cycle 33 HD re-bake: the 273 vehicles re-fetched from the FULL sixstarmods
  images (`/vehicles/<name>.webp` = 512×256, not `mini/`), resized to 240px
  wide (was 120 — the original pipeline thumbnailed even the minis in half).
  Pack 8→16.5 MB, baked into the DLL. NPC portraits and weapon icons still
  at their original resolution — re-baking them is an open item (meowdb
  portrait sources: `meowdb.com/gta6/media/npc-portraits/<name>.webp`;
  npc_matches.json in %TEMP% has the key mapping).
- Font atlas: EXTRA grew to 44 chars — French/Spanish/German accents and
  ligatures (à â ç è ê ë î ï ô ö û ù ü œ æ á í ó ú ñ ¿ ¡ + capitals).
  Missing glyphs rendered as '?' before.
- Rail icons (`vector::Icon::for_label`) matched ENGLISH keywords on the
  TRANSLATED label → every category fell to a dot in other languages. Now
  matches all four languages' words against the accent-folded label.

## Asset pipelines (scripts in %TEMP%, regenerate if lost)
- Packer pattern: parse existing previews.bin into dict, add entries, rewrite
  wholesale. Python murmur3 x64-128-low implementation verified against the
  trainer — reuse it verbatim.
- grandtheft.gg: server-rendered WordPress cards, 48 entries max per section
  (/page/N/ soft-200s back to page 1 — no pagination). Card regex:
  slug in href, webp in `static.dotgg.gg` url(), display name in first text
  cell. Uses the SAME community lore names as the trainer's weapon table.
- sixstarmods.com/wiki: rows with `data-pic` + hash + class labels. Vehicle
  pics key EXACTLY by trainer model names. Weapon/ped hashes are fan
  reconstructions — joaat/wiki-hash matching to trainer keys is a PROVEN DEAD
  END (0 intersections, don't retry). Weapon images were still usable by
  re-keying wiki class pictures (Pistol/Shotgun/Sniper/Throwable/Sports/Tool)
  under the trainer's own gm.weapon keys — the user prefers logical class
  matches over exact names.
- meowdb.com: Cloudflare 403 on direct fetch.
- NPC display names: `npc_display.inc` (28 rows, grandtheft proper names,
  ASCII-transliterated) overrides labels in ped_catalog_pages; raw model
  stays the key. player_jason/player_lucia hand-mapped to jason-duval/
  lucia-caminos. Fuzzy matching false-positive trap: cs_mandy/cs_sandy both
  ratio-matched "Andy" at 0.888 — audit before trusting.

## NPC catalogue
- 2321 models (peds.txt). Protagonists are `player_jason`/`player_lucia`
  (proof: joaat hashes match palmline's 0x072b3ff4/0xd058819f).
- Categories: Player & Protagonists, role groups, Big Head (all ag_*),
  animals in 6 families (Amphibians/Birds/Crustaceans/Fish/Mammals/Reptiles).
- Tag stripping: prefixes cs_,ci_,cra_,sws_,player_,ig_,u_m_,u_f_,mp_,s_,g_
  and tails _m_XX/_f_XX/_XX/_m/_f.
- The catalogue exists twice in menu: Play as NPC (bodyswitch) and Spawn NPC
  (plain spawn, kind 0), sharing one builder.

## Settings persistence (.txt)
- Persisted: positions+names, all ui_* visuals, fps/details panels, logs,
  speedometer, esp mode/range, language, rec_fps, weapons_anywhere,
  infinite_ammo, first_person, no_vignette, clock_sync, w_clear_radius,
  ui_preview_size, player_body. The four flag toggles restore into FLAGS_ON.
- Session-only (purged from file): fast_run, super_strength, auto_skip,
  skip_cutscenes, hide_hud, auto_repair, always_clean, fly_speed,
  guards_count, ui_pc_anims, restore_switchedbodyNPC (dead key, purged).
- PC animations: not an option anymore — always on in New PC layout.

## UI facts
- Favorites: controller Y, keyboard F, mouse middle click; rail at the top
  of New PC. No main-menu Search row (Ctrl+F + bar cover it).
- Speedometer: 20-segment bar (green/amber/red, growing segments), same
  screen footprint, responsive via the 16:9 frame scaling.
- Focus fix: the input hook decides z-order via WindowFromPoint — clicking a
  window floating above the game passes through.
- Translations: lang.rs EN/FR/ES (ASCII only — the font has no CJK, so
  Ru/Ja were dropped), row in Settings, persisted, instant rebuild via
  replace_pages. Coverage: main menu + structure (~35 strings); help texts
  remain English — extension is mechanical.

## Perf architecture (audited cycle 31b — sound, keep it that way)
- Every tick gated by its atomic flag BEFORE any native call; frequencies
  frame-modulated (every 2/4/6/60/120). Idle worker cost: a few uncontended
  mutex locks per frame.
- Memory: all game reads through validated ReadProcessMemory-style accessors
  returning Option — never raw dereferences.

## Cycle 33 fixes (2025-12-07)
- Weapons anywhere: the missing palmline half — DISABLE_PLAYER_FIRING
  (0x2A060376D68F6D60, player-index, arg 0) now posts with the selection
  re-enable. Selection alone left the trigger locked in restricted areas.
- Wanted 6 stars: the ceiling is a plain i32 global at base+0x0a0206cc
  (palmline reads it there) — now written DIRECTLY as well as through
  SET_MAX_WANTED_LEVEL, in both the set path and the keep-up tick; the
  native's write alone did not always land.
- Speedometer: segment bar removed. Real dashboard gauge — half-circle
  of 12 zoned ticks (green/amber/red) and a dotted needle sweeping 180°:
  flat-left at rest, vertical mid-dial, flat-right at top speed. Digital
  km/h + mph inside the arch. Same panel footprint, same 16:9 scaling.
- My vehicle submenu deleted (make/bring/forget were session-only and
  unreliable); Remove tracker moved to the top of Vehicle controls.
  Page constants re-chained (all relative), handlers left as dead arms.

## Menu layout notes (cycle 33)
- Vehicle menu: "Controls" and "Care & spawns" submenus are GONE — everything
  merged into "Vehicle mods" (mods, Remove tracker, spawn management, then
  the little-used engine/doors/lights/hazards at the bottom). Auto-repair,
  Always clean, Clean and Engine repair rows deleted — indestructible covers
  them continuously. VEHICLE_CARE/VEHICLE_CONTROLS page slots are retired
  redirects (unreachable, kept because the pages table is dense).
- menu.language is a pure menu setting — in tree.rs's available Ok list;
  never gate it on game readiness.

## Mouse hover after clicking a foreign window — FIXED
The New PC mouse was gated on the title holding the FOREGROUND focus:
clicking another PC window stole it, and merely coming back over the
menu never returns it — hover stayed dead until clicking the title.
Now: the mouse answers whenever the cursor is inside the title's
rect (the overlay is topmost — focus is irrelevant), and clicks are
still filtered per-point by the low-level hook's z-order verdict,
published to the menu crate as `knobs::title_under_mouse()`, so a
click meant for a foreign window covering the point never clicks the
menu. Hover is always fine; only click edges are filtered.

## Cycle 33b — HD re-bake 2 + clone fix + F4
- NPC portraits: 26 re-baked at 240px from grandtheft `static.dotgg.gg`
  originals (1600×900!) via npc_matches.json. KEY FORMAT IS UPPERCASE hex
  (`people.model_%016X`) — the lowercase first pass matched 0 entries.
- Weapons: 79/105 keys upgraded by PIXEL-MATCHING (no name mapping needed):
  inflate each distinct packed image, compare 32×32 grayscale MSE (<900)
  against wiki full images `/weapons/<name>.webp` (445×146, not mini).
  28 keys still low-res — their sources are grandtheft, open item.
- Animals: 91 entries upgraded same way against `/animals/<name>.webp`.
  Pack now ~23 MB.
- Protagonist clones: playing as a catalogue Lucia/Jason then leaving
  that body left the clone wandering as a double. Now become_ped DELETES
  a departed body whose model is a protagonist — UNLESS it is
  SWAP_ORIGINAL (needed for Back to yourself). Tracking: CURRENT_BODY_KEY
  set in save_body BEFORE its protagonist filter. Non-protagonist bodies
  still wander as plain NPCs (user's standing request).
- F4 with foreign focus: Toggle keys (F4/Insert) now answer whenever the
  menu is open and the cursor is inside the game rect, even unfocused.
  All other keys stay focus-gated so typing elsewhere never navigates.

## Injector is now a plain injector (v0.3.0)
The embedded DLL is gone: no include_bytes, no temp staging, no build
dependency on the trainer crate. stage_dll ONLY uses CptnTrainer.dll
beside the exe (same folder, wherever the two are kept), INJ-01 error
if missing. Exe: 28.7 MB → 0.34 MB. Gotcha that cost a rebuild:
CreateRemoteThread is gated behind the windows-sys Win32_Security
feature — it used to be unified in from the trainer crate's feature
list; the injector's own Cargo.toml now declares it.

## Pure ASCII policy (user requirement, permanent)
NO accents anywhere in the trainer's text. Three layers, all in place:
1. lang.rs/vehicles.rs literals mechanically folded (NFKD, accents -> base
   letters, ligatures split, symbols ★·→ kept) — redo this after editing
   translations: fold latin accents inside string literals only.
2. font.rs glyph() maps any accented letter to its base letter's glyph
   at render time (case-preserving) — catch-all for runtime strings
   (data files, typed renames). Unknown non-ASCII still falls back '?'.
3. font EXTRA stays at the original 14 chars — do NOT extend with accent
   glyphs: the 44-char experiment is what the user saw as black boxes.
Icons are keyed on item IDS (Icon::for_id in vector.rs, go.x stripped),
never on translated labels — Row.icon/RailEntry.icon carry them.

## Mass translation (cycle: full menu coverage)
lang.rs went from 77 to ~640 entries per language. Labels, page titles,
help texts AND choice-array values (weather, criminal status, guards,
ESP, density, palettes) all covered in fr + es. Key facts:
- Choice values translate at display time in model.rs right() — tr()
  wraps options[i]; the const arrays stay English in the source.
- Translations written ASCII-folded from the start (permanent rule).
- Generation pipeline in %TEMP% (tr_b1..b5.json + tr_gen.py/tr_fix.py):
  prefix keys resolved against exact extracted strings — regenerate
  tr_extract.json from tree.rs when the tree changes.
- DEDUP MUST BE PER-MACRO, never file-global: fr and es tables share
  the same keys legitimately — a global dedup wiped the es table once.
- ON/OFF toggle words stay universal (not translated, by design).
- Proper nouns/cognates (Nitro, Mods, Vice City...) intentionally fall
  back to English — identical in fr/es anyway.

## Pad backends: XInput + Windows.Gaming.Input (DualSense support)
- Settings > Pad input (first row, choice): "Xbox Controller" (XInput,
  default, unchanged legacy path) or "DualSens Controller"
  (Windows.Gaming.Input / WinRT). EXCLUSIVE per user decision — no fusion.
- Rationale: a DualSense over Bluetooth without Steam Input/DS4Windows is
  invisible to XInput (GitHub issue analysis was correct: only
  XInputGetState existed). WinRT sees Xbox pads AND DualSense/DS4/Switch Pro.
- Implementation: menu crate poll.rs `mod wgi` — lazy per-thread
  RoInitialize (MULTITHREADED; RPC_E_CHANGED_MODE accepted) on FIRST poll
  only while WinRT mode is selected; XInput users never touch WinRT.
  Gamepad::Gamepads() re-enumerated each poll (hotplug-safe, cheap COM
  call); all pads' buttons OR-ed; first pad's sticks normalized with
  XInput-equivalent deadzones (stick 0.24, trigger 0.1176) so feel is
  identical across backends. All failures read as "no pad" — never panic.
- Button mapping: WinRT GamepadButtons -> XINPUT_GAMEPAD_* bit values
  (input.rs untouched — it speaks one bitmask). Pure functions
  map_buttons/deadzone unit-tested (73/73 tests).
- State: knobs::pad_backend()/set_pad_backend() (AtomicU8, NOT in poll.rs
  because poll is cfg(windows)-gated and tree.rs needs it on all targets).
  Persisted as pad_input=0/1 in CptnTrainer-Setting.txt (save_current),
  loaded at boot in app.rs.
- Dependency: windows crate 0.61 (features Gaming_Input,
  Win32_System_WinRT, Foundation_Collections) added to CptnTrainer-menu —
  compile-time only, no runtime cost when inactive.
- UNVERIFIED in game: needs a real DualSense test — if buttons are dead in
  WinRT mode, check RoInitialize path first (log would need adding).
- ALSO FIXED same cycle: stuck-click bug — hook now remembers each press's
  swallow/pass decision per button (GESTURE_SWALLOW bitmask in hooks.rs)
  and forces the same fate on the release: dragging a foreign window over
  the game no longer strands its click-release.

## GitHub IO demo sync (regeneration workflow)
- The io demo (E:\GTA 6\Trainer Injector\GitHub IO) embeds the menu tree
  INLINE in index.html (`const PAGES =` block) — tree.js is only the
  intermediate artifact, never script-src'd.
- REGENERATE: `cargo run --release --example dump_tree` in CptnTrainer-menu
  (examples/dump_tree.rs serializes tree::pages() — always the live tree,
  catalogs included). Paste the output over BOTH tree.js and the inline
  PAGES block in index.html.
- Manual sync points in index.html when the trainer changes: isConfirm()
  list (must match tree.rs confirm()), DISABLED map, iconKind()/LUCIDE
  icons for new top-level categories (npc=users 11, favourites=star 12,
  fun=zap 13 added), F4 key handler (was stale F5 — fixed this cycle).
- Synced this cycle: 114 pages / 5992 items (NPC catalog, Fun, favourites,
  Pad input settings row, Overlay/Display renames). Verified in browser:
  all 3 layouts render, rail works, settings order correct.

## Open items / known limits
- Cycle 33+34 (deployed hash 888b0264be8c, 71/71, zero warnings) needs
  in-game confirmation: mouse unlocked from the game (3 layers above —
  check CptnTrainer.log for "patched no import" lines), Clear Area
  (ambient bits 18-21 fix), freecam hardening, picture size 50-300%,
  Big Head/Other Animals/dupe-label catalogue work. If freecam STILL
  crashes, the log lines just before the crash are the only way forward.
- Explosive/fire ammo: correct per all references; UNCONFIRMED in game.
- 56 trainer vehicle models have no picture anywhere (internal wreck/fragment
  variants absent from all showcase sites) — accepted gap.
- Loot ESP, garage persistence across restarts, configurable keybinds,
  translation help-text coverage: future implementation work.
- Object Spooner, wardrobe, inventory spawner, vehicle paints/mods, keyframe
  camera, telekinesis, mission replay, sky/wind: blocked on build-specific
  game data (see old backup for detail).
- Bodyguards dismiss/follow verified at source level (palmline-exact
  scriptthread sequence); in-game confirmation outstanding.
- Checkpoint skip, personal-vehicle tracker removal, startup presets: partial.

## Feature status snapshot (reconciled cycle 25, updated since)
DONE (verified at source, most in game): ESP people/vehicles, autopilot,
body-switch + restore, riot, killable toggle, vehicle engine/doors/lights,
auto-repair/clean (session), speedometer, weapons anywhere, fly/freecam,
fast run/super strength/proofs (session), teleport incl. vehicle/objective/
nuke, 10 position slots, global search, 6-star wanted, ped catalogues with
portraits+names, weapon icons, favorites system, translations EN/FR/ES,
settings persistence, bodyguard spawn/dismiss.
PARTIAL / UNVERIFIED IN GAME: checkpoint skip, personal vehicle, bodyguard
follow/vehicle-entry, explosive/fire ammo, named-spawn acceptance per-build,
cash/bank writes (caps WIP), remove-last-spawned fallback (retires below map).
TODO / BLOCKED: per-type damage proofs, vehicle randomizer, props spawning,
key rebinding, loot ESP, community translation packs, everything in the
blocked list above.

## Animal catalog resync + NPC/vehicle generic renaming + freecam fix (latest)

- **Animals resynced on the sixstarmods wiki (272 models)**: Birds 1 -> 73,
  Mammals 106 (new category, was 13 scattered in "Other Animals"), Reptiles 28
  (+1 legacy `a_c_alligator_01` kept), Fish 55, Amphibians 6, Crustaceans 3,
  Insects 1 (new category). "Other Animals" is gone — every model now sits in
  its real family. `ANIMAL_CATEGORIES` is 7 entries; NPC rows are numbered
  per category ("Bird 12", "Mammal 4").
- **Generic renaming (in progress, user decision)**: vehicles show as
  numbered rows per class page ("SUV 3", "Boat 7") — the GTA display names
  are gone from `vehicles.rs` entirely; classifiers now match on `model`
  only; trailer family grouping switched to model prefixes
  (`trailerboats`/`trailerbaggage`/`trailer`). NPC labels are numbered per
  category; `npc_display.inc` + `npc_label` are deleted. ESP vehicle names
  fall back to the technical model. Still TODO: weapons, spots/locations,
  help texts mentioning technical names, 'Vice City' purge.
- **Freecam crash fix**: the cutscene/fade transition guard ran AFTER
  `SET_CAM_ROT` was already written — exactly the write-during-transition
  the comment warned about. The check now precedes every camera write of
  the frame.
- **Wanted 6 stars / clear area / save points**: no definitive bug found in
  review; the runtime log lines (`wanted level X -> Y asked, now Z`,
  `clear area: N vehicles, N peds`) are the diagnostic — read
  `CptnTrainer.log` after a test pass. Save-position flow verified by code
  reading: slider picks the slot, Enter saves + the rename prompt opens
  right after (by design).

## OPEN ITEM — animal preview pictures
The 178 new animal models (Birds/Mammals/Reptiles/etc., wiki resync) have NO
preview pictures yet — keys would be `people.model_<murmur3 hex>` like every
NPC. Source: sixstarmods wiki animal pictures (same CDN style as vehicles:
probe `/animals/<model>.webp` and variants). Same treatment as NPC portraits
(NOT the 240px HD vehicle bake — match the portraits' original resolution,
per user: "comme les autres"). The packer scripts were in %TEMP% and must be
regenerated: parse previews.bin (CPV1 format documented above) into a dict,
add entries, rewrite wholesale; python murmur3 x64-128-low must match the
trainer's (see peds.rs).

## Verification pass (pre-test review, all items confirmed in code)
- **Save positions**: VERIFIED — Enter on the save slider writes the slot,
  then `rename_open` fires automatically ONLY when the save did not fail
  (model.rs ~line 756). The rename entry is a modal: typed keys go to it,
  Enter keeps (persisted to settings file), Back cancels. Position slots
  and character slots share the mechanism. F2 also renames any slot row.
- **Freecam**: FIXED — transition guard now precedes every camera write.
- **6 stars**: logic correct in review (cap raised before level write,
  re-asserted twice a second in the work tick, native + global write).
  Diagnostic in CptnTrainer.log: "wanted level X -> 6 asked, now Z".
- **Clear area**: full sweep logic re-read; pool iteration, owner guards
  and delete calls match palmline's structure. Diagnostic in log:
  "clear area: N vehicles, N peds deleted within R m" — N=0 means the
  +0xE8 ambient filter or pool RVAs are wrong for the build.
- **Animals**: wiki-resynced (272+1 legacy), Mammals/Insects categories,
  165 portraits packed (695 total entries, verified INSIDE the deployed
  DLL: CPV1 magic found, entry count 695, DLL now 39 MB).
- PEOPLE_MODEL_COUNT is now derived from ANIMAL_CATEGORIES.len() — the
  hardcoded +6 broke the page array when a family was added.

## Test-feedback round (all in the deployed DLL)
- **Slot rows fixed**: Enter on a saved teleport/character slot EXECUTES it
  now — the rename window only opens on the dedicated rename rows
  (`*slot_rename`) or F2. Bug: `renamable()` matched the slots themselves,
  so Enter renamed instead of teleporting.
- **Names fully restored** (user decision: masking is for the GitHub IO
  demo ONLY, never the trainer): 329 vehicle names reinserted from the io
  snapshot, npc_label/npc_display machinery restored, ESP uses v.name.
  Numbered generic labels are gone from the trainer.
- **Freecam**: scripted cameras die during the title's transitions — the
  cam handle is now dropped when a cutscene/fade starts and reborn at the
  gameplay camera after it, instead of writing a dead handle (the crash).
- **Wanted 6 stars**: decisive diagnostics in the log — "wanted cap:
  native found=…, global wrote 6, reads back …" tells whether the native
  is missing, the global RVA wrong, or the title itself clamps the level.
- **Clear area**: per-gate rejection counters in the log (flags / owner /
  can-delete) — a sweep deleting nothing now says which filter ate the
  entities. Awaiting test numbers for the ped path.
- **Animal pictures re-baked with correct pairing**: rows pair via the
  wiki's `data-pic="<exact model>"` attribute (NOT positional — the first
  bake mispaired). Full-size images, 240px wide.
- **Weapon icons normalized into the 240×120 box** the vehicles fill:
  width-fit alone blew tall icons (82×202!) to 500+ px tall in the menu.
  NOTE: sixstarmods weapon hashes are NOT the trainer's joaat domain — an
  HD re-bake by model name needs the grandtheft.gg pipeline (see cycle-32
  notes).

## Freecam activation crash — instrumented (awaiting one test)
Crash is instant on activation, even outside transitions — so the birth
path itself, not the teardown race. Step logging now brackets EVERY birth
call: "creating" / "create answered [r0..r3]" / "freezing" / "placing" /
"activating" / "scripted rendering on". The last line in CptnTrainer.log
before the crash names the killing native. STRONG SUSPECT: every entity of
the title is a TWO-slot reference, but the camera is treated as one slot
everywhere (CREATE_CAMERA masked to r[0] low32, SET_CAM_ACTIVE/DESTROY_CAM
take one slot) — if cameras are two-slot references too, every camera write
hits garbage. The raw create answer is now logged in full to check r[1].
Vector packing confirmed correct otherwise (xy slot + z low32 slot, same
as the working teleport).
