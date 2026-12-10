# OmniLink — local check script.
# Runs whatever toolchains are available; fails only on real check failures.
#
# Usage:
#   powershell -ExecutionPolicy Bypass -File scripts/check.ps1
#   powershell -ExecutionPolicy Bypass -File scripts/check.ps1 -Strict
#
# -Strict is the milestone gate: it fails when a required toolchain or the
# expected M0 files (Cargo.toml, app/package.json) are missing.

param([switch]$Strict)

$ErrorActionPreference = 'Continue'
$script:failed = @()
$script:ran = @()
$script:prereqErrors = @()

function Have($name) { return [bool](Get-Command $name -ErrorAction SilentlyContinue) }

function Need($name) {
    if (Have $name) { return $true }
    $script:prereqErrors += $name
    return $false
}

function Step($label, [scriptblock]$block) {
    Write-Host ""
    Write-Host "== $label ==" -ForegroundColor Cyan
    & $block
    if ($LASTEXITCODE -ne 0) {
        $script:failed += $label
        Write-Host "FAILED: $label" -ForegroundColor Red
    } else {
        $script:ran += $label
        Write-Host "OK: $label" -ForegroundColor Green
    }
}

Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    if ($Strict) {
        Write-Host ""
        Write-Host "== strict prerequisites ==" -ForegroundColor Cyan
        Need 'cargo' | Out-Null
        Need 'node'  | Out-Null
        Need 'pnpm'  | Out-Null
        if (-not (Test-Path 'Cargo.toml'))     { $script:prereqErrors += 'Cargo.toml' }
        if (-not (Test-Path 'app/package.json')) { $script:prereqErrors += 'app/package.json' }
        if ($script:prereqErrors.Count -gt 0) {
            Write-Host "Thieu: $($script:prereqErrors -join ', ')" -ForegroundColor Red
            Write-Host "Strict mode: day la FAIL, khong phai skip. Xem KICKOFF.md muc 1 va 4.1." -ForegroundColor Yellow
            $script:failed += 'strict prerequisites'
        } else {
            Write-Host "Du dieu kien strict." -ForegroundColor Green
        }
    }

    if (Have 'cargo') {
        if (Test-Path 'Cargo.toml') {
            Step 'cargo fmt --check' { cargo fmt --all -- --check }
            Step 'cargo clippy'      { cargo clippy --workspace --all-targets -- -D warnings }
            Step 'cargo test'        { cargo test --workspace }
        } elseif ($Strict) {
            Write-Host "cargo found but Cargo.toml missing (M0 not done)." -ForegroundColor Red
        } else {
            Write-Host "cargo found, no Cargo.toml yet (M0 not started)." -ForegroundColor Yellow
        }
    } else {
        Write-Host "cargo not found; skipping Rust checks." -ForegroundColor Yellow
    }

    if (Have 'pnpm') {
        if (Test-Path 'app/package.json') {
            Step 'pnpm lint' { pnpm -C app lint }
            Step 'pnpm test' { pnpm -C app test }
            Step 'pnpm build' { pnpm -C app build }
        } elseif ($Strict) {
            Write-Host "pnpm found but app/package.json missing (M0 not done)." -ForegroundColor Red
        } else {
            Write-Host "pnpm found, no app/package.json yet." -ForegroundColor Yellow
        }
    } else {
        Write-Host "pnpm not found; skipping JS checks." -ForegroundColor Yellow
    }

    if (Have 'node') {
        if (Test-Path 'scripts/check-agent-config.mjs') {
            Step 'agent config (Antigravity)' { node scripts/check-agent-config.mjs }
        }
    } else {
        Write-Host "node not found; skipping Antigravity config check." -ForegroundColor Yellow
    }
} finally {
    Pop-Location
}

Write-Host ""
Write-Host "----------------------------------------"
Write-Host "Mode         : $(if ($Strict) { 'strict (milestone gate)' } else { 'advisory' })"
Write-Host "Checks run   : $($ran.Count)"
Write-Host "Checks failed: $($failed.Count)"
if ($failed.Count -gt 0) {
    Write-Host "Failed: $($failed -join ', ')" -ForegroundColor Red
    exit 1
}
Write-Host "All available checks passed." -ForegroundColor Green
exit 0
