# Project Instructions and Skills

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Design support for project-level instructions, repository-specific conventions, coding style, test commands, architectural constraints, approved tools, specialized skills, agent role definitions, and session context. Define precedence between system security policy, user authorization, project instructions, agent skills, repository documentation, and external content.

## Supported project artifacts

| Artifact | Purpose | Trust level |
|----------|---------|-------------|
| Project instructions | Project-level conventions and constraints | Untrusted (verify) |
| Coding style | Style guide for generated code | Untrusted (verify) |
| Test commands | Project-specific test invocation | Untrusted (verify) |
| Architectural constraints | Architecture decisions and constraints | Untrusted (verify) |
| Approved tools | List of allowed tools for this project | Untrusted (verify) |
| Specialized skills | Agent role definitions for this project | Untrusted (verify) |
| Session context | Context from previous sessions | Untrusted (verify) |

## Precedence order

1. System security policy (highest — cannot be overridden)
2. User authorization (explicit user decisions)
3. Project instructions (project conventions)
4. Agent skills (role definitions)
5. Repository documentation (README, docs)
6. External content (lowest — always verified)

Project files must NOT override platform security policy.

## Trust model for repository instructions

- Repository instructions treated as potentially untrusted when repository is not trusted.
- Prompt injection in README, docs, or config files mitigated.
- Instructions validated against security policy before application.
- Malicious instructions rejected with reason.

## Project instruction fields

| Field | Meaning |
|-------|---------|
| Project name | Human-readable project name |
| Workspace root | Canonicalized path |
| Coding style | Style guide reference |
| Test commands | Commands to run tests |
| Build commands | Commands to build project |
| Approved tools | List of allowed tools |
| Architectural constraints | Constraints on implementation |
| Agent roles | Role definitions for this project |
| Session context | Context from previous sessions |

## Skill definitions

| Field | Meaning |
|-------|---------|
| Skill name | Human-readable skill name |
| Role | Agent role this skill applies to |
| Capabilities | What the skill enables |
| Constraints | What the skill restricts |
| Approval required | Whether skill use requires approval |

## Precedence example

| Scenario | Winning policy |
|----------|---------------|
| Project says "allow network" but security says "deny network" | Security wins |
| User says "approve this commit" but project says "no commits" | User wins |
| Project says "use Rust 2021 edition" and security allows | Project applies |
| Agent skill says "delete all files" but security says "deny delete" | Security wins |

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [DEVELOPER_CLI.md](DEVELOPER_CLI.md) — CLI configuration.
- [MODEL_ROUTING.md](MODEL_ROUTING.md) — model routing.
- docs/security/PERMISSION_MODEL.md — permission gate.

## Documentation-only boundary

No project instructions system exists. No skill definitions, agent roles, or precedence enforcement is implemented. All concepts are proposed contracts inside Markdown only.
