# Build tools for tools/setup.ps1: the installed ones when the PC has them, otherwise pinned portable
# copies in private\toolchain (checked against their SHA-256), deleted again after the build unless
# -KeepTools. Nothing is installed or registered with Windows.
# Adapted from the Kurohyou ReMatch build scripts (same author).

$script:Root = (Get-Location).Path
$script:Python = $null
$script:ToolchainDir = $null
$script:ToolchainUsed = $false

function Rooted([string]$Path) {
    if ([IO.Path]::IsPathRooted($Path)) { return $Path }
    return [IO.Path]::GetFullPath((Join-Path $script:Root $Path))
}

function Checked {
    param([scriptblock]$Command, [string]$What = 'A native command')
    & $Command
    if ($LASTEXITCODE) { throw "$What failed (exit code $LASTEXITCODE)" }
}

# A download checked against its pinned SHA-256 (deleted again on a mismatch).
function Get-Pinned([string]$Url, [string]$File, [string]$Hash) {
    $File = Rooted $File
    if (!(Test-Path -LiteralPath $File)) {
        Write-Host "Downloading $Url"
        $part = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
        $progress = $ProgressPreference
        $ProgressPreference = 'SilentlyContinue'   # the progress bar slows downloads down many times
        try { Invoke-WebRequest $Url -OutFile $part -UseBasicParsing } finally { $ProgressPreference = $progress }
        Move-Item -Force -LiteralPath $part -Destination $File
    }
    if ((Get-FileHash -LiteralPath $File -Algorithm SHA256).Hash -ne $Hash) {
        Remove-Item -Force -LiteralPath $File
        throw "Hash mismatch: $File (deleted; run again to download it again)"
    }
    return $File
}

function Get-ToolchainArchive([string]$Name, [string]$Url, [string]$Hash, [string]$Unpacked) {
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $folder = Join-Path $script:ToolchainDir $Name
    New-Item -ItemType Directory -Force $script:ToolchainDir | Out-Null
    $script:ToolchainUsed = $true
    $zip = Get-Pinned $Url (Join-Path $script:ToolchainDir "$Name.zip") $Hash
    if (!(Test-Path -LiteralPath (Join-Path $folder $Unpacked))) {
        New-Item -ItemType Directory -Force $folder | Out-Null
        [IO.Compression.ZipFile]::ExtractToDirectory($zip, $folder)
    }
    return $folder
}

function Find-VisualStudio {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (!(Test-Path -LiteralPath $vswhere)) { return $null }
    $found = & $vswhere -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -latest -property installationPath
    if ($found) { return "$found".Trim() }
    return $null
}

# Python 3 as `python` or the `py` launcher (the Microsoft Store stub does not count).
function Invoke-Python {
    if ($null -eq $script:Python) {
        $script:Python = @()
        foreach ($candidate in @(@('python'), @('py', '-3'))) {
            $exe = $candidate[0]
            if (!(Get-Command $exe -ErrorAction SilentlyContinue)) { continue }
            $rest = @($candidate | Select-Object -Skip 1)
            $version = & $exe @rest --version 2>$null
            if ($LASTEXITCODE -eq 0 -and "$version" -match 'Python 3') { $script:Python = $candidate; break }
        }
        if ($script:Python.Count -eq 0) { throw 'no Python 3' }
    }
    $exe = $script:Python[0]
    $rest = @($script:Python | Select-Object -Skip 1)
    & $exe @rest @args
}

function Initialize-Toolchain {
    param([switch]$Portable, [switch]$AcceptMsvcLicense)
    $script:ToolchainDir = Rooted 'private/toolchain'

    if ($Portable -or !(Get-Command git -ErrorAction SilentlyContinue)) {
        $git = Get-ToolchainArchive 'git' 'https://github.com/git-for-windows/git/releases/download/v2.56.1.windows.2/MinGit-2.56.1.2-64-bit.zip' 'E9A9CAD9BE796C049D2BF709AADB728D85615011675B8E0C67548BDA66F30D28' 'cmd/git.exe'
        $env:PATH = "$git\cmd;$env:PATH"
        Write-Host 'Git: portable MinGit 2.56.1'
    } else { Write-Host "Git: $((Get-Command git).Source)" }

    $script:Python = $null
    if (!$Portable) { try { Invoke-Python --version | Out-Null } catch { $script:Python = $null } }
    if (!$script:Python) {
        $python = Get-ToolchainArchive 'python' 'https://www.python.org/ftp/python/3.14.10/python-3.14.10-embed-amd64.zip' '90905E64A840557D8C1BC4F5B74DB3D7EE85E3FFB217611CAC1C7813ACEA4159' 'python.exe'
        $script:Python = @("$python\python.exe")
        Write-Host 'Python: portable Python 3.14.10'
    } else { Write-Host "Python: $($script:Python -join ' ')" }

    $script:Hactool = Join-Path (Get-ToolchainArchive 'hactool' 'https://github.com/SciresM/hactool/releases/download/1.4.0/hactool-1.4.0-win.zip' '36E9A221C8A7949C86ADA9388EB703C90663AEDFE9F65B6032429614C5E1ABE8' 'hactool.exe') 'hactool.exe'
    Write-Host 'hactool: 1.4.0'

    # A C/C++ compiler and linker: Rust links with Microsoft's linker, and a few crates compile C.
    $vs = if ($Portable) { $null } else { Find-VisualStudio }
    if ($vs) {
        Write-Host "C++ compiler: Visual Studio at $vs"
    } else {
        $msvc = Join-Path $script:ToolchainDir 'msvc'
        $licence = @()
        if ($AcceptMsvcLicense) { $licence += '--accept-license' }
        $script:ToolchainUsed = $true
        Checked { Invoke-Python tools/portable_msvc.py $msvc @licence } 'Getting the C++ compiler'
        $paths = Get-Content -Raw -LiteralPath (Join-Path $msvc 'env.json') | ConvertFrom-Json
        function Under-Msvc($list) { @($list | ForEach-Object { [IO.Path]::GetFullPath((Join-Path $msvc $_)) }) }
        $env:PATH = ((Under-Msvc $paths.PATH) -join ';') + ";$env:PATH"
        $env:INCLUDE = (Under-Msvc $paths.INCLUDE) -join ';'
        $env:LIB = (Under-Msvc $paths.LIB) -join ';'
        $env:WindowsSdkDir = (Under-Msvc $paths.WindowsSdkDir)[0] + '\'
        $env:WindowsSDKVersion = $paths.WindowsSDKVersion + '\'
        $link = (Get-Command link.exe -ErrorAction Stop).Source
        $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = $link
        $env:CC = 'cl'
        $env:CXX = 'cl'
        Write-Host 'C++ compiler: portable MSVC (no Visual Studio found)'
    }

    # Rust, pinned to the version the port is tested with.
    if (!$Portable -and (Get-Command cargo -ErrorAction SilentlyContinue)) {
        Write-Host "Rust: $((Get-Command cargo).Source)"
    } else {
        $rust = Join-Path $script:ToolchainDir 'rust'
        $env:RUSTUP_HOME = Join-Path $rust 'rustup'
        $env:CARGO_HOME = Join-Path $rust 'cargo'
        $cargo = Join-Path $env:CARGO_HOME 'bin\cargo.exe'
        if (!(Test-Path -LiteralPath $cargo)) {
            New-Item -ItemType Directory -Force $rust | Out-Null
            $script:ToolchainUsed = $true
            $init = Get-Pinned 'https://static.rust-lang.org/rustup/archive/1.29.3/x86_64-pc-windows-msvc/rustup-init.exe' (Join-Path $rust 'rustup-init.exe') '38027D51D69A5D05493627A0634DBEA52D6CD793C8F072D2373D3F4163EEC7DB'
            Checked { & $init -y --no-modify-path --profile minimal --default-toolchain 1.100.1 } 'Installing Rust (portable)'
        }
        $script:ToolchainUsed = $true
        $env:PATH = "$(Join-Path $env:CARGO_HOME 'bin');$env:PATH"
        Write-Host 'Rust: portable 1.100.1'
    }
}

# Deletes the portable tools again.
function Remove-Toolchain {
    if (!$script:ToolchainUsed -or !(Test-Path -LiteralPath $script:ToolchainDir)) { return }
    Write-Host "Removing the portable build tools ($script:ToolchainDir)"
    $prefix = $script:ToolchainDir.TrimEnd('\') + '\'
    Get-Process -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -and $_.Path.StartsWith($prefix, [StringComparison]::OrdinalIgnoreCase) } |
        ForEach-Object { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue; $_.WaitForExit(5000) | Out-Null }
    Remove-Item -Recurse -Force -LiteralPath $script:ToolchainDir
}
