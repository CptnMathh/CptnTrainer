rem CptnTrainer - a standalone in-game trainer
rem Copyright (C) 2025-2026 CptnMath
rem
rem License: GNU Affero General Public License v3 with additional terms
rem (attribution is mandatory in any reuse, including AI-generated output).
rem See the LICENSE file at the repository root. This notice must not be
rem removed.

@echo off
rem Build the trainer DLL and the injector from scratch every run, then
rem drop both binaries beside this script's parent folder under their
rem release names. Old binaries are deleted first so no stale copy
rem survives. Cargo skips unchanged crates, so every .rs timestamp is
rem bumped first (via PowerShell) to force a real recompile of the
rem local crates; third-party deps stay cached.
rem Paths are relative to this script's own folder.
setlocal
set "ROOT=%~dp0"
set "OUT=%ROOT%.."

echo === CptnTrainer.dll ===
powershell -NoProfile -Command "Get-ChildItem -Recurse -Filter *.rs '%ROOT%Trainer src' | ForEach-Object { $_.LastWriteTime = Get-Date }"
pushd "%ROOT%Trainer src"
call cargo build --release
if errorlevel 1 goto :fail
popd

echo === CptnTrainer-Injector.exe ===
powershell -NoProfile -Command "Get-ChildItem -Recurse -Filter *.rs '%ROOT%DLL Injector' | ForEach-Object { $_.LastWriteTime = Get-Date }"
pushd "%ROOT%DLL Injector"
call cargo build --release
if errorlevel 1 goto :fail
popd

rem Remove previous binaries so only the fresh build remains.
del /q "%OUT%\CptnTrainer.dll" "%OUT%\CptnTrainer-Injector.exe" 2>nul

copy /y "%ROOT%Trainer src\target\release\CptnTrainer.dll" "%OUT%\CptnTrainer.dll" >nul
if errorlevel 1 goto :fail
copy /y "%ROOT%DLL Injector\target\release\CptnTrainer-Injector.exe" "%OUT%\CptnTrainer-Injector.exe" >nul
if errorlevel 1 goto :fail

echo.
echo Done: CptnTrainer-Injector.exe + CptnTrainer.dll -^> %OUT%
pause
exit /b 0

:fail
echo.
echo BUILD FAILED
pause
exit /b 1
