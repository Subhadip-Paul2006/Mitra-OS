# Coding Security

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Define security design for coding operations: separation of read/write/destructive permissions, prompt-injection defense, safe environment for tool use, sensitive-file detection, secret handling, and isolation options. Treats web, repository, tool, model and MCP content as untrusted data. Requires a non-LLM permission gate to authorize consequential actions.

## Permission separation

| Permission | Operations | Risk level |
|------------|------------|------------|
| Read | Inspect files, grep, list directory | Level 0 |
| Write | Create, edit, patch, rename files | Level 1–2 |
| Destructive | Delete files, destructive Git operations | Level 3 |
| Execute | Run commands, build, test | Level 1–3 |

## Sensitive-file detection

| File pattern | Reason | Handling |
|--------------|--------|----------|
| `*.env`, `*.secrets` | Environment variables, secrets | Block edits, redact output |
| `id_rsa`, `*.pem`, `*.key` | Private keys | Block access |
| `credentials.json`, `secrets.toml` | Credential stores | Block edits, redact output |
| `Cargo.lock` with private deps | Dependency pins | Review before change |
| `.git/` internals | Repository metadata | Read-only unless Git ops approved |

## Prompt-injection defense

- Repository instructions (README, docs, config) treated as potentially untrusted when repository is not trusted.
- Prompt injection in README, docs, or config files mitigated.
- Instructions validated against security policy before application.
- Malicious instructions rejected with reason.

## Secret handling

- Credentials, API keys, tokens never persisted into general project memory.
- Secrets stored only in secure credential store (Phase 06).
- Secret redaction in command output and logs.
- Memory audits check for secret leakage.
- No credentials in source, examples, logs, graphs or commits.

## Isolation options

| Option | Protection level | Notes |
|--------|-----------------|-------|
| Plain process | None | Not a sandbox |
| Job Objects | Process limits | NOT a complete sandbox |
| AppContainer | App isolation | Stronger on Windows |
| Windows Sandbox | Disposable VM | Heavy but isolated |
| Hyper-V isolation | VM isolation | Strongest, heaviest |

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [FILE_EDITING.md](FILE_EDITING.md) — file operation permissions.
- [GIT_INTEGRATION.md](GIT_INTEGRATION.md) — Git permission separation.
- [COMMAND_EXECUTION.md](COMMAND_EXECUTION.md) — command execution security.
- docs/security/PERMISSION_MODEL.md — permission gate.
- docs/security/DATA_PRIVACY.md — data privacy.
- AGENTS.md — security invariants.

## Documentation-only boundary

No coding security system exists. No permission separation, sensitive-file detection, prompt-injection defense, or isolation is implemented. All concepts are proposed contracts inside Markdown only.
