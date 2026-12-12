# Technical Research

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design source-backed research for software projects: GitHub repositories, official technical documentation, API references, changelogs, release notes, issue trackers, pull requests, security advisories, dependency compatibility.

## Source type distinctions

| Source type | Description | Reliability |
|-------------|-------------|-------------|
| Repository documentation | README, docs in repo | Moderate; may be aspirational |
| Actual source code | Repository source files | High for implementation facts |
| Tests | Test files | High for behavior verification |
| Maintainer statements | Issues, PR comments, releases by maintainers | High for intent |
| User reports | User comments, discussions | Low; anecdotal |
| Released artifacts | Published packages, binaries | High for released features |

## Verification principle

Avoid claiming a feature exists solely because a README mentions it. Verify against actual source code, tests, or released artifacts where possible.

## Technical research workflow

```mermaid
flowchart TD
    Start[Technical research question] --> Identify[Identify repositories / docs]
    Identify --> ReadRepo[Read repository documentation]
    ReadRepo --> VerifySource[Verify against source code / tests]
    VerifySource --> CheckRelease[Check released artifacts]
    CheckRelease --> ReviewIssues[Review issues and advisories]
    ReviewIssues --> Synthesize[Synthesize source-backed findings]
    Synthesize --> Report[Technical report]
    ReadRepo -->|README only| Caution[Flag as unverified claim]
    Caution --> Report
```

## Research areas

- **GitHub repositories**: repository structure, README, source code, tests.
- **Official technical documentation**: API references, guides, tutorials.
- **Changelogs and release notes**: version history, breaking changes.
- **Issue trackers**: bugs, feature requests, maintainer responses.
- **Pull requests**: proposed changes, review discussions.
- **Security advisories**: vulnerabilities, patches, affected versions.
- **Dependency compatibility**: version compatibility, peer dependencies.

## Integration with coding subsystem

Integrates conceptually with the future autonomous coding subsystem (Phase 08+). Does not implement coding agents in Phase 07.

## Documentation-only boundary

No technical research engine, repository analyzer, or source verifier exists. All behavior is conceptual guidance inside Markdown only. No repositories are accessed.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
- [RESEARCH_PROFILES.md](RESEARCH_PROFILES.md) — technical research profile.
- [SEARCH_PROVIDERS.md](SEARCH_PROVIDERS.md) — GitHub search provider.
- [SOURCE_PROVENANCE.md](SOURCE_PROVENANCE.md) — source registry.
- [REPORT_GENERATION.md](REPORT_GENERATION.md) — technical reports.
