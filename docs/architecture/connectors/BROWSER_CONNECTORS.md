# Browser-Assisted Connectors

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define a controlled browser adapter for applications without suitable APIs. Evaluate existing Chrome/Edge sessions, browser automation frameworks, Obscura integration where appropriate, browser profile isolation, authentication boundaries, UI element targeting, and page state validation. Document prompt injection, malicious pages, credential leakage, navigation restrictions, SSRF protections, download safety, session expiration, and approval before external actions. Does not automatically bypass CAPTCHA, MFA or platform access restrictions. Detailed research/browser architecture remains Phase 07.

## Browser connector architecture

```mermaid
flowchart TB
    subgraph UI [Mitra Shell]
        BrowserUI[Browser connector UI]
    end

    subgraph BA [Browser Adapter]
        ProfileMgr[Browser profile manager]
        Session[Session handler]
        Target[UI element targeting]
        Validator[Page state validator]
    end

    subgraph Browser ["Chrome / Edge (isolated profile)"]
        Page[Web page]
    end

    BrowserUI --> BA
    BA --> ProfileMgr
    ProfileMgr --> Session
    Session --> Target
    Target --> Page
    Validator --> Page
    Page -->|"DOM (untrusted)"| Validator
```

## Evaluation

| Factor | Consideration |
|--------|---------------|
| Existing Chrome/Edge sessions | Reuse user profile; do not extract credentials |
| Browser automation frameworks | Evaluated; not adopted in this phase |
| Obscura integration | Where appropriate; Phase 07 detail |
| Browser profile isolation | Isolated profile per connector; no cross-profile leakage |
| Authentication boundaries | Existing session only; no credential injection |
| UI element targeting | Fragile; validate before action |
| Page state validation | Confirm page loaded and expected before interacting |

## Security boundaries

| Threat | Control |
|--------|---------|
| Prompt injection | Treat page content as untrusted; no automatic action on page text |
| Malicious pages | Navigation restrictions; allowlisted domains; user confirmation before external actions |
| Credential leakage | No credential extraction from browser profiles; no credential injection |
| Navigation restrictions | Allowlist; block navigation to sensitive/internal URLs |
| SSRF protections | Block requests to local/private IP ranges |
| Download safety | Scan downloads; user approval before download |
| Session expiration | Surface re-auth to user; no silent re-authentication |
| Approval before external actions | Explicit user approval for every navigation/action with side effects |

## CAPTCHA / MFA / access restrictions

- Does not automatically bypass CAPTCHA, MFA, or platform access restrictions.
- CAPTCHA/MFA encountered → surface to user; automation pauses.
- Platform access restrictions respected; no circumvention.

## Documentation-only boundary

No browser adapter, profile manager, session handler, UI targeting, or page validator exists. No browser automation, no page interaction, no credential handling. All behavior is conceptual guidance inside Markdown only.

## Cross-references

- [CONNECTOR_ARCHITECTURE.md](CONNECTOR_ARCHITECTURE.md) — universal connector framework.
- [CONNECTOR_TYPES.md](CONNECTOR_TYPES.md) — browser-based category.
- [OAUTH_AND_CREDENTIALS.md](OAUTH_AND_CREDENTIALS.md) — authentication boundaries.
- [CONNECTOR_SECURITY.md](CONNECTOR_SECURITY.md) — prompt injection and malicious page controls.
- [TECHNOLOGY_FEASIBILITY.md](TECHNOLOGY_FEASIBILITY.md) — browser automation framework evaluation.
