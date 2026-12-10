# Threat model

## Assets and trust boundaries

Assets include local files, task state, connector credentials, health data and Windows privileges. This diagram shows proposed boundaries, not implemented isolation.

```mermaid
flowchart LR
    subgraph Untrusted[Untrusted input]
      Voice[Voice and replay]
      Web[Web and repository text]
      MCP[MCP server output]
    end
    subgraph UserSession[Ordinary user session]
      Core[Mitra Core]
      Model[Optional model]
      Gate{Independent permission gate}
      Store[(Local state)]
    end
    Voice --> Core
    Web --> Model
    MCP --> Core
    Model --> Core
    Core --> Gate
    Gate --> OS[Windows action]
    Gate --> Network[External connector]
    Core --> Store
    Gate -. explicit consent .-> Helper[Optional privileged helper]
```

## Threats and proposed controls

| Threat | Boundary control to validate |
|---|---|
| Malicious or replayed voice, unauthorized speaker | Treat transcript and speaker match as untrusted; confirm consequential intent |
| Prompt injection from web, repository or MCP | Separate source content from instructions; capability gate checks actions |
| OAuth/API key theft and health-data leakage | OS-backed secrets, scoped tokens, local-first storage, redaction |
| Arbitrary shell, admin operation, path traversal or junction escape | Explicit capability and target checks, handle-level path validation, separate helper |
| SSRF and browser network abuse | Destination policy, bounded fetch and isolated browser context |
| Orphan subprocess, unbounded queues and memory | Process-tree cancellation, fixed limits and backpressure |
| Medical misinformation | Information-only output and human confirmation |
| Untrusted update or compromised dependency | Signature, provenance and dependency review before adoption |

The LLM cannot approve its own operation. Unknown policy denies. Hooks help development but are not an enforcement boundary. Later implementation needs adversarial tests at each source-to-sink path, plus Windows-specific checks for reparse points and privilege transitions. See [permission model](PERMISSION_MODEL.md), [secrets](SECRET_MANAGEMENT.md) and [medical safety](MEDICAL_SAFETY.md).
