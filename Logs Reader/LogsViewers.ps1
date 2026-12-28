# CptnTrainer - a standalone in-game trainer
# Copyright (C) 2025-2026 CptnMath
#
# License: GNU Affero General Public License v3 with additional terms
# (attribution is mandatory in any reuse, including AI-generated output).
# See the LICENSE file at the repository root. This notice must not be
# removed.

# ============================================================
# CptnTrainer Logs Viewer
# Windows PowerShell 5.1+ (WinForms window).
#
#   Filters: ALL / MENU / CHEATS / HUD / INJECTION / MODS / OTHERS
#   Select with the mouse, Ctrl+C copies, Ctrl+A selects all.
#   In the log: keys 1-7 or Left/Right pick one filter, Home/End and
#   PageUp/PageDown scroll, C empties the file (asks first), Q quits.
#   Ctrl+Shift+C copies every filtered line.
#   Ctrl+F search, Esc clears it, F5 reloads the file.
#
# Options: -LogPath <file>  -Lang en|fr|es|tr|zh|zht
# -NoGui only loads the functions (for tests).
# ============================================================
param(
    [string]$LogPath,
    [string]$Lang,
    [switch]$NoGui
)

# ---------------- TEXTS ----------------
# One row per text: en, fr, es, tr, zh, zht
$script:Languages = @('en', 'fr', 'es', 'tr', 'zh', 'zht')
$script:Texts = @{
    title      = @('CptnTrainer - Logs', 'CptnTrainer - Logs', 'CptnTrainer - Registros', 'CptnTrainer - Günlükler', 'CptnTrainer - 日志', 'CptnTrainer - 日誌')
    none       = @('None', 'Aucun', 'Nada', 'Hiçbiri', '全不选', '全不選')
    level      = @('Level', 'Niveau', 'Nivel', 'Düzey', '级别', '層級')
    lvAll      = @('All lines', 'Toutes les lignes', 'Todas las líneas', 'Tüm satırlar', '所有行', '所有行')
    lvWarn     = @('Warnings and errors', 'Alertes et erreurs', 'Avisos y errores', 'Uyarılar ve hatalar', '警告和错误', '警告和錯誤')
    lvErr      = @('Errors only', 'Erreurs seules', 'Solo errores', 'Yalnızca hatalar', '仅错误', '僅錯誤')
    session    = @('Session', 'Session', 'Sesión', 'Oturum', '会话', '工作階段')
    sesAll     = @('All sessions', 'Toutes les sessions', 'Todas las sesiones', 'Tüm oturumlar', '所有会话', '所有工作階段')
    sesLast    = @('Latest session', 'Dernière session', 'Última sesión', 'Son oturum', '最新会话', '最新工作階段')
    search     = @('Search (-word excludes)', 'Recherche (-mot exclut)', 'Buscar (-palabra excluye)', 'Ara (-kelime hariç tutar)', '搜索（-词 排除）', '搜尋（-詞 排除）')
    regex      = @('Regex', 'Regex', 'Regex', 'Regex', '正则', '正則')
    case       = @('Match case', 'Casse', 'Mayúsculas', 'Büyük/küçük', '区分大小写', '區分大小寫')
    from       = @('From', 'De', 'Desde', 'Başlangıç', '从', '從')
    to         = @('to', 'à', 'hasta', 'bitiş', '到', '到')
    local      = @('Local time', 'Heure locale', 'Hora local', 'Yerel saat', '本地时间', '本地時間')
    follow     = @('Follow', 'Suivre', 'Seguir', 'Takip et', '跟随', '跟隨')
    wrap       = @('Wrap lines', 'Retour à la ligne', 'Ajustar líneas', 'Satır kaydır', '自动换行', '自動換行')
    newOnly    = @('New lines only', 'Nouvelles lignes seulement', 'Solo líneas nuevas', 'Yalnızca yeni satırlar', '仅新行', '僅新行')
    copy       = @('Copy', 'Copier', 'Copiar', 'Kopyala', '复制', '複製')
    copyAll    = @('Copy all filtered', 'Copier tout le filtre', 'Copiar lo filtrado', 'Filtrelenenleri kopyala', '复制筛选结果', '複製篩選結果')
    selectAll  = @('Select all', 'Tout sélectionner', 'Seleccionar todo', 'Tümünü seç', '全部选择', '全部選取')
    export     = @('Export...', 'Exporter...', 'Exportar...', 'Dışa aktar...', '导出...', '匯出...')
    open       = @('Open...', 'Ouvrir...', 'Abrir...', 'Aç...', '打开...', '開啟...')
    reset      = @('Reset filters', 'Réinitialiser', 'Restablecer', 'Sıfırla', '重置筛选', '重設篩選')
    clear      = @('Empty the file', 'Vider le fichier', 'Vaciar archivo', 'Dosyayı boşalt', '清空文件', '清空檔案')
    confirm    = @('Permanently empty this log file?', 'Vider définitivement ce fichier de logs ?', '¿Vaciar definitivamente este registro?', 'Bu günlük dosyası kalıcı olarak boşaltılsın mı?', '永久清空此日志文件？', '永久清空此日誌檔案？')
    lines      = @('{0} / {1} lines', '{0} / {1} lignes', '{0} / {1} líneas', '{0} / {1} satır', '{0} / {1} 行', '{0} / {1} 行')
    counts     = @('{0} errors, {1} warnings', '{0} erreurs, {1} alertes', '{0} errores, {1} avisos', '{0} hata, {1} uyarı', '{0} 个错误，{1} 个警告', '{0} 個錯誤，{1} 個警告')
    truncated  = @('last {0} shown (copy and export take all)', '{0} dernières affichées (copie et export prennent tout)', 'últimas {0} visibles (copiar y exportar incluyen todo)', 'son {0} gösteriliyor (kopyalama tümünü alır)', '显示最后 {0} 行（复制和导出包含全部）', '顯示最後 {0} 行（複製和匯出包含全部）')
    pending    = @('new lines waiting: tick Follow', 'nouvelles lignes en attente : cocher Suivre', 'líneas nuevas en espera: marcar Seguir', 'yeni satırlar bekliyor: Takip et', '有新行：勾选“跟随”', '有新行：勾選「跟隨」')
    copied     = @('{0} lines copied', '{0} lignes copiées', '{0} líneas copiadas', '{0} satır kopyalandı', '已复制 {0} 行', '已複製 {0} 行')
    exported   = @('Exported: {0}', 'Exporté : {0}', 'Exportado: {0}', 'Dışa aktarıldı: {0}', '已导出：{0}', '已匯出：{0}')
    missing    = @('Log file not found yet: {0}', 'Fichier de logs pas encore présent : {0}', 'El registro aún no existe: {0}', 'Günlük dosyası henüz yok: {0}', '尚未找到日志文件：{0}', '尚未找到日誌檔案：{0}')
    failed     = @('Error: {0}', 'Erreur : {0}', 'Error: {0}', 'Hata: {0}', '错误：{0}', '錯誤：{0}')
}

function Get-DefaultLanguage {
    $name = [System.Globalization.CultureInfo]::CurrentUICulture.Name
    if ($name -match '^zh-(TW|HK|MO|Hant)') { return 'zht' }
    $two = $name.Split('-')[0].ToLowerInvariant()
    if ($script:Languages -contains $two) { return $two }
    return 'en'
}

if (-not $Lang -or $script:Languages -notcontains $Lang) { $Lang = Get-DefaultLanguage }
$script:LangIndex = [Array]::IndexOf($script:Languages, $Lang)

function T([string]$Key) {
    if ($script:Texts.ContainsKey($Key)) { return $script:Texts[$Key][$script:LangIndex] }
    return $Key   # the filter names are not translated
}

if (-not $LogPath) {
    $base = $env:LOCALAPPDATA
    if (-not $base) { $base = [System.IO.Path]::GetTempPath() }
    $LogPath = [System.IO.Path]::Combine($base, 'victory', 'CptnTrainer', 'CptnTrainer.log')
}

# ---------------- PARSING ----------------

$script:Categories = @('MENU', 'CHEATS', 'HUD', 'INJECTION', 'MODS', 'OTHERS')
$script:LineRegex = [regex]'^(\d{2}):(\d{2}):(\d{2})\.(\d{3}) (.*)$'
$script:StartRegex = [regex]'^(trainer-dll: (waiting for the game|the menu starts|input hooks installed|host is a launcher)|boot: asleep)'

function Get-LogCategory([string]$Body) {
    if ($Body -match '(?i)vise|^vmods:|^installed') { return 'MODS' }
    if ($Body -match '(?i)^menu: +(env |hw:|game dir )|^:?discord') { return 'OTHERS' }
    if ($Body -match '(?i)^(menu: +)?hud\b|\bfps=|> hud\.') { return 'HUD' }
    if ($Body -match '(?i)^ *menu:') { return 'MENU' }
    if ($Body -match '(?i)^(trainer-dll|injector|install|uninstall|uninject( asked)?|config|boot|guards|keyboard hook|mouse hook|scriptthread|scriptspawn)\b|^the title') { return 'INJECTION' }
    if ($Body -match '(?i)^(update \d+|vehicle|spawn|spawn strip|pins|world|world gravity|bodyshape|sandbox|spooner|weather|rain|sea level|freecam|recorder|recording|screenshot|scenes|mission|mod shop|outfit|outfit dress|outfit strip|restore body|vipose|emote|emote pack|create|carry-over|cash payment|drift mod|crash guard|frame|work panicked)\b') { return 'CHEATS' }
    return 'OTHERS'
}

# 2 = error, 1 = warning, 0 = normal
function Get-LogLevel([string]$Body) {
    if ($Body -match '(?i)^crash guard:') { return 1 }
    if ($Body -match '(?i)\b(error|exception|fatal|panic(ked)?|failed|failure|denied|refused|cannot|could not)\b') {
        if ($Body -match '(?i)\b0 failed\b') { return 0 }
        return 2
    }
    if ($Body -match "(?i)\b(warn(ing)?|not done|not found|not hooking|do(es)? not (know|match|answer)|will not|not answer|quarantined|unavailable|missing|hook off|wait a moment|timed out|gave up)\b") { return 1 }
    return 0
}

function New-LogState {
    return @{
        Entries   = New-Object 'System.Collections.Generic.List[object]'
        Sessions  = New-Object 'System.Collections.Generic.List[string]'
        LastStart = -1
    }
}

function Add-LogLine($State, [string]$Line) {
    if ([string]::IsNullOrWhiteSpace($Line)) { return }
    $ms = -1
    $body = $Line
    $m = $script:LineRegex.Match($Line)
    if ($m.Success) {
        $ms = (([int]$m.Groups[1].Value * 60 + [int]$m.Groups[2].Value) * 60 + [int]$m.Groups[3].Value) * 1000 + [int]$m.Groups[4].Value
        $body = $m.Groups[5].Value
        if ($script:StartRegex.IsMatch($body)) {
            # The start markers of one launch come within a few seconds of each other.
            if ($State.LastStart -lt 0 -or [Math]::Abs($ms - $State.LastStart) -gt 60000) {
                $State.Sessions.Add($Line.Substring(0, 8))
            }
            $State.LastStart = $ms
        }
    }
    $State.Entries.Add([pscustomobject]@{
        Ms      = $ms
        Raw     = $Line
        Cat     = (Get-LogCategory $body)
        Level   = (Get-LogLevel $body)
        Session = $State.Sessions.Count
    })
}

function ConvertTo-Ms([string]$Text) {
    if ($Text -match '^\s*(\d{1,2}):(\d{2})(?::(\d{2}))?\s*$') {
        $h = [int]$matches[1]; $min = [int]$matches[2]; $s = 0
        if ($matches[3]) { $s = [int]$matches[3] }
        if ($h -lt 24 -and $min -lt 60 -and $s -lt 60) { return (($h * 60 + $min) * 60 + $s) * 1000 }
    }
    return -1
}

# The line as shown: the log is in UTC, $OffsetMs turns it into local time.
function Get-ShownLine($Entry, [int]$OffsetMs) {
    if ($OffsetMs -eq 0 -or $Entry.Ms -lt 0) { return $Entry.Raw }
    $t = ($Entry.Ms + $OffsetMs + 86400000) % 86400000
    return [TimeSpan]::FromMilliseconds($t).ToString('hh\:mm\:ss\.fff') + $Entry.Raw.Substring(12)
}

# Search terms: space separated, all required, "-term" excludes, "quoted words" stay together.
function Get-SearchTerms([string]$Search, [bool]$Regex, [bool]$Case) {
    $include = @(); $exclude = @()
    if (-not [string]::IsNullOrWhiteSpace($Search)) {
        $options = [System.Text.RegularExpressions.RegexOptions]::None
        if (-not $Case) { $options = [System.Text.RegularExpressions.RegexOptions]::IgnoreCase }
        if ($Regex) {
            $include += New-Object regex($Search, $options)
        } else {
            foreach ($m in [regex]::Matches($Search, '-?"[^"]*"|\S+')) {
                $term = $m.Value
                $negated = $term.Length -gt 1 -and $term.StartsWith('-')
                if ($negated) { $term = $term.Substring(1) }
                $term = $term.Trim('"')
                if (-not $term) { continue }
                $r = New-Object regex(([regex]::Escape($term)), $options)
                if ($negated) { $exclude += $r } else { $include += $r }
            }
        }
    }
    return @{ Include = @($include); Exclude = @($exclude) }
}

# $Filter: Cats (hashtable), MinLevel, Session (0 = all, -1 = latest, n),
# FromMs / ToMs (-1 = open), OffsetMs, Terms, Skip (hide the first n lines).
function Select-LogEntries($State, $Filter) {
    $out = New-Object 'System.Collections.Generic.List[object]'
    $session = $Filter.Session
    if ($session -lt 0) { $session = $State.Sessions.Count }
    $timed = $Filter.FromMs -ge 0 -or $Filter.ToMs -ge 0
    for ($i = $Filter.Skip; $i -lt $State.Entries.Count; $i++) {
        $e = $State.Entries[$i]
        if (-not $Filter.Cats[$e.Cat]) { continue }
        if ($e.Level -lt $Filter.MinLevel) { continue }
        if ($Filter.Session -ne 0 -and $e.Session -ne $session) { continue }
        if ($timed) {
            if ($e.Ms -lt 0) { continue }
            $t = ($e.Ms + $Filter.OffsetMs + 86400000) % 86400000
            $from = [Math]::Max(0, $Filter.FromMs)
            $to = 86399999
            if ($Filter.ToMs -ge 0) { $to = $Filter.ToMs + 999 }
            if ($from -le $to) { if ($t -lt $from -or $t -gt $to) { continue } }
            elseif ($t -lt $from -and $t -gt $to) { continue }   # across midnight
        }
        $ok = $true
        if ($Filter.Terms.Include.Count -or $Filter.Terms.Exclude.Count) {
            $line = Get-ShownLine $e $Filter.OffsetMs
            foreach ($r in $Filter.Terms.Include) { if (-not $r.IsMatch($line)) { $ok = $false; break } }
            if ($ok) { foreach ($r in $Filter.Terms.Exclude) { if ($r.IsMatch($line)) { $ok = $false; break } } }
        }
        if ($ok) { $out.Add($e) }
    }
    return , $out
}

# Reads what was appended since the last call. Returns 'none', 'new' or 'reset'.
function Read-LogFile($Reader) {
    if (-not (Test-Path -LiteralPath $Reader.Path)) { return 'none' }
    $share = [System.IO.FileShare]::ReadWrite -bor [System.IO.FileShare]::Delete
    $fs = [System.IO.File]::Open($Reader.Path, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, $share)
    try {
        $result = 'new'
        if ($fs.Length -lt $Reader.Position) {
            $Reader.Position = 0; $Reader.Pending = ''; $Reader.State = New-LogState
            $Reader.Decoder = [System.Text.Encoding]::UTF8.GetDecoder()
            $result = 'reset'
        }
        if ($fs.Length -eq $Reader.Position) {
            if ($result -eq 'reset') { return 'reset' }
            return 'none'
        }
        [void]$fs.Seek($Reader.Position, [System.IO.SeekOrigin]::Begin)
        $bytes = New-Object byte[] ($fs.Length - $Reader.Position)
        $read = $fs.Read($bytes, 0, $bytes.Length)
        $Reader.Position += $read
        $chars = New-Object char[] ($read + 4)
        $n = $Reader.Decoder.GetChars($bytes, 0, $read, $chars, 0)
        $parts = ($Reader.Pending + (New-Object string($chars, 0, $n))).Split("`n")
        for ($i = 0; $i -lt $parts.Length - 1; $i++) {
            Add-LogLine $Reader.State ($parts[$i].TrimEnd("`r").Replace("`0", '').Replace("`t", '    '))
        }
        $Reader.Pending = $parts[$parts.Length - 1]
        return $result
    }
    finally { $fs.Dispose() }
}

function New-LogReader([string]$Path) {
    return @{
        Path = $Path; Position = [long]0; Pending = ''
        Decoder = [System.Text.Encoding]::UTF8.GetDecoder()
        State = New-LogState
    }
}

# ---------------- RTF ----------------

function ConvertTo-RtfText([string]$Text) {
    $s = $Text.Replace('\', '\\').Replace('{', '\{').Replace('}', '\}')
    if ($s -notmatch '[^\x20-\x7E]') { return $s }
    $b = New-Object System.Text.StringBuilder
    foreach ($c in $s.ToCharArray()) {
        $code = [int]$c
        if ($code -ge 0x20 -and $code -le 0x7E) { [void]$b.Append($c) }
        else {
            if ($code -gt 32767) { $code -= 65536 }
            [void]$b.Append('\u').Append($code).Append('?')
        }
    }
    return $b.ToString()
}

# Colour table order: 1 MENU ... 6 OTHERS, 7 warning, 8 error, 9 search highlight.
$script:RtfColors = @(
    '86,194,255', '126,214,126', '255,150,200', '240,200,90', '190,160,255', '170,170,170',
    '255,160,60', '255,95,95', '110,90,20')

function ConvertTo-LogRtf($Entries, [int]$OffsetMs, $Terms, [int]$Max) {
    $b = New-Object System.Text.StringBuilder
    [void]$b.Append('{\rtf1\ansi\deff0{\fonttbl{\f0 Consolas;}}{\colortbl;')
    foreach ($c in $script:RtfColors) {
        $p = $c.Split(',')
        [void]$b.Append("\red$($p[0])\green$($p[1])\blue$($p[2]);")
    }
    [void]$b.Append('}\f0\fs19 ')
    $first = [Math]::Max(0, $Entries.Count - $Max)
    for ($i = $first; $i -lt $Entries.Count; $i++) {
        $e = $Entries[$i]
        $color = [Array]::IndexOf($script:Categories, $e.Cat) + 1
        if ($e.Level -eq 1) { $color = 7 } elseif ($e.Level -eq 2) { $color = 8 }
        $line = Get-ShownLine $e $OffsetMs
        [void]$b.Append("\cf$color ")
        $spans = @()
        foreach ($r in $Terms.Include) {
            foreach ($m in $r.Matches($line)) { if ($m.Length -gt 0) { $spans += , @($m.Index, ($m.Index + $m.Length)) } }
        }
        if ($spans.Count -eq 0) {
            [void]$b.Append((ConvertTo-RtfText $line))
        } else {
            $at = 0
            foreach ($span in ($spans | Sort-Object { $_[0] })) {
                $start = [Math]::Max($at, $span[0]); $end = $span[1]
                if ($end -le $start) { continue }
                [void]$b.Append((ConvertTo-RtfText $line.Substring($at, $start - $at)))
                [void]$b.Append('\highlight9 ').Append((ConvertTo-RtfText $line.Substring($start, $end - $start))).Append('\highlight0 ')
                $at = $end
            }
            [void]$b.Append((ConvertTo-RtfText $line.Substring($at)))
        }
        if ($i -lt $Entries.Count - 1) { [void]$b.Append('\par ') }
    }
    [void]$b.Append('}')
    return $b.ToString()
}

if ($NoGui) { return }

# ---------------- WINDOW ----------------

Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
[System.Windows.Forms.Application]::EnableVisualStyles()

# The console is hidden: a failure has to be shown in a box.
try {

$script:MaxShown = 10000
$script:Reader = New-LogReader $LogPath
$script:Shown = New-Object 'System.Collections.Generic.List[object]'
$script:Skip = 0
$script:Busy = $false
$script:Stale = $false
$script:Note = ''

$dark = [System.Drawing.Color]::FromArgb(24, 26, 30)

$form = New-Object System.Windows.Forms.Form
$form.Text = T 'title'
$form.Size = New-Object System.Drawing.Size(1150, 720)
$form.MinimumSize = New-Object System.Drawing.Size(640, 360)
$form.StartPosition = 'CenterScreen'
$form.KeyPreview = $true
$form.Font = New-Object System.Drawing.Font('Segoe UI', 9)

$box = New-Object System.Windows.Forms.RichTextBox
$box.Dock = 'Fill'
$box.ReadOnly = $true
$box.BackColor = $dark
$box.ForeColor = [System.Drawing.Color]::Gainsboro
$box.Font = New-Object System.Drawing.Font('Consolas', 9.5)
$box.WordWrap = $false
$box.HideSelection = $false
$box.DetectUrls = $false
$box.ScrollBars = 'Both'

function New-Row {
    $p = New-Object System.Windows.Forms.FlowLayoutPanel
    $p.Dock = 'Top'
    $p.AutoSize = $true
    $p.AutoSizeMode = 'GrowAndShrink'
    $p.WrapContents = $true
    $p.Padding = New-Object System.Windows.Forms.Padding(4, 2, 4, 2)
    return $p
}
function Add-Check($Row, [string]$Text, [bool]$Checked) {
    $c = New-Object System.Windows.Forms.CheckBox
    $c.Text = $Text; $c.AutoSize = $true; $c.Checked = $Checked
    $Row.Controls.Add($c)
    return $c
}
function Add-Button($Row, [string]$Text) {
    $c = New-Object System.Windows.Forms.Button
    $c.Text = $Text; $c.AutoSize = $true
    $Row.Controls.Add($c)
    return $c
}
function Add-Label($Row, [string]$Text) {
    $c = New-Object System.Windows.Forms.Label
    $c.Text = $Text; $c.AutoSize = $true
    $c.Margin = New-Object System.Windows.Forms.Padding(8, 6, 2, 0)
    $Row.Controls.Add($c)
}
function Add-Combo($Row, [string[]]$Items, [int]$Width) {
    $c = New-Object System.Windows.Forms.ComboBox
    $c.DropDownStyle = 'DropDownList'; $c.Width = $Width
    [void]$c.Items.AddRange($Items)
    $c.SelectedIndex = 0
    $Row.Controls.Add($c)
    return $c
}
function Add-Input($Row, [int]$Width) {
    $c = New-Object System.Windows.Forms.TextBox
    $c.Width = $Width
    $Row.Controls.Add($c)
    return $c
}

$rowCats = New-Row
$btnAll = Add-Button $rowCats 'ALL'
$catChecks = @{}
foreach ($cat in $script:Categories) { $catChecks[$cat] = Add-Check $rowCats $cat $true }
$btnNone = Add-Button $rowCats (T 'none')

$rowFind = New-Row
Add-Label $rowFind (T 'search')
$txtSearch = Add-Input $rowFind 260
$chkRegex = Add-Check $rowFind (T 'regex') $false
$chkCase = Add-Check $rowFind (T 'case') $false
Add-Label $rowFind (T 'level')
$cmbLevel = Add-Combo $rowFind @((T 'lvAll'), (T 'lvWarn'), (T 'lvErr')) 160
Add-Label $rowFind (T 'session')
$cmbSession = Add-Combo $rowFind @((T 'sesAll'), (T 'sesLast')) 170
Add-Label $rowFind (T 'from')
$txtFrom = Add-Input $rowFind 66
Add-Label $rowFind (T 'to')
$txtTo = Add-Input $rowFind 66
$chkLocal = Add-Check $rowFind (T 'local') $true

$rowActions = New-Row
$chkFollow = Add-Check $rowActions (T 'follow') $true
$chkWrap = Add-Check $rowActions (T 'wrap') $false
$chkNewOnly = Add-Check $rowActions (T 'newOnly') $false
$btnCopy = Add-Button $rowActions (T 'copy')
$btnCopyAll = Add-Button $rowActions (T 'copyAll')
$btnExport = Add-Button $rowActions (T 'export')
$btnOpen = Add-Button $rowActions (T 'open')
$btnReset = Add-Button $rowActions (T 'reset')
$btnClear = Add-Button $rowActions (T 'clear')

$status = New-Object System.Windows.Forms.StatusStrip
$statusLabel = New-Object System.Windows.Forms.ToolStripStatusLabel
$statusLabel.Spring = $true
$statusLabel.TextAlign = 'MiddleLeft'
[void]$status.Items.Add($statusLabel)

# Docking goes from the last control added to the first.
$form.Controls.Add($box)
$form.Controls.Add($rowActions)
$form.Controls.Add($rowFind)
$form.Controls.Add($rowCats)
$form.Controls.Add($status)

function Get-OffsetMs {
    if (-not $chkLocal.Checked) { return 0 }
    return [int][System.TimeZoneInfo]::Local.GetUtcOffset([DateTime]::Now).TotalMilliseconds
}

function Get-Filter {
    $cats = @{}
    foreach ($cat in $script:Categories) { $cats[$cat] = $catChecks[$cat].Checked }
    foreach ($field in @($txtFrom, $txtTo)) {
        $bad = $field.Text.Trim() -and (ConvertTo-Ms $field.Text) -lt 0
        $field.BackColor = if ($bad) { [System.Drawing.Color]::MistyRose } else { [System.Drawing.SystemColors]::Window }
    }
    try {
        $terms = Get-SearchTerms $txtSearch.Text $chkRegex.Checked $chkCase.Checked
        $txtSearch.BackColor = [System.Drawing.SystemColors]::Window
    } catch {
        $terms = @{ Include = @(); Exclude = @() }   # unfinished regular expression
        $txtSearch.BackColor = [System.Drawing.Color]::MistyRose
    }
    $session = 0
    if ($cmbSession.SelectedIndex -eq 1) { $session = -1 }
    elseif ($cmbSession.SelectedIndex -ge 2) { $session = $script:Reader.State.Sessions.Count - ($cmbSession.SelectedIndex - 2) }
    return @{
        Cats = $cats; MinLevel = $cmbLevel.SelectedIndex; Session = $session
        FromMs = (ConvertTo-Ms $txtFrom.Text); ToMs = (ConvertTo-Ms $txtTo.Text)
        OffsetMs = (Get-OffsetMs); Terms = $terms; Skip = $script:Skip
    }
}

function Update-Status {
    $errors = 0; $warnings = 0
    foreach ($e in $script:Shown) { if ($e.Level -eq 2) { $errors++ } elseif ($e.Level -eq 1) { $warnings++ } }
    $parts = @(((T 'lines') -f $script:Shown.Count, $script:Reader.State.Entries.Count), ((T 'counts') -f $errors, $warnings))
    if ($script:Shown.Count -gt $script:MaxShown) { $parts += ((T 'truncated') -f $script:MaxShown) }
    if ($script:Stale) { $parts += (T 'pending') }
    if ($script:Note) { $parts += $script:Note }
    $parts += $script:Reader.Path
    $statusLabel.Text = $parts -join '   |   '
}

function Update-View {
    $script:Busy = $true
    try {
        $filter = Get-Filter
        $script:Shown = Select-LogEntries $script:Reader.State $filter
        $box.Rtf = ConvertTo-LogRtf $script:Shown $filter.OffsetMs $filter.Terms $script:MaxShown
        if ($chkFollow.Checked) {
            $box.SelectionStart = $box.TextLength
            $box.ScrollToCaret()
        }
        $script:Stale = $false
    }
    catch { $script:Note = (T 'failed') -f $_.Exception.Message }
    finally { $script:Busy = $false }
    Update-Status
}

function Update-Sessions {
    $starts = $script:Reader.State.Sessions
    if ($cmbSession.Items.Count -eq $starts.Count + 2) { return }
    $old = $cmbSession.SelectedIndex
    $oldCount = $cmbSession.Items.Count - 2
    $script:Busy = $true
    while ($cmbSession.Items.Count -gt 2) { $cmbSession.Items.RemoveAt(2) }
    $offset = Get-OffsetMs
    for ($n = $starts.Count; $n -ge 1; $n--) {
        $ms = ((ConvertTo-Ms $starts[$n - 1]) + $offset + 86400000) % 86400000
        [void]$cmbSession.Items.Add(('#{0} - {1}' -f $n, [TimeSpan]::FromMilliseconds($ms).ToString('hh\:mm\:ss')))
    }
    # A chosen session stays chosen when newer ones appear.
    if ($old -ge 2) { $cmbSession.SelectedIndex = [Math]::Max(0, [Math]::Min($cmbSession.Items.Count - 1, $old + $starts.Count - $oldCount)) }
    else { $cmbSession.SelectedIndex = [Math]::Max(0, $old) }
    $script:Busy = $false
}

function Invoke-Tail([bool]$Force) {
    try {
        $result = Read-LogFile $script:Reader
        if ($result -eq 'reset') { $script:Skip = 0 }
        if ($result -ne 'none') { Update-Sessions; $script:Stale = $true }
        # Never rewrite the text under a selection or while the user reads higher up.
        $free = $chkFollow.Checked -and $box.SelectionLength -eq 0
        if ($Force -or $result -eq 'reset' -or ($script:Stale -and $free)) { Update-View }
        elseif ($result -ne 'none') { Update-Status }
    }
    catch { $script:Note = (T 'failed') -f $_.Exception.Message; Update-Status }
}

function Set-Clipboard2($Text, [int]$Count) {
    if (-not $Text) { return }
    try {
        [System.Windows.Forms.Clipboard]::SetDataObject($Text, $true, 10, 100)
        $script:Note = (T 'copied') -f $Count
    } catch { $script:Note = (T 'failed') -f $_.Exception.Message }
    Update-Status
}
function Get-AllShownText {
    $offset = Get-OffsetMs
    return (@(foreach ($e in $script:Shown) { Get-ShownLine $e $offset }) -join "`r`n")
}
function Copy-All { Set-Clipboard2 (Get-AllShownText) $script:Shown.Count }
function Copy-Selection {
    $text = $box.SelectedText
    if (-not $text) { return }
    $text = $text -replace "`r?`n", "`r`n"
    Set-Clipboard2 $text ($text.TrimEnd("`r", "`n") -split "`r`n").Count
}

# 0 is ALL, then one category each: the keys 1-7 and Left/Right.
$script:OnlyIndex = 0
function Set-OnlyFilter([int]$Index) {
    $count = $script:Categories.Count + 1
    $script:OnlyIndex = (($Index % $count) + $count) % $count
    $script:Busy = $true
    for ($i = 0; $i -lt $script:Categories.Count; $i++) {
        $catChecks[$script:Categories[$i]].Checked = ($script:OnlyIndex -eq 0 -or $script:OnlyIndex -eq $i + 1)
    }
    $script:Busy = $false
    $box.SelectionLength = 0
    Update-View
}

function Clear-LogFileAsk {
    $answer = [System.Windows.Forms.MessageBox]::Show($form, ((T 'confirm') + "`r`n`r`n" + $script:Reader.Path), (T 'title'), 'YesNo', 'Warning', 'Button2')
    if ($answer -ne 'Yes') { return }
    try {
        $share = [System.IO.FileShare]::ReadWrite -bor [System.IO.FileShare]::Delete
        $fs = [System.IO.File]::Open($script:Reader.Path, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Write, $share)
        try { $fs.SetLength(0) } finally { $fs.Dispose() }
        Invoke-Tail $false
    } catch { $script:Note = (T 'failed') -f $_.Exception.Message; Update-Status }
}

function Reset-Filters {
    $script:Busy = $true
    foreach ($c in $catChecks.Values) { $c.Checked = $true }
    $txtSearch.Text = ''; $txtFrom.Text = ''; $txtTo.Text = ''
    $chkRegex.Checked = $false; $chkCase.Checked = $false; $chkNewOnly.Checked = $false
    $cmbLevel.SelectedIndex = 0; $cmbSession.SelectedIndex = 0
    $script:Skip = 0; $script:Note = ''
    $chkFollow.Checked = $true
    $script:Busy = $false
    Update-View
}

# Typing waits a moment before filtering.
$typing = New-Object System.Windows.Forms.Timer
$typing.Interval = 300
$typing.add_Tick({ $typing.Stop(); Update-View })
$onTyped = { if (-not $script:Busy) { $typing.Stop(); $typing.Start() } }
$onChanged = { if (-not $script:Busy) { Update-View } }

foreach ($c in @($txtSearch, $txtFrom, $txtTo)) { $c.add_TextChanged($onTyped) }
foreach ($c in (@($catChecks.Values) + @($chkRegex, $chkCase))) { $c.add_CheckedChanged($onChanged) }
$cmbLevel.add_SelectedIndexChanged($onChanged)
$cmbSession.add_SelectedIndexChanged($onChanged)
$chkLocal.add_CheckedChanged({
    $script:Busy = $true
    $keep = $cmbSession.SelectedIndex
    while ($cmbSession.Items.Count -gt 2) { $cmbSession.Items.RemoveAt(2) }
    Update-Sessions
    $script:Busy = $true
    $cmbSession.SelectedIndex = [Math]::Max(0, [Math]::Min($keep, $cmbSession.Items.Count - 1))
    $script:Busy = $false
    Update-View
})
$chkNewOnly.add_CheckedChanged({
    if ($script:Busy) { return }
    $script:Skip = if ($chkNewOnly.Checked) { $script:Reader.State.Entries.Count } else { 0 }
    Update-View
})
$chkWrap.add_CheckedChanged({ $box.WordWrap = $chkWrap.Checked; Update-View })
$chkFollow.add_CheckedChanged({
    if ($script:Busy -or -not $chkFollow.Checked) { return }
    $box.SelectionLength = 0
    Update-View
})
# Scrolling up stops following, so new lines do not pull the view away.
$box.add_MouseWheel({ if ($_.Delta -gt 0) { $chkFollow.Checked = $false } })
$box.add_KeyDown({ if ($_.KeyCode -eq 'PageUp' -or $_.KeyCode -eq 'Up' -or $_.KeyCode -eq 'Home') { $chkFollow.Checked = $false } })

$btnAll.add_Click({ Set-OnlyFilter 0 })
$btnNone.add_Click({ $script:Busy = $true; foreach ($c in $catChecks.Values) { $c.Checked = $false }; $script:Busy = $false; Update-View })
$btnCopy.add_Click({ if ($box.SelectionLength -gt 0) { Copy-Selection } else { Copy-All } })
$btnCopyAll.add_Click({ Copy-All })
$btnReset.add_Click({ Reset-Filters })
$btnExport.add_Click({
    $dialog = New-Object System.Windows.Forms.SaveFileDialog
    $dialog.Filter = 'Log (*.log)|*.log|Text (*.txt)|*.txt'
    $dialog.FileName = 'CptnTrainer-' + (Get-Date -Format 'yyyyMMdd-HHmmss') + '.log'
    if ($dialog.ShowDialog($form) -ne 'OK') { return }
    try {
        [System.IO.File]::WriteAllText($dialog.FileName, (Get-AllShownText), (New-Object System.Text.UTF8Encoding($true)))
        $script:Note = (T 'exported') -f $dialog.FileName
    } catch { $script:Note = (T 'failed') -f $_.Exception.Message }
    Update-Status
})
$btnOpen.add_Click({
    $dialog = New-Object System.Windows.Forms.OpenFileDialog
    $dialog.Filter = 'Logs (*.log;*.txt;*.err)|*.log;*.txt;*.err|*.*|*.*'
    $folder = Split-Path -Parent $script:Reader.Path
    if ($folder -and (Test-Path -LiteralPath $folder)) { $dialog.InitialDirectory = $folder }
    if ($dialog.ShowDialog($form) -ne 'OK') { return }
    $script:Reader = New-LogReader $dialog.FileName
    $script:Skip = 0; $script:Note = ''
    $script:Busy = $true
    $cmbSession.SelectedIndex = 0
    while ($cmbSession.Items.Count -gt 2) { $cmbSession.Items.RemoveAt(2) }
    $chkNewOnly.Checked = $false
    $script:Busy = $false
    Invoke-Tail $true
})
$btnClear.add_Click({ Clear-LogFileAsk })

$menu = New-Object System.Windows.Forms.ContextMenuStrip
$menu.Items.Add((T 'copy')).add_Click({ Copy-Selection })
$menu.Items.Add((T 'selectAll')).add_Click({ $box.SelectAll() })
$menu.Items.Add((T 'copyAll')).add_Click({ Copy-All })
$box.ContextMenuStrip = $menu

$form.add_KeyDown({
    $k = $_
    if ($k.Control -and $k.Shift -and $k.KeyCode -eq 'C') { Copy-All }
    elseif ($k.Control -and $k.KeyCode -eq 'C' -and $box.Focused) { Copy-Selection }
    elseif ($k.Control -and $k.KeyCode -eq 'F') { $txtSearch.Focus(); $txtSearch.SelectAll() }
    elseif ($k.KeyCode -eq 'F5') {
        $script:Reader = New-LogReader $script:Reader.Path
        $script:Skip = 0; $script:Note = ''
        Invoke-Tail $true
    }
    elseif ($k.KeyCode -eq 'Escape' -and $txtSearch.Text) { $txtSearch.Text = '' }
    elseif ($k.KeyCode -eq 'Escape') { $form.Close() }
    elseif ($box.Focused -and -not $k.Control -and -not $k.Alt) {
        # Single keys only while the log has the focus, never while typing.
        $code = [int]$k.KeyCode
        if ($code -ge 0x31 -and $code -le 0x37) { Set-OnlyFilter ($code - 0x31) }
        elseif ($code -ge 0x61 -and $code -le 0x67) { Set-OnlyFilter ($code - 0x61) }
        elseif ($k.KeyCode -eq 'Left') { Set-OnlyFilter ($script:OnlyIndex - 1) }
        elseif ($k.KeyCode -eq 'Right') { Set-OnlyFilter ($script:OnlyIndex + 1) }
        elseif ($k.KeyCode -eq 'End') { $chkFollow.Checked = $true; return }
        elseif ($k.KeyCode -eq 'C') { Clear-LogFileAsk }
        elseif ($k.KeyCode -eq 'Q') { $form.Close() }
        else { return }
    }
    else { return }
    $k.SuppressKeyPress = $true
    $k.Handled = $true
})

$tail = New-Object System.Windows.Forms.Timer
$tail.Interval = 500
$tail.add_Tick({ Invoke-Tail $false })

$form.add_Shown({
    if (-not (Test-Path -LiteralPath $script:Reader.Path)) { $script:Note = (T 'missing') -f $script:Reader.Path }
    Invoke-Tail $true
    $tail.Start()
})
$form.add_FormClosed({ $tail.Stop(); $typing.Stop() })

[void]$form.ShowDialog()

}
catch {
    $message = $_.Exception.Message + "`r`n`r`n" + $_.ScriptStackTrace
    [void][System.Windows.Forms.MessageBox]::Show($message, 'CptnTrainer Logs', 'OK', 'Error')
    exit 1
}
