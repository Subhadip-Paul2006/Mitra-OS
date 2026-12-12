# Controlled Command Execution

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Design a command execution broker for Mitra Code. Evaluates Windows process isolation options: Job Objects, AppContainer, Windows Sandbox, Hyper-V isolation, container-based execution. Does not claim Job Objects alone provide a complete security sandbox.

## Windows isolation options evaluated

| Option | Isolation level | Notes |
|--------|----------------|-------|
| Plain process | None | No isolation; not recommended |
| Windows Job Objects | Process grouping | CPU/memory limits; not a complete sandbox |
| AppContainer | Moderate | UWP-style sandbox; limited Win32 API |
| Windows Sandbox | High | Lightweight VM; slower startup |
| Hyper-V isolation | Highest | Full VM isolation; heavy |
| Container-based | Moderate | Docker/WSL2; not mandatory for end users |

Job Objects alone do not provide a complete security sandbox. They limit resources but do not isolate file system, network, or registry access.

## Command execution broker design

| Component | Responsibility |
|-----------|----------------|
| Command allowlist | Only approved commands may execute |
| Argument validation | Arguments validated against schema |
| Working directory restrictions | Restricted to workspace root |
| Environment filtering | Sensitive vars removed; only allowed vars passed |
| Secret redaction | Secrets redacted from command line and output |
| Process timeouts | Per-command timeout; killed on expiry |
| CPU limits | Per-process CPU ceiling |
| Memory limits | Per-process memory ceiling |
| Disk limits | Per-process disk usage ceiling |
| Network permissions | Per-command network allow/deny |
| Child-process containment | Child processes contained within job |
| Cancellation | Cancel command and process tree |
| Process-tree termination | Kill entire process tree on cancel |

## Command allowlist

| Command | Allowed arguments | Notes |
|---------|-------------------|-------|
| `cargo` | build, test, check, clippy, fmt | Rust toolchain |
| `rustc` | --version, --edition | Rust compiler |
| `git` | status, branch, diff, log, show | Read-only Git |
| `dotnet` | build, test | .NET (if installed) |
| `python` | -m pytest, -m unittest | Python (if installed) |
| `node` | --version | Node.js (if installed) |
| `npm` | test, run | Node package manager |

Command allowlist is per-workspace configurable. Commands not on the allowlist are rejected.

## Argument validation

- Arguments validated against command-specific schema.
- Shell metacharacters rejected (`;`, `&`, `|`, `` ` ``, `$()`, etc.).
- Path arguments validated to be within workspace.
- No arbitrary shell execution.

## Working directory restrictions

- Command working directory restricted to registered workspace root.
- Absolute paths outside workspace rejected.
- Relative paths resolved against workspace root.

## Environment filtering

- `PATH` filtered to workspace-allowed directories.
- `HOME`, `USERPROFILE` restricted.
- Credential environment variables removed.
- Only allowlisted environment variables passed to child process.

## Secret redaction

- Secrets detected in command line and redacted from output.
- Patterns: API keys, tokens, passwords, connection strings.
- Redaction applied to stdout, stderr, and logs.

## Process timeouts

- Per-command timeout configurable (default 300s).
- Command killed on timeout.
- Child processes in process tree also killed.
- Timeout recorded in audit log.

## Resource limits

| Limit | Ultra Lite | Balanced | Performance |
|-------|------------|----------|-------------|
| CPU per process | 25% | 50% | 100% |
| Memory per process | 512 MB | 2 GB | 4 GB |
| Disk per command | 1 GB | 5 GB | 10 GB |
| Process timeout | 60s | 300s | 600s |

All resource limits UNBENCHMARKED.

## Network permissions

- Network access denied by default.
- Per-command network allowlist (e.g., package registry for `cargo build`).
- Network access logged and audited.

## Cancellation

- Cancel command: SIGTERM equivalent on Windows.
- Process tree terminated: all child processes killed.
- Cancellation recorded in audit log.
- Partial results preserved where possible.

## Security boundaries

- Windows Job Objects alone do not provide complete sandbox.
- AppContainer or Windows Sandbox recommended for higher isolation.
- Command execution broker is the final authority; no model may bypass it.
- No automatic command execution without approval.
- No arbitrary shell execution.

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [BUILD_AND_TEST.md](BUILD_AND_TEST.md) — build and test coordination.
- docs/security/PERMISSION_MODEL.md — permission gate.
- docs/architecture/runtime/WINDOWS_PROCESS_MODEL.md — Windows process constraints.

## Documentation-only boundary

No controlled command runner exists. No command allowlist, argument validation, process isolation, or resource limits are implemented. All concepts are proposed contracts inside Markdown only.
