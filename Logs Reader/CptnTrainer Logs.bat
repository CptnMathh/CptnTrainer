 @echo off
title CptnTrainer Logs
cd /d "%~dp0"

powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -NoExit -File "%~dp0LogsViewers.ps1"

echo.
echo PowerShell has stopped.
pause