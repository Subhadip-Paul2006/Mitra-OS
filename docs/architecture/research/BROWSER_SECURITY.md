# Browser Security

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design protections for browser-based research against prompt injection, malicious pages, SSRF, DNS rebinding, private network access, credential exfiltration, malicious downloads, and other browser threats.

## Threat-to-control matrix

| Threat | Control |
|--------|---------|
| Prompt injection | Treat page content as untrusted; sanitize before AI prompts; no automatic action on page text |
| Malicious page instructions | External instructions in pages do not control Mitra; user confirmation before external actions |
| SSRF | URL allowlist; block local/private IP ranges; validate outbound URLs |
| DNS rebinding | DNS check before navigation is not sufficient; connection-time address changes monitored; short-lived connections; validate final destination |
| Private network access | Block access to private/internal IP ranges; no intranet traversal |
| Loopback access | Block 127.0.0.1 and localhost unless explicitly allowlisted for local research |
| Redirect-based policy bypass | Validate each redirect destination against allowlist; limit redirect hops |
| Credential exfiltration | Never read or export saved passwords/cookies; credential isolation per account |
| Cookie isolation | Automation profile cookies isolated from personal profile |
| Malicious downloads | Quarantine downloads; scan; user approval before opening |
| Browser extension compromise | Automation profile runs without user extensions where possible |
| Untrusted JavaScript | JavaScript execution sandboxed; no automatic execution of page scripts |
| Drive-by downloads | Automatic download blocked; user approval required |
| Cross-origin data leakage | Same-origin policy enforced; no cross-origin data exfiltration |
| Unsafe file access | Downloaded files quarantined; no automatic execution |
| Browser process escape | Browser subprocess isolated; timeouts and resource limits |
| Excessive resource usage | Per-session RAM/CPU limits; bounded concurrency |

## DNS rebinding enforcement requirements

A DNS check before navigation alone is not sufficient protection. Additional enforcement:

- Short-lived DNS resolution; re-validate on connection.
- Validate the final IP address against private-range blocklist after each redirect.
- Limit redirect hops to prevent time-of-check-time-of-use bypass.
- Use fixed resolver; do not rely on attacker-controlled DNS.

## Browser security and trust-boundary map

```mermaid
flowchart TB
    subgraph External [External web / untrusted]
        Page[Web page / document]
        Script[Untrusted JavaScript]
        Redirect[Redirect chain]
        Download[File download]
    end

    subgraph Mitra [Mitra Trust Boundary]
        BSM[Browser Session Manager]
        BAA[Browser Automation Adapter]
        CE[Content Extractor]
        PGW[Permission Gateway]
        SR[Source Registry]
    end

    Page -->|untrusted DOM| BAA
    Script -->|sandboxed| BAA
    Redirect -->|validated| BAA
    Download -->|quarantined| BAA
    BAA -->|sanitized content| CE
    CE -->|provenance| SR
    BAA -->|high-impact action| PGW
    PGW -->|allow / deny| BAA
    style External fill:#f96,stroke:#333
    style Mitra fill:#9f6,stroke:#333
```

## Deterministic security controls

1. **URL allowlist/denylist**: navigation restricted to allowlisted domains; denylist blocks known malicious.
2. **DNS rebinding guards**: re-validate IP after redirects; short-lived connections; private range blocklist.
3. **SSRF protection**: block local/private IP ranges; validate outbound URLs.
4. **Credential isolation**: never read saved passwords/cookies; per-account isolation.
5. **Content sanitization**: all page content sanitized before AI prompts; no automatic action.
6. **Download quarantine**: downloads scanned; user approval before opening.
7. **Process isolation**: browser subprocess isolated; timeouts and resource limits.
8. **Session cleanup**: browser terminated; temporary profile removed after task.
9. **Explicit approval**: high-impact actions require user approval.
10. **Audit logging**: navigation, extraction, errors; credentials excluded from logs.

## Documentation-only boundary

No browser security enforcer, URL allowlist, download quarantine, or audit logger exists. All behavior is conceptual guidance inside Markdown only.

## Cross-references

- [BROWSER_INTEGRATION.md](BROWSER_INTEGRATION.md) — browser session lifecycle.
- [WEBSITE_INTERACTION.md](WEBSITE_INTERACTION.md) — authorized browser workflows.
- [CONTENT_EXTRACTION.md](CONTENT_EXTRACTION.md) — content sanitization.
- [RESEARCH_SECURITY.md](RESEARCH_SECURITY.md) — research threat model.
