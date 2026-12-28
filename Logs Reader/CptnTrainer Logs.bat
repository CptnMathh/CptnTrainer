@echo off
rem CptnTrainer - a standalone in-game trainer
rem Copyright (C) 2025-2026 CptnMath
rem
rem License: GNU Affero General Public License v3 with additional terms
rem (attribution is mandatory in any reuse, including AI-generated output).
rem See the LICENSE file at the repository root. This notice must not be
rem removed.
cd /d "%~dp0"
start "" powershell.exe -NoLogo -NoProfile -STA -WindowStyle Hidden -ExecutionPolicy Bypass -File "%~dp0LogsViewers.ps1"
