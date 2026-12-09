param([Parameter(Mandatory=$true)][ValidateSet('SessionStart','PreToolUse','PostToolUse','Stop')][string]$Event)
$ErrorActionPreference = 'Stop'
try {
    $inputText = [Console]::In.ReadToEnd()
    $payload = $inputText | ConvertFrom-Json -ErrorAction Stop
    if ($payload.hook_event_name -ne $Event) { throw 'Hook event mismatch' }
    $root = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
    switch ($Event) {
        'SessionStart' {
            $phase = Join-Path $root 'docs/roadmap/CURRENT_PHASE.md'
            $phaseLine = if (Test-Path $phase) { (Get-Content $phase | Select-Object -First 3) -join ' ' } else { 'Phase status missing' }
            $graph = if (Test-Path (Join-Path $root 'graphify-out/graph.json')) { 'present' } else { 'absent' }
            $context = "Mitra root: $root. $phaseLine Graphify graph: $graph. Verify graph claims in source."
            @{hookSpecificOutput=@{hookEventName='SessionStart';additionalContext=$context}} | ConvertTo-Json -Depth 5 -Compress
        }
        'PreToolUse' {
            $command = [string]$payload.tool_input.command
            $dangerous = '(?i)(git\s+push\s+--force|git\s+reset\s+--hard|Remove-Item\b[^\r\n]*-Recurse|\brm\s+-rf\b|\bformat(?:\.com)?\s+[A-Z]:)'
            if ($payload.tool_name -eq 'Bash' -and $command -match $dangerous) {
                @{hookSpecificOutput=@{hookEventName='PreToolUse';permissionDecision='deny';permissionDecisionReason='Potentially destructive command requires manual review.'}} | ConvertTo-Json -Depth 5 -Compress
            }
        }
        'PostToolUse' {
            if ($payload.tool_name -eq 'apply_patch') {
                $out = Join-Path $root 'graphify-out'
                if (Test-Path $out) { New-Item -ItemType File -Path (Join-Path $out '.needs_update') -Force | Out-Null }
            }
        }
        'Stop' {
            $stale = Test-Path (Join-Path $root 'graphify-out/.needs_update')
            if ($stale) {
                @{systemMessage='Graphify may be stale; run scripts/graphify-refresh.ps1 after relevant architecture changes.'} | ConvertTo-Json -Compress
            }
        }
    }
} catch {
    [Console]::Error.WriteLine('Foundation hook failed to parse or execute.')
    exit 1
}
