# Local IPC protocol

**Status: PROPOSED.** Local Windows named pipes are the preferred candidate for CLI, Desktop and optional helper communication, subject to a security prototype. In-process calls remain simpler within Core; loopback TCP/HTTP add port and firewall surface and are reserved for a justified interoperability need.

| Transport | Security and resource trade-off | Decision |
|---|---|---|
| Direct call | No serialization or reconnection; same process only | Use inside Core |
| Named pipe | Windows DACL and client token checks; local framing required | Proposed across local processes |
| Loopback TCP | Port ownership and listener exposure risk | Defer |
| Local HTTP | Extra parser and dependency footprint | Defer |

Microsoft documents [named-pipe DACLs and logon SID restriction](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights) and [client impersonation](https://learn.microsoft.com/en-us/windows/win32/ipc/impersonating-a-named-pipe-client). A pipe name alone is not authentication. Server creation requires explicit DACL for intended user/logon SID, local-only policy where applicable, verified client token, integrity level and session, and a separate stronger boundary for helper commands. No privileged endpoint listens on a public network.

Protocol frame: version, type (`request`, `response`, `event`, `stream_chunk`, `cancel`, `heartbeat`, `error`, `discover`), request ID, sequence, deadline, payload length and typed payload. Proposed maximum frame 64 KiB, stream chunk 16 KiB, concurrent requests per connection 8, pending bytes 256 KiB; **UNBENCHMARKED**. Reject length overflow, unsupported version, duplicate request ID and malformed payload before dispatch. Stream responses have byte and time caps. Reconnection repeats only idempotent queries or refers to a durable task ID; never resubmits an external effect blindly.

```mermaid
sequenceDiagram
    participant CLI
    participant Pipe
    participant Core
    CLI->>Pipe: Connect with user token
    Pipe->>Core: Verify identity and version
    CLI->>Core: Request with ID and deadline
    Core-->>CLI: Accepted task ID
    CLI->>Core: Status query or cancel
    Core-->>CLI: Versioned response
```

```mermaid
sequenceDiagram
    participant Desktop
    participant Core
    Desktop->>Core: Connect and discover capabilities
    Core-->>Desktop: Session-bound capability snapshot
    Desktop->>Core: Submit bounded intent
    Core-->>Desktop: Task ID and stream subscription
    Core-->>Desktop: Progress chunks within cap
```

```mermaid
sequenceDiagram
    participant Client
    participant Server
    Client->>Server: Open named pipe
    Server->>Server: Check DACL, token, SID, session
    Server-->>Client: Supported protocol versions
    Client->>Server: Select version and nonce
    Server-->>Client: Bound session receipt
    Client->>Server: Scoped request with deadline
```

The handshake nonce and request IDs limit accidental replay within a connection; durable effect idempotency remains the real replay control. Helper authorization is rechecked per request and never relies only on the handshake.

```mermaid
flowchart TD
    Lost[Connection lost] --> Known{Durable task ID known?}
    Known -->|yes| Reconnect[Reconnect with bounded backoff]
    Reconnect --> Query[Query task state]
    Known -->|no| Safe{Request read-only?}
    Safe -->|yes| Retry[Retry with new request ID]
    Safe -->|no| Hold[Report uncertain; reconcile]
```

Future tests: unauthorized SID, low-integrity client, pipe squatting, helper impersonation, malformed frames, flow control, cancellation, reconnect and multi-user separation. See [security](RUNTIME_SECURITY.md), [recovery](PERSISTENCE_AND_RECOVERY.md) and [ADR-0023](../../decisions/ADR-0023.md).
