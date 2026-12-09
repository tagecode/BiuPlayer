# BiuPlayer cold-start bench (Mvp.md 1.2: cold start -> interactive < 2s)
# Measures: process start -> main window visible, and -> first interactive element
# ("媒体库" sidebar button). Before every run the WebView2 user-data dir is deleted,
# i.e. no WebView2 cache. OS file cache is NOT flushed (no reboot); note that in the report.
#
# Usage:
#   pwsh -File scripts\bench-cold-start.ps1 -AppExe D:\biu-soak\app\biuplayer.exe -Runs 5
# Result JSON is written next to the script by default.

param(
    [string]$AppExe = "D:\biu-soak\app\biuplayer.exe",
    [string]$WebViewCache = "$env:LOCALAPPDATA\com.tagecode.biuplayer\EBWebView",
    [int]$Runs = 5,
    [int]$TimeoutSec = 30,
    [string]$OutJson = "..\docs\reports\assets\bench\cold-start.json"
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

function Stop-App {
    Get-Process biuplayer -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 1000
}

function Reset-Cache {
    param([string]$Path)
    if (Test-Path -LiteralPath $Path) {
        Remove-Item -LiteralPath $Path -Recurse -Force -ErrorAction SilentlyContinue
    }
}

function Wait-Ready {
    param([System.Diagnostics.Process]$Proc, [int]$TimeoutMs)
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $win = $null
    $winMs = $null
    $pidCond = New-Object System.Windows.Automation.PropertyCondition(
        ([System.Windows.Automation.AutomationElement]::ProcessIdProperty), $Proc.Id)
    $nameCond = New-Object System.Windows.Automation.PropertyCondition(
        ([System.Windows.Automation.AutomationElement]::NameProperty), "媒体库")

    while ($sw.ElapsedMilliseconds -lt $TimeoutMs) {
        if (-not $win) {
            try {
                $win = [System.Windows.Automation.AutomationElement]::RootElement.FindFirst(
                    [System.Windows.Automation.TreeScope]::Children, $pidCond)
            } catch { $win = $null }
            if ($win) { $winMs = [int]$sw.ElapsedMilliseconds }
        }
        if ($win) {
            try {
                $el = $win.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $nameCond)
            } catch { $el = $null }
            if ($el) {
                return [pscustomobject]@{
                    windowMs = $winMs
                    readyMs  = [int]$sw.ElapsedMilliseconds
                }
            }
        }
        Start-Sleep -Milliseconds 50
    }
    return [pscustomobject]@{ windowMs = $winMs; readyMs = $null }
}

if (-not (Test-Path -LiteralPath $AppExe)) { throw "AppExe not found: $AppExe" }
Write-Host "app      : $AppExe"
Write-Host "webview  : $WebViewCache"
Write-Host "runs     : $Runs"
Write-Host ""

$results = @()
for ($i = 1; $i -le $Runs; $i++) {
    Stop-App
    Reset-Cache -Path $WebViewCache
    $proc = Start-Process -FilePath $AppExe -PassThru
    $r = Wait-Ready -Proc $proc -TimeoutMs ($TimeoutSec * 1000)
    $results += [pscustomobject]@{
        run      = $i
        windowMs = $r.windowMs
        readyMs  = $r.readyMs
    }
    Write-Host ("run {0}: window={1} ms  interactive={2} ms" -f $i, $r.windowMs, $r.readyMs)
    Stop-App
}

$ready = @($results | Where-Object { $_.readyMs -ne $null } | ForEach-Object { $_.readyMs })
$wins = @($results | Where-Object { $_.windowMs -ne $null } | ForEach-Object { $_.windowMs })
$summary = [pscustomobject]@{
    appExe       = $AppExe
    webviewCache = $WebViewCache
    runs         = $Runs
    date         = (Get-Date).ToString("yyyy-MM-dd HH:mm:ss zzz")
    runner       = "$env:COMPUTERNAME / $env:USERNAME"
    results      = $results
    readyMs      = [pscustomobject]@{
        min    = if ($ready.Count) { ($ready | Measure-Object -Minimum).Minimum } else { $null }
        median = if ($ready.Count) { ($ready | Sort-Object)[[int][math]::Floor($ready.Count / 2)] } else { $null }
        max    = if ($ready.Count) { ($ready | Measure-Object -Maximum).Maximum } else { $null }
    }
    windowMs     = [pscustomobject]@{
        min = if ($wins.Count) { ($wins | Measure-Object -Minimum).Minimum } else { $null }
        max = if ($wins.Count) { ($wins | Measure-Object -Maximum).Maximum } else { $null }
    }
    pass         = ($ready.Count -eq $Runs -and ($ready | Measure-Object -Maximum).Maximum -lt 2000)
    note         = "WebView2 cache cleared per run; OS file cache not flushed (no reboot)."
}

$outPath = if ([System.IO.Path]::IsPathRooted($OutJson)) { $OutJson } else { Join-Path $PSScriptRoot $OutJson }
$outDir = Split-Path $outPath -Parent
if ($outDir -and -not (Test-Path -LiteralPath $outDir)) { New-Item -ItemType Directory -Path $outDir -Force | Out-Null }
$summary | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $outPath -Encoding UTF8
Write-Host ""
Write-Host ("ready median={0} ms  max={1} ms  pass(<2000ms)={2}" -f `
    $summary.readyMs.median, $summary.readyMs.max, $summary.pass)
Write-Host "json: $outPath"
