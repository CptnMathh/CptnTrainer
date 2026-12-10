# ============================================================
# CptnTrainer Logs Viewer
# PowerShell 5.1+  (lancer dans powershell.exe ou Windows Terminal,
# pas dans l'ISE)
#
# Filtres : TOUT / MENU / CHEATS / HUD / INJECTION
# Controles :
#   Molette souris   : Scroll (3 lignes par cran)
#   Gauche / Droite  : Changer de filtre   (ou touches 1-5)
#   Haut / Bas       : Scroll ligne par ligne
#   PageUp / PageDown: Scroll par page
#   Home / End       : Premier log / Dernier log (mode LIVE)
#   C                : Vider les logs
#   Q / Echap        : Quitter
# ============================================================

# ---------------- CONFIGURATION ----------------

$script:LogPath     = "C:\Users\kinde\AppData\Local\victory\CptnTrainer\CptnTrainer.log"
$script:RefreshRate = 120      # ms entre deux lectures du fichier
$script:WheelLines  = 3        # lignes par cran de molette

$script:Filters = @("TOUT", "MENU", "CHEATS", "HUD", "INJECTION")

# ---------------- API CONSOLE (souris + clavier) ----------------

if (-not ('ConIn' -as [type])) {
    Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

public static class ConIn
{
    [StructLayout(LayoutKind.Sequential)]
    public struct KEY_EVENT_RECORD
    {
        public int bKeyDown;
        public ushort wRepeatCount;
        public ushort wVirtualKeyCode;
        public ushort wVirtualScanCode;
        public ushort UnicodeChar;
        public uint dwControlKeyState;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct MOUSE_EVENT_RECORD
    {
        public short X;
        public short Y;
        public uint dwButtonState;
        public uint dwControlKeyState;
        public uint dwEventFlags;
    }

    [StructLayout(LayoutKind.Explicit)]
    public struct INPUT_RECORD
    {
        [FieldOffset(0)] public ushort EventType;
        [FieldOffset(4)] public KEY_EVENT_RECORD KeyEvent;
        [FieldOffset(4)] public MOUSE_EVENT_RECORD MouseEvent;
    }

    [DllImport("kernel32.dll", SetLastError = true)]
    static extern IntPtr GetStdHandle(int nStdHandle);

    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool GetConsoleMode(IntPtr h, out uint mode);

    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool SetConsoleMode(IntPtr h, uint mode);

    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool GetNumberOfConsoleInputEvents(IntPtr h, out uint count);

    [DllImport("kernel32.dll", SetLastError = true, EntryPoint = "ReadConsoleInputW")]
    static extern bool ReadConsoleInput(IntPtr h, [Out] INPUT_RECORD[] buffer, uint length, out uint read);

    static uint originalMode = 0;
    static bool saved = false;

    public static bool Enable()
    {
        IntPtr h = GetStdHandle(-10);
        uint m;
        if (!GetConsoleMode(h, out m)) return false;
        originalMode = m;
        saved = true;
        // + PROCESSED_INPUT(0x01) + MOUSE_INPUT(0x10) + EXTENDED_FLAGS(0x80)
        // - QUICK_EDIT(0x40) - VIRTUAL_TERMINAL_INPUT(0x200)
        uint n = (m | 0x01 | 0x10 | 0x80) & ~(0x40u | 0x200u);
        return SetConsoleMode(h, n);
    }

    public static void Restore()
    {
        if (!saved) return;
        IntPtr h = GetStdHandle(-10);
        SetConsoleMode(h, originalMode);
    }

    // Retourne une liste de { type, virtualKey, keyDown, wheelDelta }
    // type : 1 = clavier, 2 = molette, 3 = redimensionnement
    public static List<int[]> ReadEvents()
    {
        List<int[]> result = new List<int[]>();
        IntPtr h = GetStdHandle(-10);
        uint count;

        if (!GetNumberOfConsoleInputEvents(h, out count) || count == 0)
            return result;

        if (count > 256) count = 256;

        INPUT_RECORD[] buf = new INPUT_RECORD[count];
        uint read;

        if (!ReadConsoleInput(h, buf, count, out read))
            return result;

        for (uint i = 0; i < read; i++)
        {
            ushort t = buf[i].EventType;

            if (t == 1)
            {
                result.Add(new int[] {
                    1,
                    buf[i].KeyEvent.wVirtualKeyCode,
                    buf[i].KeyEvent.bKeyDown != 0 ? 1 : 0,
                    0 });
            }
            else if (t == 2)
            {
                if ((buf[i].MouseEvent.dwEventFlags & 0x4) != 0)
                {
                    short delta = (short)(buf[i].MouseEvent.dwButtonState >> 16);
                    result.Add(new int[] { 2, 0, 0, (int)delta });
                }
            }
            else if (t == 4)
            {
                result.Add(new int[] { 3, 0, 0, 0 });
            }
        }

        return result;
    }
}
"@
}

# ---------------- ETAT ----------------

$script:LogEntries = [System.Collections.Generic.List[object]]::new()
$script:Filtered   = [System.Collections.Generic.List[object]]::new()

$script:CurrentFilterIndex = 0
$script:ScrollPosition = 0
$script:AutoFollow = $true
$script:Running = $true

$script:PendingText = ""
$script:LastFileLength = [long]0

$script:FileStream = $null
$script:StreamReader = $null

$script:StatusMessage = "Initialisation..."
$script:LastW = 0
$script:LastH = 0

# ---------------- COULEURS ----------------

$script:CategoryColors = @{
    "MENU"      = [ConsoleColor]::Cyan
    "CHEATS"    = [ConsoleColor]::Green
    "HUD"       = [ConsoleColor]::Magenta
    "INJECTION" = [ConsoleColor]::Yellow
    "OTHER"     = [ConsoleColor]::Gray
}

# ---------------- DETECTION DES CATEGORIES ----------------
# (?<![A-Za-z0-9]) ... (?![A-Za-z0-9]) : "_" et "[" "]" sont des separateurs,
# donc MENU_OPEN, [HUD], HUD:draw sont bien reconnus.

function Get-LogCategory {
    param([string]$Text)

    $b = '(?<![A-Za-z0-9])'
    $a = '(?![A-Za-z0-9])'

    if ($Text -match "(?i)$b(INJECTION|INJECTOR|INJECT|DLL|HOOK)$a") { return "INJECTION" }
    if ($Text -match "(?i)$b(CHEATS?|GODMODE|TELEPORT|SPAWN|TRAINER)$a") { return "CHEATS" }
    if ($Text -match "(?i)$b(HUD|OVERLAY|ESP|RADAR|DISPLAY)$a") { return "HUD" }
    if ($Text -match "(?i)$b(MENU|BUTTON|WINDOW|TAB|INTERFACE|UI)$a") { return "MENU" }

    return "OTHER"
}

function Test-LogError {
    param([string]$Text)
    return ($Text -match '(?i)(?<![A-Za-z0-9])(ERROR|EXCEPTION|FATAL|FAILED|FAILURE)(?![A-Za-z0-9])')
}

# ---------------- GESTION DES LOGS ----------------

function Test-EntryMatchesFilter {
    param($Entry)
    $filter = $script:Filters[$script:CurrentFilterIndex]
    return ($filter -eq "TOUT" -or $Entry.Category -eq $filter)
}

function Rebuild-Filtered {
    $script:Filtered.Clear()
    $filter = $script:Filters[$script:CurrentFilterIndex]

    if ($filter -eq "TOUT") {
        $script:Filtered.AddRange($script:LogEntries)
        return
    }

    foreach ($entry in $script:LogEntries) {
        if ($entry.Category -eq $filter) {
            [void]$script:Filtered.Add($entry)
        }
    }
}

function Add-LogLine {
    param([string]$Text)

    if ($null -eq $Text) { return }

    $entry = [PSCustomObject]@{
        Text     = $Text
        Category = (Get-LogCategory -Text $Text)
        IsError  = (Test-LogError -Text $Text)
    }

    [void]$script:LogEntries.Add($entry)

    if (Test-EntryMatchesFilter -Entry $entry) {
        [void]$script:Filtered.Add($entry)
    }
}

function Feed-LogData {
    param([string]$Text)

    if ([string]::IsNullOrEmpty($Text)) { return }

    $Text = $Text.Replace("`0", "")
    $combined = $script:PendingText + $Text
    $parts = $combined -split "`n"

    for ($i = 0; $i -lt ($parts.Length - 1); $i++) {
        Add-LogLine -Text ($parts[$i].TrimEnd("`r").Replace("`t", "    "))
    }

    $script:PendingText = $parts[$parts.Length - 1]
}

function Close-LogFile {
    if ($null -ne $script:StreamReader) {
        try { $script:StreamReader.Dispose() } catch {}
        $script:StreamReader = $null
    }
    if ($null -ne $script:FileStream) {
        try { $script:FileStream.Dispose() } catch {}
        $script:FileStream = $null
    }
}

function Reset-LogData {
    $script:LogEntries.Clear()
    $script:Filtered.Clear()
    $script:PendingText = ""
    $script:ScrollPosition = 0
    $script:AutoFollow = $true
}

function Open-LogFile {
    Close-LogFile

    if (-not (Test-Path -LiteralPath $script:LogPath)) {
        throw "Fichier de logs introuvable : $($script:LogPath)"
    }

    $script:FileStream = [System.IO.File]::Open(
        $script:LogPath,
        [System.IO.FileMode]::Open,
        [System.IO.FileAccess]::Read,
        ([System.IO.FileShare]::ReadWrite -bor [System.IO.FileShare]::Delete)
    )

    $script:StreamReader = [System.IO.StreamReader]::new(
        $script:FileStream,
        [System.Text.Encoding]::UTF8,
        $true,
        4096,
        $true
    )

    # Charge TOUT le fichier depuis le debut (anciens logs inclus)
    $initialData = $script:StreamReader.ReadToEnd()
    Feed-LogData -Text $initialData

    $script:LastFileLength = $script:FileStream.Length
    $script:StatusMessage = "Fichier charge : $($script:LogEntries.Count) lignes."
}

# Retourne $true si l'affichage doit etre rafraichi
function Read-NewLogData {
    if ($null -eq $script:FileStream) { return $false }

    $currentLength = $script:FileStream.Length

    # Fichier tronque / vide par le jeu : on recharge
    if ($currentLength -lt $script:LastFileLength) {
        Reset-LogData
        Open-LogFile
        return $true
    }

    if ($currentLength -eq $script:LastFileLength) { return $false }

    $newData = $script:StreamReader.ReadToEnd()
    $script:LastFileLength = $currentLength

    if ([string]::IsNullOrEmpty($newData)) { return $false }

    Feed-LogData -Text $newData
    return $true
}

function Clear-LogFile {
    try {
        Close-LogFile

        $fs = [System.IO.File]::Open(
            $script:LogPath,
            [System.IO.FileMode]::Open,
            [System.IO.FileAccess]::Write,
            ([System.IO.FileShare]::ReadWrite -bor [System.IO.FileShare]::Delete)
        )
        try { $fs.SetLength(0) } finally { $fs.Dispose() }

        Reset-LogData
        Open-LogFile
        $script:StatusMessage = "Logs vides."
    }
    catch {
        $script:StatusMessage = "Erreur lors du nettoyage : $($_.Exception.Message)"
        try { Open-LogFile } catch {}
    }
}

# ---------------- FILTRES ----------------

function Set-Filter {
    param([int]$Index)

    if ($Index -lt 0) { $Index = $script:Filters.Length - 1 }
    if ($Index -ge $script:Filters.Length) { $Index = 0 }

    $script:CurrentFilterIndex = $Index
    Rebuild-Filtered

    $script:ScrollPosition = 0
    $script:AutoFollow = $true
}

# ---------------- SCROLL ----------------

function Get-VisibleLines {
    return [Math]::Max(1, [Console]::WindowHeight - 6)
}

function Get-MaxScroll {
    return [Math]::Max(0, $script:Filtered.Count - (Get-VisibleLines))
}

function Scroll-By {
    param([int]$Delta)

    $max = Get-MaxScroll

    # Si on etait en mode LIVE, on part de la position du bas
    if ($script:AutoFollow) { $script:ScrollPosition = $max }

    $pos = $script:ScrollPosition + $Delta
    $pos = [Math]::Max(0, [Math]::Min($max, $pos))

    $script:ScrollPosition = $pos
    $script:AutoFollow = ($pos -ge $max)
}

# ---------------- RENDU ----------------

function Write-Row {
    param(
        [int]$Row,
        [string]$Text,
        [ConsoleColor]$Color,
        [int]$Width
    )

    if ($null -eq $Text) { $Text = "" }

    if ($Text.Length -gt $Width) {
        $Text = $Text.Substring(0, $Width)
    }

    try {
        [Console]::SetCursorPosition(0, [Console]::WindowTop + $Row)
    } catch { return }

    [Console]::ForegroundColor = $Color
    [Console]::Write($Text.PadRight($Width))
}

function Render-Screen {
    $width  = [Math]::Max(1, [Console]::WindowWidth - 1)
    $height = [Console]::WindowHeight

    if ($width -ne $script:LastW -or $height -ne $script:LastH) {
        [Console]::Clear()
        $script:LastW = $width
        $script:LastH = $height
    }

    $visible = Get-VisibleLines
    $count   = $script:Filtered.Count
    $max     = Get-MaxScroll

    if ($script:AutoFollow) { $script:ScrollPosition = $max }
    $script:ScrollPosition = [Math]::Max(0, [Math]::Min($script:ScrollPosition, $max))

    $row = 0

    Write-Row $row " CptnTrainer - LIVE LOG VIEWER" ([ConsoleColor]::White) $width; $row++
    Write-Row $row " File: $($script:LogPath)" ([ConsoleColor]::DarkGray) $width; $row++

    $filterLine = " Filter: "
    for ($i = 0; $i -lt $script:Filters.Length; $i++) {
        $name = $script:Filters[$i]
        if ($i -eq $script:CurrentFilterIndex) { $filterLine += "[$name]  " }
        else { $filterLine += "$name  " }
    }
    Write-Row $row $filterLine ([ConsoleColor]::Yellow) $width; $row++

    $start = $script:ScrollPosition
    $end   = [Math]::Min($count, $start + $visible)

    for ($i = $start; $i -lt $end; $i++) {
        $entry = $script:Filtered[$i]

        $color = [ConsoleColor]::Gray
        if ($entry.IsError) { $color = [ConsoleColor]::Red }
        elseif ($script:CategoryColors.ContainsKey($entry.Category)) {
            $color = $script:CategoryColors[$entry.Category]
        }

        Write-Row $row $entry.Text $color $width
        $row++
    }

    while ($row -lt (3 + $visible)) {
        Write-Row $row "" ([ConsoleColor]::Gray) $width
        $row++
    }

    # Pied de page
    if ($count -eq 0) { $range = "0/0" }
    else { $range = "$($start + 1)-$end / $count" }

    $mode = if ($script:AutoFollow) { "LIVE" } else { "PAUSE" }
    $footer = " Lignes: $range | Total: $($script:LogEntries.Count) | $mode"

    Write-Row $row $footer ([ConsoleColor]::DarkGray) $width; $row++
    Write-Row $row " Molette/Haut/Bas: Scroll | PgUp/PgDn | Home/End | Gauche/Droite ou 1-5: Filtre | C: Vider | Q: Quitter" ([ConsoleColor]::DarkGray) $width; $row++
    Write-Row $row " $($script:StatusMessage)" ([ConsoleColor]::DarkCyan) $width
}

# ---------------- ENTREES (clavier + souris) ----------------

# Retourne $true si quelque chose a change
function Process-Input {
    $events = [ConIn]::ReadEvents()
    if ($events.Count -eq 0) { return $false }

    $changed = $false

    foreach ($ev in $events) {
        $type = $ev[0]

        if ($type -eq 3) { $changed = $true; continue }

        # Molette : delta > 0 = vers le haut
        if ($type -eq 2) {
            $notches = [int][Math]::Round($ev[3] / 120.0)
            if ($notches -eq 0) { $notches = [Math]::Sign($ev[3]) }
            Scroll-By (-$notches * $script:WheelLines)
            $changed = $true
            continue
        }

        # Clavier (appui uniquement)
        if ($type -eq 1 -and $ev[2] -eq 1) {
            $page = Get-VisibleLines

            switch ($ev[1]) {
                0x25 { Set-Filter ($script:CurrentFilterIndex - 1); $changed = $true }   # Gauche
                0x27 { Set-Filter ($script:CurrentFilterIndex + 1); $changed = $true }   # Droite
                0x26 { Scroll-By -1; $changed = $true }                                  # Haut
                0x28 { Scroll-By 1; $changed = $true }                                   # Bas
                0x21 { Scroll-By (-$page); $changed = $true }                            # PageUp
                0x22 { Scroll-By $page; $changed = $true }                               # PageDown
                0x24 { $script:ScrollPosition = 0; $script:AutoFollow = $false; $changed = $true }   # Home
                0x23 { $script:ScrollPosition = Get-MaxScroll; $script:AutoFollow = $true; $changed = $true }  # End
                0x43 { Clear-LogFile; $changed = $true }                                 # C
                0x51 { $script:Running = $false }                                        # Q
                0x1B { $script:Running = $false }                                        # Echap
                default {
                    # Touches 1-5 (0x31-0x35) et pave numerique 1-5 (0x61-0x65)
                    $idx = -1
                    if ($ev[1] -ge 0x31 -and $ev[1] -le 0x35) { $idx = $ev[1] - 0x31 }
                    elseif ($ev[1] -ge 0x61 -and $ev[1] -le 0x65) { $idx = $ev[1] - 0x61 }

                    if ($idx -ge 0 -and $idx -lt $script:Filters.Length) {
                        Set-Filter $idx
                        $changed = $true
                    }
                }
            }
        }
    }

    return $changed
}

# ---------------- MAIN ----------------

$mouseEnabled = $false

try {
    [Console]::CursorVisible = $false

    if (-not (Test-Path -LiteralPath $script:LogPath)) {
        throw "Le fichier de logs n'existe pas : $($script:LogPath)"
    }

    $mouseEnabled = [ConIn]::Enable()
    if (-not $mouseEnabled) {
        $script:StatusMessage = "Souris indisponible dans ce terminal (clavier uniquement)."
    }

    Open-LogFile
    [Console]::Clear()

    $dirty = $true
    $lastRead = [Environment]::TickCount

    while ($script:Running) {

        if (Process-Input) { $dirty = $true }

        if (-not $script:Running) { break }

        $now = [Environment]::TickCount
        if (($now - $lastRead) -ge $script:RefreshRate) {
            if (Read-NewLogData) { $dirty = $true }
            $lastRead = $now
        }

        if ([Console]::WindowWidth -ne ($script:LastW + 1) -or [Console]::WindowHeight -ne $script:LastH) {
            $dirty = $true
        }

        if ($dirty) {
            Render-Screen
            $dirty = $false
        }

        Start-Sleep -Milliseconds 15
    }
}
catch {
    [Console]::ResetColor()
    [Console]::Clear()
    [Console]::ForegroundColor = [ConsoleColor]::Red

    Write-Host ""
    Write-Host " CptnTrainer Logs - FATAL ERROR"
    Write-Host ""
    Write-Host $_.Exception.Message
    Write-Host ""
    Write-Host $_.ScriptStackTrace
    Write-Host ""
    Read-Host "Press Enter to close"
}
finally {
    Close-LogFile
    if ($mouseEnabled) { [ConIn]::Restore() }
    [Console]::ResetColor()
    [Console]::CursorVisible = $true
    [Console]::Clear()
}