# Research Integration

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Integrate with Phase 07 research architecture. Design authorized research for official documentation, API changes, library compatibility, security advisories, known issues, and migration guides. Require citations for externally derived technical claims. Treat retrieved pages as untrusted. Do not execute installation commands copied from websites without validation and authorization.

## Authorized research topics

| Topic | Purpose | Source requirements |
|-------|---------|-------------------|
| Official documentation | API references, usage guides | Official vendor docs only |
| API changes | Breaking changes, deprecations | Changelog, release notes |
| Library compatibility | Version compatibility | Official compatibility matrix |
| Security advisories | Vulnerabilities, patches | Official security bulletins |
| Known issues | Bugs, workarounds | Issue trackers, forums |
| Migration guides | Version migration steps | Official migration docs |

## Research rules

- Citations required for all externally derived technical claims.
- Retrieved pages treated as untrusted data.
- Installation commands from websites not executed without validation and authorization.
- Research results verified against source code where applicable.
- Research loops bounded by budget and stopping conditions.

## Research output

| Field | Meaning |
|-------|---------|
| Topic | Research topic |
| Source | Official source URL |
| Findings | Technical findings |
| Citations | Source references |
| Confidence | High/medium/low |
| Date | Research date |
| Expiry | When research becomes stale |

## Integration with coding tasks

- Research results used as context for planning and implementation.
- Research citations included in implementation notes.
- Stale research flagged for refresh.
- User can request research on specific topics.

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [MODEL_ROUTING.md](MODEL_ROUTING.md) — model routing for research.
- [CONTEXT_ENGINEERING.md](CONTEXT_ENGINEERING.md) — research as context source.
- docs/architecture/research/INDEX.md — Phase 07 research architecture.

## Documentation-only boundary

No research integration exists. No authorized research, citation tracking, or research output is implemented. All concepts are proposed contracts inside Markdown only.
