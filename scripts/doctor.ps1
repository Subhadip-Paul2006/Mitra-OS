$ErrorActionPreference = 'Continue'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
foreach ($tool in @('git','cargo','rustc','python','uv','graphify')) {
    $found = Get-Command $tool -ErrorAction SilentlyContinue
    if ($found) {
        $version = & $tool --version 2>&1 | Select-Object -First 1
        Write-Output "$tool : $version"
    } else { Write-Output "$tool : missing" }
}
foreach ($file in @('Cargo.toml','AGENTS.md','registry/subsystems.toml','registry/connectors.toml','registry/providers.toml','.codex/hooks.json')) {
    Write-Output "$file : $(if (Test-Path (Join-Path $root $file)) {'present'} else {'missing'})"
}
Write-Output "Graphify graph : $(if (Test-Path (Join-Path $root 'graphify-out/graph.json')) {'present'} else {'missing'})"
