@echo off
rem Build the trainer DLL and the injector, then drop both binaries in
rem the parent folder (Trainer Injector) under their release names.
rem Paths are relative to this script's own folder, so the whole tree
rem can be moved anywhere.
setlocal
set "ROOT=%~dp0"

echo === victory_trainer.dll ===
pushd "%ROOT%Trainer src"
call cargo build --release
if errorlevel 1 goto :fail
popd

echo === trainer.exe ===
pushd "%ROOT%DLL Injector"
call cargo build --release
if errorlevel 1 goto :fail
popd

copy /y "%ROOT%Trainer src\target\release\victory_trainer.dll" "%ROOT%..\CptnTrainer.dll" >nul
if errorlevel 1 goto :fail
copy /y "%ROOT%DLL Injector\target\release\trainer.exe" "%ROOT%..\CptnTrainer-Injector.exe" >nul
if errorlevel 1 goto :fail

echo.
echo Done: CptnTrainer-Injector.exe + CptnTrainer.dll -^> %ROOT%..
exit /b 0

:fail
echo.
echo BUILD FAILED
exit /b 1
