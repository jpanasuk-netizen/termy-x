# Install the one Termy app: terminal, Termy X, and Ignition in termy.exe.
# Replaces the separate Termy XL, TermyXUnified, and ignition program folders.
# Does not delete settings. The first launch copies Ignition and Termy XL
# data into %APPDATA%\termy\ignition.
param(
    [string]$SourceDir = "",
    [string]$InstallDir = ""
)

$ErrorActionPreference = "Stop"

$binaryName = "termy.exe"
$cliName = "termy-cli.exe"
$xcliName = "termy-xcli.exe"

if (-not $InstallDir) {
    $InstallDir = Join-Path $env:LOCALAPPDATA "Programs\Termy"
}

function Normalize([string]$Path) {
    return [System.IO.Path]::GetFullPath($Path).TrimEnd('\')
}

if (-not $SourceDir) {
    $repoRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..")
    $candidates = @(
        (Join-Path $repoRoot "target\x86_64-pc-windows-msvc\release"),
        (Join-Path $repoRoot "target\release")
    )
    foreach ($candidate in $candidates) {
        if (Test-Path (Join-Path $candidate $binaryName)) {
            $SourceDir = $candidate
            break
        }
    }
}
if (-not $SourceDir) {
    throw "Pass -SourceDir pointing at the folder that contains $binaryName. Build it with: cargo build --release -p termy --target x86_64-pc-windows-msvc"
}

$sourceExe = Join-Path $SourceDir $binaryName
if (-not (Test-Path $sourceExe)) {
    throw "Missing $sourceExe"
}
if ([System.IO.Path]::GetFileName($sourceExe) -eq "x.exe") {
    throw "Refusing to install a file named x.exe"
}

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null

function Copy-Binary([string]$Name) {
    $from = Join-Path $SourceDir $Name
    if (-not (Test-Path $from)) {
        Write-Output "skip $Name (not in $SourceDir)"
        return
    }
    $to = Join-Path $InstallDir $Name
    Copy-Item -Force $from $to
    Write-Output "installed $to"
}

Copy-Binary $binaryName
Copy-Binary $cliName
Copy-Binary $xcliName

$target = Join-Path $InstallDir $binaryName
$shell = New-Object -ComObject WScript.Shell
$shortcutDirs = @(
    [Environment]::GetFolderPath("Desktop"),
    (Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs")
)
foreach ($root in @($env:OneDrive, $env:OneDriveConsumer, (Join-Path $env:USERPROFILE "OneDrive"))) {
    if (-not $root) { continue }
    $oneDriveDesktop = Join-Path $root "Desktop"
    if (Test-Path $oneDriveDesktop) {
        $shortcutDirs += $oneDriveDesktop
    }
}
$shortcutDirs = $shortcutDirs | Select-Object -Unique

$link = Join-Path ([Environment]::GetFolderPath("Desktop")) "Termy.lnk"
$desktopDir = Split-Path $link
if (Test-Path $desktopDir) {
    $shortcut = $shell.CreateShortcut($link)
    $shortcut.TargetPath = $target
    $shortcut.WorkingDirectory = $InstallDir
    $shortcut.Description = "Termy"
    $shortcut.WindowStyle = 1
    $shortcut.Save()
    Write-Output "shortcut $link -> $target"
}
$startLink = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Termy.lnk"
$startDir = Split-Path $startLink
if (Test-Path $startDir) {
    $shortcut = $shell.CreateShortcut($startLink)
    $shortcut.TargetPath = $target
    $shortcut.WorkingDirectory = $InstallDir
    $shortcut.Description = "Termy"
    $shortcut.WindowStyle = 1
    $shortcut.Save()
    Write-Output "shortcut $startLink -> $target"
}

# Old product shortcuts. Settings folders are left for the app to copy.
$oldNames = @("Termy XL.lnk", "TermyXUnified.lnk", "Ignition.lnk", "Termy X.lnk")
foreach ($dir in $shortcutDirs) {
    if (-not (Test-Path $dir)) { continue }
    foreach ($name in $oldNames) {
        $path = Join-Path $dir $name
        if (Test-Path $path) {
            Remove-Item -LiteralPath $path -Force
            Write-Output "removed shortcut $path"
        }
    }
}

# Old install folders. Remove the program files, not a Chrome profile.
$oldDirs = @(
    (Join-Path $env:LOCALAPPDATA "Termy XL"),
    (Join-Path $env:LOCALAPPDATA "TermyXUnified"),
    (Join-Path $env:LOCALAPPDATA "ignition")
)
$oldExeNames = @(
    "trends_desk.exe", "termy-xl.exe", "termyxl.exe", "ignition.exe",
    "termy.exe", "termy-cli.exe", "termy-xcli.exe", "x.exe"
)
foreach ($dir in $oldDirs) {
    if (-not (Test-Path $dir)) { continue }
    foreach ($name in $oldExeNames) {
        $path = Join-Path $dir $name
        if (Test-Path $path) {
            Remove-Item -LiteralPath $path -Force
            Write-Output "removed $path"
        }
    }
}

Write-Output "Termy is $target"
Write-Output "It opens as the terminal. The X button opens Termy X. The Ign button docks Ignition."
Write-Output "Settings: %APPDATA%\termy  (Ignition data moves to %APPDATA%\termy\ignition on first launch)."
Write-Output "Sign in to X inside the app. This installer does not copy an account."
