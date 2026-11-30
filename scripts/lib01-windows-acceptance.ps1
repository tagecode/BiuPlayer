# LIB-01 Windows acceptance harness.
#
# Verifies, against a real BiuPlayer.exe process:
#   1. a file created inside a library folder shows up in library.db without a manual scan;
#   2. deleting the file removes the row;
#   3. a file carrying FILE_ATTRIBUTE_HIDDEN is not indexed;
#   4. a file inside a hidden directory is not indexed.
#
# The app runs in portable mode (`portable.flag` next to the exe), so all state
# lives under $WorkDir and the developer's real library is untouched.
#
# Requirements: a Windows desktop session, a built BiuPlayer.exe, and Python
# (sqlite3 is used to seed the folder row and to read the database).
#
# Example:
#   pwsh scripts/lib01-windows-acceptance.ps1 -AppExe D:\biu-target-lib01\debug\BiuPlayer.exe

[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$AppExe,
    [string]$WorkDir = (Join-Path $env:USERPROFILE 'biu-lib01-acceptance'),
    [string]$PythonExe = 'python',
    [int]$TimeoutSec = 20
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

if (-not (Test-Path -LiteralPath $AppExe)) {
    throw "BiuPlayer.exe not found: $AppExe"
}

$appDir = Join-Path $WorkDir 'app'
$dataDir = Join-Path $appDir 'data'
$musicDir = Join-Path $WorkDir 'music'
$dbFile = Join-Path $dataDir 'library.db'
$helper = Join-Path $WorkDir 'db.py'

if (Test-Path -LiteralPath $WorkDir) {
    Remove-Item -LiteralPath $WorkDir -Recurse -Force
}
New-Item -ItemType Directory -Force -Path $appDir, $musicDir | Out-Null

Copy-Item -LiteralPath $AppExe -Destination $appDir
New-Item -ItemType File -Force -Path (Join-Path $appDir 'portable.flag') | Out-Null

# Minimal helper: commands "insert-folder <path>", "count", "tracks".
@'
import sqlite3
import sys

db, cmd, *rest = sys.argv[1:]
conn = sqlite3.connect(db, timeout=10)
try:
    if cmd == "insert-folder":
        conn.execute(
            "INSERT OR IGNORE INTO folders(path, added_at, scan_state) VALUES (?, datetime('now'), 'complete')",
            (rest[0],),
        )
        conn.commit()
        print("folder inserted")
    elif cmd == "count":
        print(conn.execute("SELECT COUNT(*) FROM tracks").fetchone()[0])
    elif cmd == "tracks":
        for (path,) in conn.execute("SELECT path FROM tracks ORDER BY path"):
            print(path)
    else:
        raise SystemExit(f"unknown command {cmd}")
finally:
    conn.close()
'@ | Set-Content -LiteralPath $helper -Encoding utf8

function Invoke-Db {
    param([Parameter(ValueFromRemainingArguments = $true)][string[]]$DbArgs)
    $out = & $PythonExe $helper $dbFile @DbArgs
    if ($LASTEXITCODE -ne 0) {
        throw "python db helper failed: $($DbArgs -join ' ')"
    }
    return ($out | Out-String).Trim()
}

function Wait-DbCount {
    param([int]$Expected, [double]$DeadlineSec = 10, [string]$Label = '')
    $watch = [System.Diagnostics.Stopwatch]::StartNew()
    while ($watch.Elapsed.TotalSeconds -lt $DeadlineSec) {
        $count = [int](Invoke-Db count)
        if ($count -eq $Expected) {
            return [math]::Round($watch.Elapsed.TotalMilliseconds)
        }
        Start-Sleep -Milliseconds 200
    }
    throw "timed out waiting for track count $Expected $Label (got $([int](Invoke-Db count)))"
}

function Start-AcceptanceApp {
    $process = Start-Process -FilePath (Join-Path $appDir (Split-Path -Leaf $AppExe)) -PassThru
    $watch = [System.Diagnostics.Stopwatch]::StartNew()
    while ($watch.Elapsed.TotalSeconds -lt 30) {
        if (Test-Path -LiteralPath $dbFile) {
            break
        }
        Start-Sleep -Milliseconds 200
    }
    if (-not (Test-Path -LiteralPath $dbFile)) {
        throw 'library.db was not created; the app failed to start'
    }
    Start-Sleep -Seconds 2
    return $process
}

function Stop-AcceptanceApp {
    param([System.Diagnostics.Process]$Process)
    if (-not $Process.HasExited) {
        Stop-Process -Id $Process.Id -Force
        $Process.WaitForExit(5000) | Out-Null
    }
    Start-Sleep -Milliseconds 500
}

$results = [System.Collections.Generic.List[object]]::new()
function Add-Result {
    param([string]$Check, [double]$Milliseconds, [string]$Detail)
    $results.Add([pscustomobject]@{ Check = $Check; Milliseconds = $Milliseconds; Detail = $Detail })
    Write-Host ("[ok] {0} ({1:N0} ms) {2}" -f $Check, $Milliseconds, $Detail)
}

$existing = Get-Process -Name ([System.IO.Path]::GetFileNameWithoutExtension($AppExe)) -ErrorAction SilentlyContinue
if ($existing) {
    throw "a BiuPlayer process is already running (single-instance would forward to it): $($existing.Id -join ', ')"
}

try {
    # First start: let the app create and migrate library.db, then seed the folder row.
    $app = Start-AcceptanceApp
    Stop-AcceptanceApp -Process $app

    Invoke-Db insert-folder $musicDir | Out-Null

    # Second start: setup() attaches the app handle and starts the directory watcher.
    $app = Start-AcceptanceApp

    $created = Join-Path $musicDir 'watched-add.mp3'
    Set-Content -LiteralPath $created -Value '' -NoNewline
    $ms = Wait-DbCount -Expected 1 -Label 'after creating watched-add.mp3'
    Add-Result -Check 'create file -> indexed' -Milliseconds $ms -Detail 'library.db tracks == 1'

    Remove-Item -LiteralPath $created -Force
    $ms = Wait-DbCount -Expected 0 -Label 'after deleting watched-add.mp3'
    Add-Result -Check 'delete file -> row removed' -Milliseconds $ms -Detail 'library.db tracks == 0'

    $hidden = Join-Path $musicDir 'hidden-track.mp3'
    Set-Content -LiteralPath $hidden -Value '' -NoNewline
    (Get-Item -LiteralPath $hidden -Force).Attributes = [System.IO.FileAttributes]::Hidden
    Start-Sleep -Seconds 3
    if ([int](Invoke-Db count) -ne 0) {
        throw 'hidden file was indexed'
    }
    Add-Result -Check 'hidden file skipped' -Milliseconds 3000 -Detail 'FILE_ATTRIBUTE_HIDDEN, tracks == 0'

    $hiddenDir = Join-Path $musicDir 'hidden-dir'
    New-Item -ItemType Directory -Path $hiddenDir | Out-Null
    (Get-Item -LiteralPath $hiddenDir -Force).Attributes = [System.IO.FileAttributes]::Directory -bor [System.IO.FileAttributes]::Hidden
    Set-Content -LiteralPath (Join-Path $hiddenDir 'inside.mp3') -Value '' -NoNewline
    Start-Sleep -Seconds 3
    if ([int](Invoke-Db count) -ne 0) {
        throw 'file inside a hidden directory was indexed'
    }
    Add-Result -Check 'hidden directory skipped' -Milliseconds 3000 -Detail 'tracks == 0'

    $final = Invoke-Db tracks
    if ($final) {
        throw "unexpected tracks left in library: $final"
    }
}
finally {
    if ($app) { Stop-AcceptanceApp -Process $app }
}

$results | Format-Table -AutoSize | Out-String -Width 200 | Write-Host
Write-Host "acceptance PASSED ($($results.Count) checks)"
