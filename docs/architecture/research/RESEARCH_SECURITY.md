# Research Security

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Extend the threat model to cover research-specific threats: prompt injection, malicious sources, credential exposure, browser hijacking, SSRF, DNS rebinding, unauthorized actions, malicious downloads, data exfiltration, source poisoning, citation fabrication, sensitive query leakage, cache leakage, cross-user exposure, untrusted document parsing, denial of service, unbounded browsing.

## Threat-to-control matrix

| Threat | Control |
|--------|---------|
| Prompt injection | Page content sanitized before AI prompts; no automatic action on page text |
| Malicious research sources | Source quality assessment; trust classification; verification required |
| Credential exposure | Never read/save browser credentials; per-account isolation |
| Browser session hijacking | Isolated automation profiles; session cleanup; no personal profile access |
| SSRF | URL allowlist; block private IP ranges; validate outbound URLs |
| DNS rebinding | Re-validate IP after redirects; short-lived connections; private range blocklist |
| Unauthorized authenticated actions | Independent user approval; no silent credential access |
| Malicious downloads | Quarantine; scan; user approval before opening |
| Data exfiltration | No automatic external submission; user approval required |
| Source poisoning | Source credibility assessment; multiple independent sources |
| Citation fabrication | Citations only from retrieved sources; verification required |
| Sensitive query leakage | Sensitive queries excluded from logs; no silent transmission |
| Research cache leakage | Cache isolated per user; access-controlled |
| Cross-user information exposure | Per-user/account isolation; no cross-account leakage |
| Untrusted document parsing | Sandboxed parsing; size limits; no automatic execution |
| Denial of service | Bounded retrieval; timeouts; rate limits; concurrent task limits |
| Unbounded autonomous browsing | Execution budgets; stopping conditions; max depth |

## Deterministic security controls

1. **Content sanitization**: all page content sanitized before AI prompts.
2. **Source trust classification**: sources classified trusted/restricted/untrusted.
3. **Credential isolation**: per-account; never in logs or AI prompts.
4. **Browser profile isolation**: automation profiles separate from personal profiles.
5. **URL allowlist/denylist**: navigation restricted to allowlisted domains.
6. **SSRF protection**: block local/private IP ranges.
7. **DNS rebinding guards**: re-validate IP; short-lived connections.
8. **Download quarantine**: downloads scanned; user approval before opening.
9. **No automatic submission**: user approval for external publication.
10. **Audit logging**: research lifecycle events; credentials excluded.
11. **Budget enforcement**: retrieval, time, token, depth limits.
12. **Process isolation**: browser subprocess isolated; timeouts and resource limits.

## Documentation-only boundary

No security enforcer, trust classifier, download quarantine, or audit logger exists. All behavior is conceptual guidance inside Markdown only.

## Cross-references

- [BROWSER_SECURITY.md](BROWSER_SECURITY.md) — browser threat model.
- [SOURCE_QUALITY.md](SOURCE_QUALITY.md) — source credibility.
- [SOURCE_PROVENANCE.md](SOURCE_PROVENANCE.md) — source registry.
- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
