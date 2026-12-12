# Rust FFI Integration

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or FFI implementation is introduced by this document.

## Purpose

Define proposed Rust FFI boundaries for Windows system integration. Evaluate native C/C++ interoperability, Windows security APIs, and the `windows` crate. All FFI boundaries are conceptual only. Any FFI usage requires explicit `unsafe` contracts documented per ADR-0109.

Prefer safe Rust abstractions over raw FFI. Keep Rust safe by default.

## FFI design principles

1. **Safe by default**: All Windows API access should go through safe Rust wrappers (preferably the `windows` crate). Raw `unsafe` FFI is the exception, not the rule.
2. **Explicit unsafe contracts**: Every `unsafe` block must have a documented safety contract explaining why it is sound.
3. **No C toolchain for end users**: Dependencies requiring a C toolchain at build time are rejected unless the user explicitly authorizes.
4. **Bounded FFI surface**: FFI is limited to Windows API calls that lack safe bindings.
5. **Error propagation**: All FFI calls translate Windows error codes (HRESULT, Win32 errors) into Rust `Result` types.
6. **Cancellation ownership**: FFI calls must respect cancellation; long-running operations must be interruptible.
7. **Memory safety**: All buffers passed across FFI must have documented lifetimes and ownership.

## Rust `windows` crate usage (conceptual)

The `windows` crate is the preferred binding for Windows APIs. It provides generated bindings for Win32, WinRT, and COM with safe Rust wrappers where possible.

Conceptual usage pattern (not implemented):

```rust
// Conceptual only — not implemented
use windows::Win32::System::Diagnostics::Debug::*;
use windows::Win32::Foundation::*;

// Safe wrapper around Win32 API
pub fn get_process_id() -> Result<u32, WindowsError> {
    unsafe { GetCurrentProcessId() }.map_err(Into::into)
}
```

No `unsafe` blocks exist in source. All FFI would require ADR-0109 review.

## When FFI is permitted

FFI is permitted only when:

1. The required Windows API has no binding in the `windows` crate.
2. The API is a documented, stable Windows API.
3. The FFI usage is wrapped in a safe Rust abstraction.
4. The `unsafe` contract is documented.
5. The dependency passes ADR-0109 evaluation (license, security, maintenance, native build, resource fit).

## When FFI is prohibited

FFI is prohibited for:

1. Undocumented or private Windows APIs.
2. APIs requiring kernel-mode or driver installation.
3. APIs that bypass UAC or security boundaries.
4. APIs requiring a C toolchain for end users (unless explicitly authorized).
5. APIs with known unfixed high-severity vulnerabilities.

## Unsafe contract template

Every `unsafe` FFI block must document:

| Field | Description |
|-------|-------------|
| Function | Windows API function being called |
| Safety preconditions | What must be true before calling |
| Safety postconditions | What is guaranteed after calling |
| Error handling | How Windows error codes are translated |
| Cancellation | How cancellation is respected |
| Thread safety | Whether the call is thread-safe |
| Reviewer | Who reviewed the unsafe contract |

## Windows security API FFI (conceptual)

| API | Purpose | Safety concerns |
|-----|---------|-----------------|
| GetNamedSecurityInfo | Read object security | Handle validity; buffer sizing |
| CheckTokenMembership | Check elevation | Token handle validity |
| ImpersonateLoggedOnUser | Impersonate user | Requires privileges; must revert |
| RevertToSelf | End impersonation | Must be paired with impersonation |

No automatic UAC bypass. Impersonation requires explicit user authorization.

## Error handling across FFI

All Windows API calls return error codes that must be translated:

- HRESULT: SUCCEEDED/FAILED macros; map to Rust `Result`
- Win32 error codes: GetLastError; map to `std::io::Error` or custom error type
- NTSTATUS: avoided where possible; if used, mapped through RtlNtStatusToDosError

No unchecked FFI return values.

## Cancellation and FFI

Long-running FFI operations must:

1. Support cancellation via Windows API mechanisms (CancelIoEx, CancelSynchronousIo, etc.)
2. Check cancellation flags before and after FFI calls
3. Return promptly on cancellation request
4. Clean up partial state on cancellation

## Cross-references

- [WINDOWS_API_STRATEGY.md](WINDOWS_API_STRATEGY.md) — Windows API evaluation.
- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
- [PROCESS_MANAGEMENT.md](PROCESS_MANAGEMENT.md) — process FFI usage.
- [FILE_SYSTEM_INTEGRATION.md](FILE_SYSTEM_INTEGRATION.md) — file FFI usage.
- [WINDOW_MANAGEMENT.md](WINDOW_MANAGEMENT.md) — window FFI usage.
- [AUDIO_HARDWARE.md](AUDIO_HARDWARE.md) — audio FFI usage.
- [DISPLAY_AND_GRAPHICS.md](DISPLAY_AND_GRAPHICS.md) — display FFI usage.
- [POWER_AND_BATTERY.md](POWER_AND_BATTERY.md) — power FFI usage.
- [NETWORK_AND_CONNECTIVITY.md](NETWORK_AND_CONNECTIVITY.md) — network FFI usage.
- [ADR-0109.md](../../decisions/ADR-0109.md) — technology adoption policy.
- [AGENTS.md](../../../../AGENTS.md) — Rust safety invariants.

## Documentation-only boundary

No FFI code, `unsafe` blocks, or Rust source exists. All FFI boundaries are conceptual sketches inside Markdown only. All claims UNVERIFIED.