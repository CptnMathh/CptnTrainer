@echo off
rem Adds or removes the Windows Defender exclusions for CptnTrainer.
rem DLL injectors are false-positive flagged by antivirus software;
rem these exclusions are scoped to the injector process name and the
rem exact binary paths, nothing broader.
rem Must run as administrator: re-launches itself elevated if needed.
rem Keep this script in the same folder as CptnTrainer-Injector.exe:
rem the binary paths are taken from the script's own location.

setlocal
set "EXE=%~dp0CptnTrainer-Injector.exe"
set "DLL=%~dp0CptnTrainer.dll"
set "PROC=CptnTrainer-Injector.exe"

rem --- admin check: no net session access means not elevated ---
net session >nul 2>&1
if errorlevel 1 (
    echo Requesting administrator rights...
    powershell -NoProfile -Command "try { Start-Process '%~f0' -Verb RunAs -ErrorAction Stop } catch { exit 1 }"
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
echo.
echo Adding:
echo   process : %PROC%  (any location)
echo   file    : %EXE%
echo   file    : %DLL%
echo.
powershell -NoProfile -Command "Add-MpPreference -ExclusionProcess '%PROC%'; Add-MpPreference -ExclusionPath '%EXE%'; Add-MpPreference -ExclusionPath '%DLL%'"
if errorlevel 1 goto :fail

powershell -NoProfile -Command "$m = Get-MpPreference; if (($m.ExclusionProcess -contains '%PROC%') -and ($m.ExclusionPath -contains '%EXE%') -and ($m.ExclusionPath -contains '%DLL%')) { exit 0 } else { exit 1 }"
if errorlevel 1 goto :fail

echo Done: the injector is trusted wherever it sits, both binaries excluded.
echo.
pause
exit /b 0

:reverse
echo.
echo Removing every CptnTrainer exclusion...
echo.
powershell -NoProfile -Command "Remove-MpPreference -ExclusionProcess '%PROC%' -ErrorAction SilentlyContinue; Remove-MpPreference -ExclusionPath '%EXE%' -ErrorAction SilentlyContinue; Remove-MpPreference -ExclusionPath '%DLL%' -ErrorAction SilentlyContinue"
if errorlevel 1 goto :fail

powershell -NoProfile -Command "$m = Get-MpPreference; if (($m.ExclusionProcess -notcontains '%PROC%') -and ($m.ExclusionPath -notcontains '%EXE%') -and ($m.ExclusionPath -notcontains '%DLL%')) { exit 0 } else { exit 1 }"
if errorlevel 1 goto :fail

echo Done: Defender scans the binaries again, nothing is excluded anymore.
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
