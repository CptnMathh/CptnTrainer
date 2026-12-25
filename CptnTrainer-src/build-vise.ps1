# Builds VISE (https://github.com/letilav0/VISE, MIT) from a pinned commit into
# vise-runtime\, which the injector then embeds. Run it before building the
# injector. Needs git, CMake 3.24+ and the Visual Studio C++ tools.
$ErrorActionPreference = "Stop"

$commit = "4b2b328f643cef26f99608af294ede5f7b8d7211"
$work = Join-Path $PSScriptRoot "target-vise"
$source = Join-Path $work "src"
$build = Join-Path $work "build"
$out = Join-Path $PSScriptRoot "vise-runtime"

# Nothing to do when this same script already produced vise-runtime.
$stamp = Join-Path $work "built.txt"
$version = (Get-FileHash $PSCommandPath).Hash
if ((Test-Path "$out/vise_core.dll") -and (Test-Path $stamp) -and ((Get-Content $stamp) -eq $version)) {
    Write-Host "VISE is already built (delete $work to rebuild)"
    exit 0
}

# Visual Studio ships CMake without putting it on PATH.
$cmake = (Get-Command cmake -ErrorAction SilentlyContinue).Source
if (-not $cmake) {
    $vswhere = "${env:ProgramFiles(x86)}/Microsoft Visual Studio/Installer/vswhere.exe"
    if (Test-Path $vswhere) {
        $cmake = & $vswhere -latest -products * -find "Common7/IDE/CommonExtensions/Microsoft/CMake/CMake/bin/cmake.exe" |
            Select-Object -First 1
    }
}
if (-not $cmake) { throw "CMake not found: add 'C++ CMake tools' in the Visual Studio Installer" }

function Invoke-Tool {
    & $args[0] @($args | Select-Object -Skip 1)
    if ($LASTEXITCODE -ne 0) { throw "$($args[0]) failed ($LASTEXITCODE)" }
}

if (-not (Test-Path (Join-Path $source ".git"))) {
    New-Item -ItemType Directory -Force $source | Out-Null
    Invoke-Tool git -C $source init -q
    Invoke-Tool git -C $source remote add origin https://github.com/letilav0/VISE.git
}
Invoke-Tool git -C $source fetch -q --depth 1 origin $commit
Invoke-Tool git -C $source checkout -q --force $commit

# CptnTrainer adds no network call: VISE's release check is off by default too,
# not only in vise.ini.
$header = Join-Path $source "core/include/vise/core_config.hpp"
$text = [IO.File]::ReadAllText($header)
if (-not $text.Contains("bool update_reminder = true;")) { throw "update_reminder: line not found" }
[IO.File]::WriteAllText($header, $text.Replace("bool update_reminder = true;", "bool update_reminder = false;"))

# This build of VISE only starts inside a game where CptnTrainer runs: the
# trainer holds a mutex named after the game process.
$core = Join-Path $source "core/src/core_dll.cpp"
$text = [IO.File]::ReadAllText($core)
$entry = [regex]'int bootstrap\(const wchar_t\* root_dir\)\s*\{'
if ($entry.Matches($text).Count -ne 1) { throw "bootstrap: entry point not found" }
$guard = @'

        {
            const std::wstring trainer =
                L"Local\\CptnTrainer-running-" + std::to_wstring(GetCurrentProcessId());
            const HANDLE held = OpenMutexW(SYNCHRONIZE, FALSE, trainer.c_str());
            if (held == nullptr)
                return 0;
            CloseHandle(held);
        }
'@
[IO.File]::WriteAllText($core, $entry.Replace($text, { param($m) $m.Value + $guard }))

Invoke-Tool $cmake -S $source -B $build -A x64 -DVISE_BUILD_ADAPTERS=ON -DVISE_BUILD_PLUGINS=ON `
    -DVISE_BUILD_LUAU_PLUGIN=ON -DVISE_BUILD_MENU_PLUGIN=OFF -DVISE_BUILD_MNK_PLUGIN=OFF
Invoke-Tool $cmake --build $build --config Release --parallel --target `
    vise_core_dll vise_compat_vicehook vise_luau_plugin vise_vfs_asi vise_textures_asi

if (Test-Path $out) { Remove-Item -Recurse -Force $out }
New-Item -ItemType Directory -Force "$out/plugins", "$out/profiles", "$out/scripts/lib", "$out/licenses" | Out-Null

function Copy-Built($name, $destination) {
    $file = Get-ChildItem -Path $build -Recurse -Filter $name | Select-Object -First 1
    if (-not $file) { throw "$name was not built" }
    Copy-Item $file.FullName $destination
}
Copy-Built "vise_core.dll" $out
Copy-Built "ViceHook.dll" $out
foreach ($name in "vise-luau.asi", "vise-vfs.asi", "vise-textures.asi") { Copy-Built $name "$out/plugins" }

Copy-Item "$source/profiles/1.0.2.1.json", "$source/profiles/natives.1.0.2.1.json" "$out/profiles"
Copy-Item "$source/scripts/lib/*" "$out/scripts/lib" -Recurse

Copy-Item "$source/LICENSE" "$out/licenses/VISE.txt"
Copy-Item "$source/docs/licenses/*" "$out/licenses"
foreach ($name in "luau", "imgui") {
    $license = Get-ChildItem -Path "$build/_deps/vise_$name-src" -Filter "LICENSE*" | Select-Object -First 1
    if (-not $license) { throw "$name license not found" }
    Copy-Item $license.FullName "$out/licenses/$name.txt"
}

@"
[vise]
enable_overlay = true
update_reminder = false

[luau]
game_tick = frame
max_scripts = 64
"@ | Set-Content -Encoding ascii "$out/vise.ini"

Set-Content $stamp $version
Write-Host "VISE is in $out"
