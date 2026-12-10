$ErrorActionPreference = 'Stop'
$required = @('git','cargo','rustc')
$optional = @('python','uv','graphify','cl')
foreach ($name in $required + $optional) {
    $command = Get-Command $name -ErrorAction SilentlyContinue
    $kind = if ($required -contains $name) { 'required' } else { 'optional' }
    if ($command) { Write-Output "$kind $name : found" }
    else { Write-Output "$kind $name : missing"; if ($required -contains $name) { $failed = $true } }
}
if ($failed) { exit 1 }
Write-Output 'No tooling was installed or security setting changed.'
