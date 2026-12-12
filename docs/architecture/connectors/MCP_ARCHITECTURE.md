# MCP Architecture

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design the Model Context Protocol (MCP) client architecture for Mitra Connect: client lifecycle, server discovery, tool/resource/prompt discovery, invocation, transport compatibility, capability negotiation, trust classification, authentication, timeouts, cancellation, result validation, resource limits, audit logging, disconnection, and removal. Third-party MCP servers are treated as potentially untrusted.

## MCP client lifecycle

```mermaid
stateDiagram-v2
    [*] --> Disconnected
    Disconnected --> Connecting : start server / open transport
    Connecting --> Connected : initialize + capability negotiation
    Connected --> Discovering : list tools / resources / prompts
    Discovering --> Ready : discovery complete
    Ready --> Invoking : tool invocation requested
    Invoking --> Ready : result returned
    Invoking --> Error : invocation failed / timeout
    Error --> Ready : recovery
    Ready --> Disconnecting : close requested / server crash
    Disconnecting --> Disconnected : transport closed
    Disconnected --> [*] : remove server
    Connecting --> Disconnected : connection failed
    Ready --> Disconnected : transport lost
```

## MCP connection sequence

```mermaid
sequenceDiagram
    participant CM as Connector Manager
    participant MCP as MCP Client
    participant Server as MCP Server
    participant PGW as Permission Gateway

    CM->>MCP: start server (stdio / HTTP / SSE)
    MCP->>Server: initialize (clientInfo, capabilities)
    Server-->>MCP: initialize result (serverInfo, capabilities)
    MCP->>Server: list tools / resources / prompts
    Server-->>MCP: tool/resource/prompt definitions
    MCP->>PGW: classify server trust + check tool allowlist
    PGW-->>MCP: approved tool set
    MCP-->>CM: server ready + capabilities
```

## MCP tool invocation sequence

```mermaid
sequenceDiagram
    participant Core as Mitra Core
    participant CM as Connector Manager
    participant MCP as MCP Client
    participant PGW as Permission Gateway
    participant Server as MCP Server

    Core->>CM: invoke tool X on server S
    CM->>MCP: call tool X with arguments
    MCP->>PGW: check tool X permission + rate limit
    PGW-->>MCP: approved / denied
    alt approved
        MCP->>Server: tools/call (name=X, arguments)
        Server-->>MCP: tool result
        MCP->>MCP: validate result shape + size limits
        MCP-->>CM: tool result
        CM-->>Core: result returned
    else denied
        MCP-->>CM: permission denied
        CM-->>Core: access denied
    end
```

## Transport compatibility

MCP transports per the specification:

| Transport | Description | Suitability for Mitra |
|-----------|-------------|----------------------|
| stdio | Server runs as subprocess; messages over stdin/stdout | Suitable for local, trusted MCP servers |
| HTTP (Streamable HTTP) | Client connects to server over HTTP endpoint | Suitable for remote MCP servers |
| SSE (Server-Sent Events) | Legacy transport; server pushes events over HTTP | Supported for legacy servers; deprecated in spec |

Transport selection is per-server configuration. stdio preferred for local servers to minimize network attack surface; HTTP/SSE only for explicitly configured remote servers.

## Capability negotiation

During `initialize`, client and server exchange capabilities:
- Client capabilities: roots, sampling, completion, etc.
- Server capabilities: tools, resources, prompts, logging, etc.

Mitra advertises only the capabilities it needs; servers advertise what they provide. Intersection determines usable feature set.

## Server trust classification

| Trust level | Criteria | Controls |
|-------------|----------|----------|
| trusted | First-party or owner-reviewed server | Full tool allowlist, normal resource limits |
| restricted | Known third-party server | Scoped tool allowlist, reduced resource limits, audit logging |
| untrusted | Unknown / community server | Minimal tool allowlist, strict sandboxing, mandatory review |

## Authentication

MCP servers may use no authentication, bearer tokens, or OAuth. Mitra's Credential Broker holds any required token. Advertised server permissions are not sufficient authorization — Mitra's Permission Gateway independently evaluates each tool invocation.

## Timeouts and cancellation

- Every tool invocation has a configurable timeout.
- Cancellation supported via MCP `cancelled` notification; long-running tools can be cancelled.
- Default timeout is bounded; no indefinite waits.

## Tool result validation

- Result shape validated against advertised schema.
- Result size bounded to prevent memory exhaustion.
- External content treated as untrusted; no automatic execution of result content.

## Resource limits

- Per-server max RAM, CPU, invocation count.
- Bounded concurrency; no server started automatically at login.
- Lazy activation: server started only when a tool is needed.

## Audit logging

- Server connect/disconnect, tool invocation, arguments (sanitized), results (sanitized), errors.
- Credentials never logged.

## Server disconnection and removal

- Disconnection closes the transport cleanly; pending invocations cancelled or failed.
- Removal deletes server config, clears cache, revokes credentials, removes from registry.

## MCP threat boundary diagram

```mermaid
flowchart TB
    subgraph UM [Untrusted MCP Server]
        S[Server process / endpoint]
    end

    subgraph TM [Trusted Mitra Boundary]
        MC[MCP Client]
        PGW[Permission Gateway]
        CB[Credential Broker]
        Log[Audit Log]
    end

    S -->|"tool result (untrusted)"| MC
    MC -->|invoke + args| S
    MC -->|permission check| PGW
    PGW -->|allow / deny| MC
    MC -->|token request| CB
    MC -->|event| Log
    style UM fill:#f96,stroke:#333
    style TM fill:#9f6,stroke:#333
```

## Documentation-only boundary

No MCP client, server process management, transport implementation, or trust classifier exists. All behavior is conceptual guidance inside Markdown only. No live MCP server connections are made.

## Cross-references

- [CONNECTOR_ARCHITECTURE.md](CONNECTOR_ARCHITECTURE.md) — universal connector framework.
- [OAUTH_AND_CREDENTIALS.md](OAUTH_AND_CREDENTIALS.md) — OAuth and credential storage.
- [CONNECTOR_SECURITY.md](CONNECTOR_SECURITY.md) — MCP threat model and controls.
- [TECHNOLOGY_FEASIBILITY.md](TECHNOLOGY_FEASIBILITY.md) — MCP library evaluation.
