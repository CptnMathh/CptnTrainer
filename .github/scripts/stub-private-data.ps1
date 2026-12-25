# Empty stand-ins for the private game data (see .gitignore), so that a fresh
# clone type-checks and links. Existing files are never overwritten.
$menu = "CptnTrainer-src/Trainer src/CptnTrainer-menu"

function New-Stub($path, $content = "") {
    if (Test-Path -LiteralPath $path) { return }
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $path) | Out-Null
    Set-Content -LiteralPath $path -Value $content -NoNewline
}

New-Stub "$menu/src/npc_display.inc" "pub(super) const NPC_DISPLAY: &[(&str, &str)] = &[];"
foreach ($file in "src/data/peds.txt", "src/previews.bin", "discord-app.id",
    "data/card.txt", "data/wand.txt", "data/uniquevehicle.txt",
    "data/easyvicecityshop.txt", "data/eastereggs.txt") {
    New-Stub "$menu/$file"
}
