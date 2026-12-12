# Browser Integration

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design controlled integration with existing Windows browsers (Chrome, Edge) for research retrieval of dynamic content. Does not assume an automation agent can safely attach to an arbitrary personal browser session. Does not read or export saved passwords.

## Evaluated browser automation approaches

| Approach | Description | Suitability for Mitra | Notes |
|----------|-------------|----------------------|-------|
| Chrome DevTools Protocol (CDP) | Debugging protocol for Chrome/Edge | Conditional | Requires debugging port; session attachment risks |
| WebDriver BiDi | Bidirectional web automation protocol | Conditional | Emerging standard; driver binary needed |
| Playwright | Browser automation library | Conditional | Requires browser binaries; not mandatory for users |
| Browser profile isolation | Separate automation profile per task | Recommended | Avoids touching user's personal profile |
| Windows UI Automation | Native Windows UI access | Where justified | For non-browser UI when justified |

## Browser session lifecycle

```mermaid
stateDiagram-v2
    [*] --> ConsentRequired
    ConsentRequired --> ProfilePrepared : user approves automation profile
    ProfilePrepared --> BrowserLaunched : isolated profile launched
    BrowserLaunched --> SessionReady : browser ready
    SessionReady --> Navigating : navigation requested
    Navigating --> PageLoaded : page loaded
    PageLoaded --> Extracting : extraction requested
    Extracting --> SessionReady : extraction complete
    SessionReady --> SessionClosed : cleanup requested
    SessionClosed --> [*] : profile cleaned
    BrowserLaunched --> Error : launch failure
    Error --> SessionClosed : cleanup
    SessionReady --> SessionClosed : user cancellation
```

## Browser session and authorization diagram

```mermaid
sequenceDiagram
    participant User as User
    participant RS[Research Supervisor]
    participant BSM[Browser Session Manager]
    participant BAA[Browser Automation Adapter]
    participant Browser[Chrome / Edge isolated profile]

    User->>RS: research requiring dynamic page
    RS->>BSM: request browser session
    BSM->>User: explicit consent for browser automation
    User->>BSM: approve
    BSM->>Browser: launch isolated automation profile
    Browser-->>BSM: session ready
    BSM->>BAA: navigate to URL (allowlist-checked)
    BAA->>Browser: load page
    Browser-->>BAA: page loaded
    BAA->>BAA: extract content (untrusted)
    BAA-->>BSM: extracted content
    BSM-->>RS: research content
    RS->>User: report with citations
    User->>BSM: close session
    BSM->>Browser: terminate session
    Browser-->>BSM: session closed
    BSM-->>RS: cleanup complete
```

## Documented boundaries

### Browser launch ownership
- The Browser Session Manager owns browser launch; research tasks do not launch browsers directly.
- Isolated automation profile used; user's personal profile not touched by default.

### Session boundaries
- One browser session per research task; sessions not shared across tasks.
- Session cleanup on completion, cancellation, or failure.

### User consent
- Explicit user consent required before any browser automation.
- Consent recorded; revocable at any time.

### Tab discovery and selection
- Tabs discovered only within the automation profile.
- Tab selection explicit; no automatic switching to user's personal tabs.

### Navigation
- Navigation restricted to URL allowlist; denylist enforced.
- Redirects validated; SSRF protections applied.

### Page extraction
- All extracted content treated as untrusted; sanitized before AI prompts.
- External instructions in pages do not control Mitra.

### Authentication state
- No silent access to saved passwords or cookies.
- Authorized actions require independent user authorization.

### Cookie isolation
- Automation profile cookies isolated from user's personal profile.

### Download handling
- Downloads quarantined; scanned; user approval before opening.

### Browser crashes
- Crash treated as extraction failure; partial results preserved.
- Session cleaned up; research continues with remaining sources.

### Session cleanup
- Browser process terminated; temporary profile removed.
- No browser process left running after research task ends.

## Distinction of action types

| Action type | Requires explicit approval | Notes |
|-------------|---------------------------|-------|
| Read-only browsing | No (consent for session) | Content treated as untrusted |
| Form filling | Yes | Per-form approval |
| File downloading | Yes | Quarantined download |
| Account-changing actions | Yes | Independent authorization |
| External submission | Yes | No automatic publication |
| Financial/consequential | Yes | High-impact; explicit approval |

## Documentation-only boundary

No browser session manager, browser automation adapter, or browser launcher exists. No browsers are launched; no automated browsing is performed. All behavior is conceptual guidance inside Markdown only.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
- [RETRIEVAL_ROUTING.md](RETRIEVAL_ROUTING.md) — browser as retrieval mode 4.
- [OBSCURA_INTEGRATION.md](OBSCURA_INTEGRATION.md) — provider-neutral fallback.
- [BROWSER_SECURITY.md](BROWSER_SECURITY.md) — browser threat model.
- [WEBSITE_INTERACTION.md](WEBSITE_INTERACTION.md) — authorized browser workflows.
