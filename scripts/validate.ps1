$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
Push-Location $root
try {
    $checks = @(
        @('cargo','fmt','--all','--','--check'),
        @('cargo','check','--workspace','--all-targets'),
        @('cargo','clippy','--workspace','--all-targets','--','-D','warnings'),
        @('cargo','test','--workspace'),
        @('cargo','run','--quiet','-p','mitra','--','foundation-status'),
        @('python','scripts/validate_foundation.py'),
        @('powershell','-NoProfile','-File','tests/foundation/test_hooks.ps1')
    )
    foreach ($argsForCheck in $checks) {
        Write-Output "Running: $($argsForCheck -join ' ')"
        & $argsForCheck[0] $argsForCheck[1..($argsForCheck.Count-1)]
        if ($LASTEXITCODE -ne 0) { throw "Validation failed: $($argsForCheck -join ' ')" }
    }
} finally { Pop-Location }
