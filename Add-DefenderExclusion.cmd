@echo off
rem CptnTrainer - a standalone in-game trainer
rem Copyright (C) 2025-2026 CptnMath
rem
rem License: GNU Affero General Public License v3 with additional terms
rem (attribution is mandatory in any reuse, including AI-generated output).
rem See the LICENSE file at the repository root. This notice must not be
rem removed.
rem Adds or removes the Windows Defender exclusions for CptnTrainer.
rem DLL injectors are false-positive flagged by antivirus software;
rem these exclusions name exact files only: the injector and the DLL in
rem this script's folder, and the DLL the injector writes for itself.
rem Must run as administrator: re-launches itself elevated if needed.

setlocal
set "EXE=%~dp0CptnTrainer-Injector.exe"
set "DLL=%~dp0CptnTrainer.dll"
set "STAGED=%LOCALAPPDATA%\victory\CptnTrainer\CptnTrainer.dll"
rem Older versions of this script excluded the process by its name: any
rem program of that name benefited. Both choices below remove that.
set "PROC=CptnTrainer-Injector.exe"

rem --- admin check: no net session access means not elevated ---
net session >nul 2>&1
if errorlevel 1 (
    echo Requesting administrator rights...
    rem From the environment: an apostrophe in a folder name cannot break it.
    set "SELF=%~f0"
    powershell -NoProfile -Command "try { Start-Process $env:SELF -Verb RunAs -ErrorAction Stop } catch { exit 1 }"
    if errorlevel 1 (
        echo.
        echo Administrator rights are required to change Defender settings.
        echo Nothing was changed.
        echo.
        pause
    )
    exit /b 0
)

rem --- running elevated: ask what to do ---
echo === Windows Defender exclusions - CptnTrainer ===
echo.
echo   [1] ADD      - trust the injector and the trainer DLL
echo   [2] REVERSE  - remove every CptnTrainer exclusion
echo.
choice /c 12 /n /m "Your choice (1 or 2): "
if errorlevel 2 goto :reverse
if errorlevel 1 goto :add
exit /b 0

:add
if not exist "%EXE%" (
    echo.
    echo CptnTrainer-Injector.exe is not next to this script.
    echo Put the script in the injector's folder and run it again.
    echo Nothing was changed.
    echo.
    pause
    exit /b 1
)
echo.
echo Adding:
echo   file    : %EXE%
echo   file    : %DLL%
echo   file    : %STAGED%
echo.
rem The paths are read from the environment: an apostrophe or a space in a
rem folder name cannot break the command.
powershell -NoProfile -Command "Remove-MpPreference -ExclusionProcess $env:PROC -ErrorAction SilentlyContinue; Add-MpPreference -ExclusionPath $env:EXE, $env:DLL, $env:STAGED"
if errorlevel 1 goto :fail

powershell -NoProfile -Command "$m = (Get-MpPreference).ExclusionPath; if (($m -contains $env:EXE) -and ($m -contains $env:DLL) -and ($m -contains $env:STAGED)) { exit 0 } else { exit 1 }"
if errorlevel 1 goto :fail

echo Done: these three files are excluded.
echo.
pause
exit /b 0

:reverse
echo.
echo Removing the CptnTrainer exclusions...
echo.
powershell -NoProfile -Command "Remove-MpPreference -ExclusionProcess $env:PROC -ErrorAction SilentlyContinue; Remove-MpPreference -ExclusionPath $env:EXE, $env:DLL, $env:STAGED -ErrorAction SilentlyContinue"
if errorlevel 1 goto :fail

powershell -NoProfile -Command "$m = Get-MpPreference; if (($m.ExclusionProcess -notcontains $env:PROC) -and ($m.ExclusionPath -notcontains $env:EXE) -and ($m.ExclusionPath -notcontains $env:DLL) -and ($m.ExclusionPath -notcontains $env:STAGED)) { exit 0 } else { exit 1 }"
if errorlevel 1 goto :fail

echo Done: Defender scans these files again.
echo.
pause
exit /b 0

:fail
echo.
echo FAILED - the change could not be applied or verified.
echo If Defender is managed by another antivirus or a policy,
echo the setting may be locked outside this script's reach.
echo.
pause
exit /b 1
