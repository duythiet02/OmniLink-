# OmniLink — prerequisite checker (read-only).
# Prints what is installed and what is missing. It never installs anything.
# Usage:
#   powershell -ExecutionPolicy Bypass -File scripts/prereqs.ps1
#   powershell -ExecutionPolicy Bypass -File scripts/prereqs.ps1 -Strict
# -Strict exits 1 when a required tool for milestone M0 is missing.

param([switch]$Strict)

$ErrorActionPreference = 'Continue'
$missing = @()
$optionalMissing = @()
$isWindows = ($env:OS -eq 'Windows_NT')

function Has([string]$name) {
    return [bool](Get-Command $name -ErrorAction SilentlyContinue)
}

function Show([string]$name, [bool]$ok, [bool]$required, [string]$hint) {
    if ($ok) {
        $status = 'OK'
    } elseif ($required) {
        $status = 'THIEU'
    } else {
        $status = 'tuy chon'
    }
    Write-Host ("{0,-30} {1,-10} {2}" -f $name, $status, $hint)
    if (-not $ok) {
        if ($required) { $script:missing += $name } else { $script:optionalMissing += $name }
    }
}

Write-Host ""
Write-Host "== OmniLink prerequisites ==" -ForegroundColor Cyan
Write-Host ("OS: {0}" -f $(if ($isWindows) { 'Windows' } else { $env:OS }))
Write-Host ""

# --- Required for M0 ---
Show 'git'   (Has 'git')   $true  'repo, commit, Antigravity repo root'
Show 'rustc' (Has 'rustc') $true  'install via rustup'
Show 'cargo' (Has 'cargo') $true  'install via rustup'

$rustfmt = $false
if (Has 'rustfmt') { $rustfmt = $true }
elseif (Has 'cargo') {
    & cargo fmt --version *> $null
    if ($LASTEXITCODE -eq 0) { $rustfmt = $true }
}
Show 'rustfmt' $rustfmt $true 'rustup component add rustfmt'

$clippy = $false
if (Has 'clippy-driver') { $clippy = $true }
elseif (Has 'cargo') {
    & cargo clippy --version *> $null
    if ($LASTEXITCODE -eq 0) { $clippy = $true }
}
Show 'clippy' $clippy $true 'rustup component add clippy'

Show 'node' (Has 'node') $true 'Node.js 22+ (24 LTS)'
Show 'pnpm' (Has 'pnpm') $true 'npm install -g pnpm@10'

if ($isWindows) {
    $vs = $false
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (Test-Path -LiteralPath $vswhere) {
        $vsPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
        if ($vsPath) { $vs = $true }
    }
    Show 'VS Build Tools (C++)' $vs $true 'VCTools workload + Windows SDK'

    $wvKeys = @(
        'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}',
        'HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}',
        'HKCU:\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
    )
    $wv = $false
    foreach ($k in $wvKeys) {
        if (Test-Path -LiteralPath $k) { $wv = $true; break }
    }
    Show 'WebView2 Runtime' $wv $true 'Tauri (Win11 usually preinstalled)'
}

# --- Optional / later milestones ---
Show 'tauri CLI (global)' (Has 'tauri') $false 'not required: add @tauri-apps/cli to app/'
Show 'ffmpeg' (Has 'ffmpeg') $false 'M4 hardware encode + dev'
Show 'java' (Has 'java') $false 'M6 Android (JDK 17)'
Show 'adb' (Has 'adb') $false 'M6 Android (SDK platform-tools)'
if (-not $isWindows) {
    Show 'pkg-config' (Has 'pkg-config') $false 'Linux Tauri deps'
    Show 'clang' (Has 'clang') $false 'Linux/macOS FFI'
}

Write-Host ""
if (Has 'rustc') { Write-Host ("rustc : {0}" -f (& rustc --version)) }
if (Has 'cargo') { Write-Host ("cargo : {0}" -f (& cargo --version)) }
if (Has 'node')  { Write-Host ("node  : {0}" -f (& node --version)) }
if (Has 'pnpm')  { Write-Host ("pnpm  : {0}" -f (& pnpm --version)) }
if (Has 'git')   { Write-Host ("git   : {0}" -f (& git --version)) }

Write-Host ""
if ($missing.Count -gt 0) {
    Write-Host "Thieu cong cu bat buoc: $($missing -join ', ')" -ForegroundColor Red
    Write-Host "Xem KICKOFF.md muc 1.3 de cai dat (script nay KHONG tu cai)." -ForegroundColor Yellow
} else {
    Write-Host "Du cong cu bat buoc cho M0." -ForegroundColor Green
}

if ($optionalMissing.Count -gt 0) {
    Write-Host "Tuy chon con thieu (cho milestone sau): $($optionalMissing -join ', ')" -ForegroundColor DarkYellow
}

if ($Strict -and $missing.Count -gt 0) { exit 1 }
exit 0
