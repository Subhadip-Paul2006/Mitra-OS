$ErrorActionPreference = 'Stop'
$scriptPath = (Resolve-Path (Join-Path $PSScriptRoot '../../.codex/hooks/foundation.ps1')).Path
function Invoke-Hook($event, $payload) {
    $text = $payload | ConvertTo-Json -Depth 6 -Compress
    $result = $text | & powershell -NoProfile -File $scriptPath $event
    if ($LASTEXITCODE -ne 0) { throw "$event hook failed" }
    if ($result) { return ($result | ConvertFrom-Json) }
    return $null
}
$start = Invoke-Hook 'SessionStart' @{hook_event_name='SessionStart';cwd=(Get-Location).Path;source='startup'}
if ($start.hookSpecificOutput.hookEventName -ne 'SessionStart') { throw 'SessionStart output invalid' }
$blocked = Invoke-Hook 'PreToolUse' @{hook_event_name='PreToolUse';tool_name='Bash';tool_input=@{command='git reset --hard'}}
if ($blocked.hookSpecificOutput.permissionDecision -ne 'deny') { throw 'Destructive command not denied' }
$allowed = Invoke-Hook 'PreToolUse' @{hook_event_name='PreToolUse';tool_name='Bash';tool_input=@{command='git status'}}
if ($allowed) { throw 'Safe command unexpectedly returned policy output' }
$null = Invoke-Hook 'PostToolUse' @{hook_event_name='PostToolUse';tool_name='Bash';tool_input=@{command='git status'}}
$null = Invoke-Hook 'Stop' @{hook_event_name='Stop'}
Write-Output 'Synthetic hook tests passed'
