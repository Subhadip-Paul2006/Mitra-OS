# Website Interaction

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design authorized browser workflows for research interaction with websites. Defines action contracts with preconditions, permissions, timeouts, postconditions, and verification evidence.

## Authorized browser workflows

| Workflow | Description | Permission required |
|----------|-------------|---------------------|
| Navigation | Navigate to allowlisted URL | Browser session consent |
| Search | Execute search on allowlisted site | Browser session consent |
| Pagination | Page through search results | Browser session consent |
| Filters | Apply search/page filters | Browser session consent |
| Tab switching | Switch between automation tabs | Browser session consent |
| Reading structured elements | Read page elements (headings, tables, links) | Browser session consent |
| Form preparation | Prepare form data (not submit) | Per-form approval |
| File uploads | Upload file with authorization | Explicit approval per upload |
| File downloads | Download file to quarantine | Explicit approval per download |
| Session recovery | Recover after browser crash | Browser session consent |
| Human confirmation | Pause for user confirmation | User interaction |

## Action contract

| Field | Description |
|-------|-------------|
| Action type | Navigation / search / pagination / filter / read / form / download / upload |
| Target origin | URL origin being acted upon (must be allowlisted) |
| Target element | Page element identifier (validated, not arbitrary model-generated) |
| Expected precondition | State that must hold before action |
| Required permission | Permission needed (browser consent / explicit approval) |
| Execution timeout | Maximum time for action |
| Expected postcondition | State expected after action |
| Verification evidence | Snapshot/hash confirming postcondition |
| Retry eligibility | Whether action is idempotent / retryable |
| Cancellation | Whether action can be cancelled mid-execution |

## State verification

State must be verified before and after consequential interactions:
- Precondition check: confirm page state matches expected before acting.
- Postcondition check: confirm expected state resulted after acting.
- Mismatch: surface to user; do not proceed silently.

## Selector validation

Do not use arbitrary model-generated selectors without validation:
- Selectors validated against allowlisted element patterns.
- Extracted content cross-checked with page structure.
- No automatic action on element text without user confirmation.

## Access restrictions

Do not bypass website access restrictions:
- No CAPTCHA or MFA bypass.
- No unauthorized scraping (respect terms of use).
- No circumvention of paywalls or region blocks.
- No access to authenticated areas without independent user authorization.

## Documentation-only boundary

No website interaction engine, action contract enforcer, or selector validator exists. All behavior is conceptual guidance inside Markdown only. No automated browsing is performed.

## Cross-references

- [BROWSER_INTEGRATION.md](BROWSER_INTEGRATION.md) — browser session lifecycle.
- [BROWSER_SECURITY.md](BROWSER_SECURITY.md) — browser threat model.
- [CONTENT_EXTRACTION.md](CONTENT_EXTRACTION.md) — content extraction.
- [SOURCE_PROVENANCE.md](SOURCE_PROVENANCE.md) — source registry.
