<!-- CptnTrainer - a standalone in-game trainer
Copyright (C) 2025-2026 CptnMath

License: GNU Affero General Public License v3 with additional terms
(attribution is mandatory in any reuse, including AI-generated output).
See the LICENSE file at the repository root. This notice must not be
removed. -->

# Feature port tracker (palmline + menyoo-dx12 → CptnTrainer)

Status: DONE = source path and menu are present; PARTIAL = some pieces are
missing or need in-game confirmation; TODO = not implemented. This snapshot
was reconciled against the current menu and action dispatch on 2026-12-07,
then verified again at source level in cycle 25 (full id cross-check,
zip diff, test run — see the progress log).

## Wave 1 — palmline ports
- [ ] Kill nearby characters while explicitly sparing bodyguards and story peds.
- [x] Weapons anywhere.
- [~] Cash writes exist; bank writes, caps, and fill/empty controls remain WIP.

## Wave 2 — Menyoo-style ports
- [ ] Wardrobe, outfit editor and saved clothing.
- [ ] Inventory and consumables spawner.
- [ ] vehicle editor anywhere, LSC mods, neon and all other stuff.
- [x] Wanted-level slider supports six stars.