# Developer CLI

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Design the future `mitra` CLI as an interface to shared Mitra Core services, not a second independent agent runtime. Proposed command names only; no CLI is implemented.

## Proposed CLI commands

| Command | Description | Risk level |
|---------|-------------|------------|
| `mitra code` | Start a coding task | Level 1 |
| `mitra code inspect` | Inspect repository structure | Level 0 |
| `mitra code plan` | Generate implementation plan | Level 1 |
| `mitra code run` | Execute approved plan | Level 2 |
| `mitra code status` | Show session status | Level 0 |
| `mitra code diff` | Show pending changes | Level 0 |
| `mitra code test` | Run tests | Level 1 |
| `mitra code cancel` | Cancel active session | Level 1 |
| `mitra code resume` | Resume paused session | Level 1 |
| `mitra code history` | Show session history | Level 0 |
| `mitra code permissions` | Show granted permissions | Level 0 |

## CLI design

| Aspect | Specification |
|--------|---------------|
| CLI parsing | Standard argument parsing |
| Help | `--help` for all commands |
| Configuration | Workspace selection, profile, preferences |
| Workspace selection | `--workspace <path>` or interactive |
| Interactive mode | Prompts for approval, plan review |
| Noninteractive mode | Script-friendly; requires pre-approved plan |
| Exit codes | 0 success, 1 error, 2 approval required, 3 cancelled |
| Structured output | JSON for programmatic consumption |
| Streaming output | Progress updates during execution |
| Approval prompts | Interactive approval for consequential actions |
| Error handling | Structured error messages with suggestions |

## CLI as interface to shared services

- CLI delegates to Mitra Core services (session manager, permission gateway, etc.).
- CLI does not implement independent agent runtime.
- CLI does not duplicate existing task, model, permission, or persistence systems.
- All CLI commands map to documented subsystem operations.

## Approval prompts

- Consequential actions (file edits, commits, pushes) require interactive approval.
- Noninteractive mode: approval must be pre-configured or command fails.
- Approval prompts show: action, scope, risk level, affected files.
- User can approve, reject, or modify scope.

## Exit codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | General error |
| 2 | Approval required (interactive) |
| 3 | Cancelled by user |
| 4 | Permission denied |
| 5 | Validation failure |

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [PROJECT_INSTRUCTIONS.md](PROJECT_INSTRUCTIONS.md) — project-level instructions.
- [MODEL_ROUTING.md](MODEL_ROUTING.md) — model gateway integration.
- docs/security/PERMISSION_MODEL.md — permission gate.

## Documentation-only boundary

No CLI exists. No command parsing, approval prompts, or structured output is implemented. All commands are proposed names inside Markdown only.
