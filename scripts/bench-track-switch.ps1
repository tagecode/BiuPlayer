# BiuPlayer 1000-track-switch bench (Mvp.md 1.2: 1000 track switches without stutter)
# Drives the "下一首" button through UI Automation and records per-switch latency,
# failures, app liveness/CPU, and log errors. "Stutter" is approximated by:
#   - every UIA invoke returns without throwing and under -MaxInvokeMs
#   - process stays alive and the window stays responsive
#   - no new ERROR lines in the app log
# For real frame-level smoothness, watch the UI manually or capture an ETW GPU trace.
#
# Usage:
#   pwsh -File scripts\bench-track-switch.ps1 -AppExe D:\biu-soak\app\biuplayer.exe -Target 1000
# Result JSON is written next to the script by default.

param(
    [string]$AppExe = "D:\biu-soak\app\biuplayer.exe",
    [int]$Target = 1000,
    [int]$IntervalMs = 250,
    [int]$MaxInvokeMs = 1000,
    [int]$TimeoutSec = 30,
    [string]$LogDir = "",
    [string]$OutJson = "..\docs\reports\assets\bench\track-switch.json"
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

function Find-Window([int]$ProcessId, [int]$TimeoutMs) {
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $cond = New-Object System.Windows.Automation.PropertyCondition(
        ([System.Windows.Automation.AutomationElement]::ProcessIdProperty), $ProcessId)
    while ($sw.ElapsedMilliseconds -lt $TimeoutMs) {
        try {
            $w = [System.Windows.Automation.AutomationElement]::RootElement.FindFirst(
                [System.Windows.Automation.TreeScope]::Children, $cond)
            if ($w) { return $w }
        } catch { }
        Start-Sleep -Milliseconds 100
    }
    return $null
}

function Find-Element($root, [string]$name) {
    try {
        $c = New-Object System.Windows.Automation.PropertyCondition(
            ([System.Windows.Automation.AutomationElement]::NameProperty), $name)
        return $root.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $c)
    } catch { return $null }
}

function Invoke-Element($el) {
    $p = $el.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern)
    $p.Invoke()
}

if (-not (Test-Path -LiteralPath $AppExe)) { throw "AppExe not found: $AppExe" }
if (-not $LogDir) {
    $LogDir = Join-Path (Split-Path $AppExe -Parent) "data\logs"
}

$proc = Get-Process biuplayer -ErrorAction SilentlyContinue | Select-Object -First 1
$started = $false
if (-not $proc) {
    $proc = Start-Process -FilePath $AppExe -PassThru
    $started = $true
    Start-Sleep -Seconds 2
}
Write-Host "app pid  : $($proc.Id)  (started=$started)"

$win = Find-Window -ProcessId $proc.Id -TimeoutMs ($TimeoutSec * 1000)
if (-not $win) { throw "main window not found within $TimeoutSec s" }

# --- ensure playback is running -------------------------------------------------
$pauseBtn = Find-Element $win "暂停"
if (-not $pauseBtn) {
    $playCond = New-Object System.Windows.Automation.PropertyCondition(
        ([System.Windows.Automation.AutomationElement]::NameProperty), "播放")
    $plays = $win.FindAll([System.Windows.Automation.TreeScope]::Descendants, $playCond)
    $clicked = $false
    foreach ($p in $plays) {
        try {
            if ($p.Current.IsEnabled) { Invoke-Element $p; $clicked = $true; break }
        } catch { }
    }
    if (-not $clicked) { throw "not playing and no enabled 播放 button found" }
    Start-Sleep -Seconds 3
    $pauseBtn = Find-Element $win "暂停"
    if (-not $pauseBtn) { throw "playback did not start after clicking 播放" }
}
Write-Host "playback : running"

$nextBtn = Find-Element $win "下一首"
if (-not $nextBtn) { throw "下一首 button not found" }

$cpu0 = $proc.TotalProcessorTime
$logErrors0 = 0
$logFiles = @()
if (Test-Path -LiteralPath $LogDir) {
    $logFiles = Get-ChildItem -LiteralPath $LogDir -Filter "*.log*" -ErrorAction SilentlyContinue | Select-Object -ExpandProperty FullName
    foreach ($f in $logFiles) {
        $logErrors0 += @(Select-String -LiteralPath $f -Pattern "\bERROR\b" -SimpleMatch:$false -ErrorAction SilentlyContinue).Count
    }
}

$sw = [System.Diagnostics.Stopwatch]::StartNew()
$invokeTimes = New-Object System.Collections.Generic.List[double]
$failures = 0
$firstFailure = $null
$alive = $true

for ($i = 1; $i -le $Target; $i++) {
    if ($proc.HasExited) { $alive = $false; break }
    $t = [System.Diagnostics.Stopwatch]::StartNew()
    try {
        Invoke-Element $nextBtn
        $t.Stop()
        $invokeTimes.Add($t.Elapsed.TotalMilliseconds)
    } catch {
        $failures++
        if (-not $firstFailure) { $firstFailure = "switch #$i : $($_.Exception.Message)" }
        # element may be stale after a UI refresh - re-resolve once
        try {
            $nextBtn = Find-Element $win "下一首"
        } catch { }
    }
    if (($i % 100) -eq 0) {
        Write-Host ("progress {0}/{1}  failures={2}  maxInvoke={3:N1} ms" -f $i, $Target, $failures,
            (($invokeTimes | Measure-Object -Maximum).Maximum))
        $win = Find-Window -ProcessId $proc.Id -TimeoutMs 5000
        if (-not $win) { $alive = $false; break }
    }
    Start-Sleep -Milliseconds $IntervalMs
}
$sw.Stop()

$responsive = $false
if ($proc.HasExited -eq $false) {
    $w2 = Find-Window -ProcessId $proc.Id -TimeoutMs 5000
    $responsive = ($null -ne $w2)
}
$cpuDelta = if ($proc.HasExited) { $null } else { ($proc.TotalProcessorTime - $cpu0).TotalSeconds }
$ws = if ($proc.HasExited) { $null } else { [math]::Round($proc.WorkingSet64 / 1MB, 1) }
$logErrors = 0
foreach ($f in $logFiles) {
    $logErrors += @(Select-String -LiteralPath $f -Pattern "\bERROR\b" -ErrorAction SilentlyContinue).Count
}

$stats = [pscustomobject]@{
    target        = $Target
    completed     = $invokeTimes.Count
    failures      = $failures
    firstFailure  = $firstFailure
    alive         = $alive
    responsive    = $responsive
    stillPlaying  = ($null -ne (Find-Element $win "暂停")) -and (-not $proc.HasExited)
    durationSec   = [math]::Round($sw.Elapsed.TotalSeconds, 1)
    perSwitchMs   = @{
        avg = if ($invokeTimes.Count) { [math]::Round(($invokeTimes | Measure-Object -Average).Average, 2) } else { $null }
        max = if ($invokeTimes.Count) { [math]::Round(($invokeTimes | Measure-Object -Maximum).Maximum, 2) } else { $null }
    }
    appCpuSeconds = if ($null -ne $cpuDelta) { [math]::Round($cpuDelta, 1) } else { $null }
    workingSetMB  = $ws
    newLogErrors  = $logErrors - $logErrors0
    pass          = ($alive -and $responsive -and $failures -eq 0 -and
                     $invokeTimes.Count -eq $Target -and
                     ($invokeTimes | Measure-Object -Maximum).Maximum -lt $MaxInvokeMs -and
                     ($logErrors - $logErrors0) -eq 0)
    date          = (Get-Date).ToString("yyyy-MM-dd HH:mm:ss zzz")
    runner        = "$env:COMPUTERNAME / $env:USERNAME"
    note          = "Stutter approximated by per-switch UIA latency, liveness and log errors; see script header."
}

$outPath = if ([System.IO.Path]::IsPathRooted($OutJson)) { $OutJson } else { Join-Path $PSScriptRoot $OutJson }
$outDir = Split-Path $outPath -Parent
if ($outDir -and -not (Test-Path -LiteralPath $outDir)) { New-Item -ItemType Directory -Path $outDir -Force | Out-Null }
$stats | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $outPath -Encoding UTF8
Write-Host ""
$stats | Format-List
Write-Host "json: $outPath"
