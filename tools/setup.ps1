<#
.SYNOPSIS
Makes Good Job! for PC from your own copy of the Switch game, in one command.

.DESCRIPTION
  powershell -ExecutionPolicy Bypass -File tools\setup.ps1 -Nsp <your Good Job! NSP> -Keys <your prod.keys>
      [-Out GoodJob] [-AcceptMsvcLicense] [-KeepTools] [-KeepBuild] [-PortableTools]

Needs nothing installed. Git, Python, Rust and Visual Studio's C++ tools are used when the PC has
them; whatever is missing is fetched as a pinned, checked portable copy into private\toolchain and
deleted again at the end (-KeepTools keeps it). Without Visual Studio that includes Microsoft's C++
compiler and Windows SDK, unpacked from the Build Tools packages under their licence: the script asks
you to accept it, or pass -AcceptMsvcLicense.

Your NSP is unpacked with your keys into private\game, then Kirikae (pinned, with this project's
patches) recompiles the game's code into <Out>\game.exe. That file contains the game: it stays on
your PC and must not be shared. The build takes a few minutes and about 6 GB of temporary space,
removed afterwards unless -KeepBuild.
#>
param(
    [string]$Nsp = "",
    [string]$Keys = "",
    [string]$Out = "GoodJob",
    [switch]$AcceptMsvcLicense,
    [switch]$KeepTools,
    [switch]$KeepBuild,
    [switch]$PortableTools
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 3
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$here = (Get-Location).Path
function FromHere([string]$p) { if (!$p -or [IO.Path]::IsPathRooted($p)) { $p } else { [IO.Path]::GetFullPath((Join-Path $here $p)) } }
$Nsp = FromHere $Nsp
$Keys = FromHere $Keys
Set-Location -LiteralPath $root
. (Join-Path $PSScriptRoot 'deps.ps1')
function Step([string]$message) { Write-Host ""; Write-Host "=== $message" -ForegroundColor Cyan }
$started = Get-Date
$Out = Rooted $Out
$game = Rooted 'private/game'

if (!(Test-Path -LiteralPath (Join-Path $game 'exefs\main'))) {
    if (!$Nsp -or !(Test-Path -LiteralPath $Nsp -PathType Leaf)) { throw 'Give your Good Job! NSP with -Nsp <file>' }
    if (!$Keys -or !(Test-Path -LiteralPath $Keys -PathType Leaf)) { throw 'Give the prod.keys dumped from your own Switch with -Keys <file>' }
}

try {
    Step 'Build tools'
    Initialize-Toolchain -Portable:$PortableTools -AcceptMsvcLicense:$AcceptMsvcLicense -Hactool:([bool]$Nsp)

    if ($Nsp) {
        Step 'Unpacking your NSP'
        Checked { Invoke-Python tools/extract_nsp.py $Nsp --keys $Keys --hactool $script:Hactool --out $game } 'Unpacking the NSP'
    } else {
        Write-Host "Using the game already unpacked in $game"
    }

    Step 'Recompiling the game (several minutes)'
    Checked { Invoke-Python tools/build.py --game $game --out $Out } 'Recompiling'

    Step 'Controller support'
    Add-ControllerSupport $Out

    $cfg = Join-Path $Out 'goodjob.cfg'
    if (!(Test-Path -LiteralPath $cfg)) {
        Set-Content -LiteralPath $cfg -Encoding ascii -Value "# Good Job! PC settings`r`n# In the game: F1, Home or both sticks opens the settings menu, F11 is full screen.`r`n# fps = 60 presents every frame (the Switch game runs at 30).`r`nfps = 30`r`n# resolution_scale = 2 renders at 2x (3840x2160); anisotropy = 16 sharper angled textures.`r`n# resolution_scale = 1`r`n# anisotropy = 16"
    }
    if (!$KeepBuild) {
        Step 'Removing build intermediates'
        foreach ($dir in @((Join-Path $Out 'game-build'), (Join-Path $Out 'goodjob-plugin'), (Rooted 'build\target'))) {
            if (Test-Path -LiteralPath $dir) { Remove-Item -Recurse -Force -LiteralPath $dir }
        }
    }
} finally {
    if (!$KeepTools) { Remove-Toolchain }
}

$minutes = [int]((Get-Date) - $started).TotalMinutes
Step "Done in $minutes min: $(Join-Path $Out 'game.exe')"
Write-Host 'Saves: %APPDATA%\kirikae\saves. Keep game.exe to yourself: it contains the game.'
