@echo off
rem Build the trainer DLL and the injector from scratch every run, then
rem drop both binaries in E:\GTA 6\Trainer Injector under their release
rem names. Old binaries are deleted first so no stale copy survives.
rem Cargo skips unchanged crates, so every .rs timestamp is bumped first
rem (via PowerShell) to force a real recompile of the local crates;
rem third-party deps stay cached.
rem Paths are relative to this script's own folder.
setlocal
set "ROOT=%~dp0"
set "OUT=%ROOT%.."

echo === victory_trainer.dll ===
powershell -NoProfile -Command "Get-ChildItem -Recurse -Filter *.rs '%ROOT%Trainer src' | ForEach-Object { $_.LastWriteTime = Get-Date }"
pushd "%ROOT%Trainer src"
call cargo build --release
if errorlevel 1 goto :fail
popd

echo === trainer.exe ===
powershell -NoProfile -Command "Get-ChildItem -Recurse -Filter *.rs '%ROOT%DLL Injector' | ForEach-Object { $_.LastWriteTime = Get-Date }"
pushd "%ROOT%DLL Injector"
call cargo build --release
if errorlevel 1 goto :fail
popd

rem Remove previous binaries so only the fresh build remains.
del /q "%OUT%\CptnTrainer.dll" "%OUT%\CptnTrainer-Injector.exe" 2>nul

copy /y "%ROOT%Trainer src\target\release\victory_trainer.dll" "%OUT%\CptnTrainer.dll" >nul
if errorlevel 1 goto :fail
copy /y "%ROOT%DLL Injector\target\release\trainer.exe" "%OUT%\CptnTrainer-Injector.exe" >nul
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
