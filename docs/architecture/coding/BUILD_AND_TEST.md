# Build and Test Orchestration

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Design build and test orchestration adapters for Cargo, Rustfmt, Clippy, Rust tests, C/C++ build tools, Python tests, Node.js package scripts, TypeScript checks, Java build tools, and generic project-defined commands. No project commands are run in this documentation phase.

## Build/test adapters

| Tool | Language | Commands | Status |
|------|----------|----------|--------|
| cargo | Rust | build, test, check, clippy, fmt | UNVERIFIED |
| rustfmt | Rust | format | UNVERIFIED |
| clippy | Rust | clippy | UNVERIFIED |
| rustc | Rust | --version, --edition | UNVERIFIED |
| gcc/g++ | C/C++ | build | UNVERIFIED |
| cmake | C/C++ | build | UNVERIFIED |
| python | Python | -m pytest, -m unittest | UNVERIFIED |
| pip | Python | install, list | UNVERIFIED |
| node | Node.js | --version | UNVERIFIED |
| npm | Node.js | test, run | UNVERIFIED |
| npx | Node.js | exec | UNVERIFIED |
| tsc | TypeScript | --noEmit | UNVERIFIED |
| maven | Java | build, test | UNVERIFIED |
| gradle | Java | build, test | UNVERIFIED |

## Tool discovery and version detection

- Tool discovered via `which` / `where` on Windows.
- Version detected via `--version` flag.
- Environment validated before tool invocation.
- Build dependency requirements checked.

## Build/test coordination

1. Tool discovery: locate build tool on system.
2. Version detection: verify tool version meets requirements.
3. Environment validation: verify workspace and dependencies.
4. Command construction: build command with validated arguments.
5. Execution: run through Controlled Command Runner.
6. Result parsing: parse output for success/failure.
7. Artifact collection: collect test reports, build artifacts.
8. Timeout handling: kill command on timeout.
9. Retry eligibility: determine if retry is appropriate.

## Test selection and isolation

- Test selection by file, module, or tag.
- Test isolation: tests run in separate processes where possible.
- Parallel test execution bounded by resource profile.
- Test results parsed and classified (pass, fail, skip, error).

## Result parsing

| Format | Parser | Notes |
|--------|--------|-------|
| JUnit XML | XML parser | Standard test format |
| Cargo test output | Regex | Rust test output |
| pytest output | Regex | Python test output |
| Jest output | JSON | Node.js test output |
| Generic | Line-based | Fallback parser |

## Timeout handling

- Per-command timeout configurable.
- Command killed on timeout.
- Child processes terminated.
- Timeout recorded as failure.

## Artifact collection

- Test reports collected (XML, JSON, text).
- Build artifacts collected (binaries, logs).
- Coverage reports collected where available.
- Artifacts stored per session.

## Retry eligibility

| Failure type | Retry eligible | Max retries |
|--------------|---------------|-------------|
| Test failure | Yes (if flaky) | 2 |
| Build failure | No | 0 |
| Timeout | Yes | 1 |
| Network failure | Yes | 2 |
| Permission failure | No | 0 |
| Tool failure | No | 0 |

## Build/test pipeline

```mermaid
flowchart TB
    Discover[Discover tool] --> Version[Detect version]
    Version --> Validate[Validate environment]
    Validate --> Construct[Construct command]
    Construct --> Execute[Execute via command runner]
    Execute --> Parse[Parse results]
    Parse --> Classify{Pass/Fail}
    Classify -- Pass --> Collect[Collect artifacts]
    Classify -- Fail --> Retry{Retry eligible?}
    Retry -- Yes --> Construct
    Retry -- No --> Report[Report failure]
    Collect --> Done[Done]
    Report --> Done
```

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [COMMAND_EXECUTION.md](COMMAND_EXECUTION.md) — controlled command runner.
- [LOOP_ENGINEERING.md](LOOP_ENGINEERING.md) — bounded repair loops.
- docs/security/PERMISSION_MODEL.md — permission gate.

## Documentation-only boundary

No build and test coordinator exists. No tool discovery, version detection, test execution, or result parsing is implemented. All concepts are proposed contracts inside Markdown only.
