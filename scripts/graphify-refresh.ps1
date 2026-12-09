$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
if (-not (Test-Path (Join-Path $root 'Cargo.toml'))) { throw 'Not a Mitra workspace' }
$graphify = Get-Command graphify -ErrorAction SilentlyContinue
if (-not $graphify) { Write-Error 'Official Graphify CLI is missing'; exit 2 }
Write-Output (& graphify --version)
$graph = Join-Path $root 'graphify-out/graph.json'
$stale = Join-Path $root 'graphify-out/.needs_update'
$stamp = Join-Path $root 'graphify-out/.last_refresh'
$changed = -not (Test-Path $graph)
if (-not $changed) {
    $built = if (Test-Path $stamp) { (Get-Item $stamp).LastWriteTimeUtc } else { (Get-Item $graph).LastWriteTimeUtc }
    $changed = [bool](Get-ChildItem -LiteralPath $root -Recurse -File -Include *.rs,*.md,*.toml,*.ps1,*.py,*.json |
        Where-Object { $_.FullName -notmatch '[\\/](target|graphify-out|\.git|\.venv)[\\/]' -and $_.LastWriteTimeUtc -gt $built } |
        Select-Object -First 1)
    foreach ($rule in @('.graphifyignore','.gitignore')) {
        if ((Get-Item (Join-Path $root $rule)).LastWriteTimeUtc -gt $built) { $changed = $true }
    }
}
if (-not $changed -and -not (Test-Path $stale)) { Write-Output 'Graph unchanged; refresh skipped'; exit 0 }
Push-Location $root
try {
    & graphify update .
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    New-Item -ItemType File -Path $stamp -Force | Out-Null
    if (Test-Path $stale) { Remove-Item -LiteralPath $stale }
} finally { Pop-Location }
