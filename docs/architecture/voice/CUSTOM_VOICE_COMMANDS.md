# Custom Voice Command Architecture

**Status: PROPOSED; documentation only; no custom command system implemented.**
**Execution mode: documentation only.**

## Purpose

Define user-configurable voice commands: trigger phrases, target capabilities, parameters, permissions, confirmation policy, offline eligibility, execution constraints, matching strategies, conflict detection, registration, editing, deletion, and validation.

## Supported custom command examples

| Command | Trigger phrase | Target capability |
|---------|---------------|-------------------|
| Open coding workspace | "Open my coding workspace" | IDE / project launcher |
| Start study mode | "Start study mode" | Focus mode + app launcher |
| Open today's schedule | "Open today's schedule" | Calendar |
| Start gaming mode | "Start gaming mode" | Game mode + resource profile |
| Stop background research | "Stop background research" | Task cancellation |
| Open project folder | "Open my project folder" | File explorer |
| Morning briefing | "Run my morning briefing" | Calendar + news + weather |

## Command configuration fields (TOML example)

```toml
[[voice_commands]]
id = "open_coding_workspace"
display_name = "Open coding workspace"
trigger_phrases = ["open my coding workspace", "start coding"]
supported_languages = ["en"]
target_capability = "ide_launcher"
parameters = []
required_permissions = ["app_launch"]
confirmation_policy = "none"
offline_eligible = true
execution_constraints = ["local_only"]
enabled = true
```

## Matching strategies

| Strategy | Description | Risk |
|----------|-------------|------|
| Exact matching | Phrase must match exactly | Low false positives, high false negatives |
| Phrase aliases | Multiple trigger phrases per command | Moderate |
| Parameter extraction | Extract variables from phrase | Moderate |
| Safe fuzzy matching | Levenshtein distance with threshold | Higher false positives |
| Command conflict detection | Detect overlapping phrases | Prevents ambiguity |
| Command priority | Resolve conflicts by priority | Deterministic |

## Voice command matching pipeline

```mermaid
flowchart TD
    Transcript[STT transcript]
    Normalize[Normalize text]
    Exact{Exact match?}
    Alias{Alias match?}
    Fuzzy{Safe fuzzy match?}
    Extract[Parameter extraction]
    Conflict{Command conflict?}
    Priority[Resolve by priority]
    Perm{Permission check?}
    Confirm{User confirmation?}
    Execute[Execute via permission gateway]
    Reject[Reject / ask clarification]

    Transcript --> Normalize
    Normalize --> Exact
    Exact -- Yes --> Extract
    Exact -- No --> Alias
    Alias -- Yes --> Extract
    Alias -- No --> Fuzzy
    Fuzzy -- Yes --> Extract
    Fuzzy -- No --> Reject
    Extract --> Conflict
    Conflict -- Yes --> Priority
    Conflict -- No --> Perm
    Priority --> Perm
    Perm -- No --> Reject
    Perm -- Yes --> Confirm
    Confirm -- No --> Reject
    Confirm -- Yes --> Execute
```

## Ambiguous command resolution

```mermaid
sequenceDiagram
    participant User
    participant STT as Speech recognition
    participant Matcher as Command matcher
    participant UserUI as User UI
    participant Perm as Permission gateway

    STT->>Matcher: transcript
    Matcher-->>UserUI: multiple matches
    UserUI->>User: "Did you mean X or Y?"
    User->>UserUI: selection
    UserUI->>Matcher: chosen command
    Matcher->>Perm: check permissions
    Perm-->>Matcher: authorized
    Matcher->>Perm: execute
```

## Permission-controlled execution

```mermaid
sequenceDiagram
    participant Matcher as Command matcher
    participant Perm as Permission gateway
    participant Target as Target capability

    Matcher->>Perm: command + required permissions
    Perm-->>Matcher: authorized / denied
    alt authorized
        Matcher->>Target: execute command
    else denied
        Matcher->>Matcher: request user confirmation or reject
    end
```

## Safety rules

- No arbitrary shell execution merely because a spoken phrase matches a custom command.
- All consequential operations pass through the permission gateway.
- Command registration, editing, and deletion require user action.
- Commands are validated at registration time (trigger phrase uniqueness, target capability existence).

## Documentation-only boundary

No command registry, no matching engine, no TOML parser integration. All interfaces are illustrative Rust trait sketches inside Markdown only.