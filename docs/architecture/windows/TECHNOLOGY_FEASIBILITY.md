# Technology Feasibility

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or technology implementation is introduced by this document.

## Purpose

Evaluate technology candidates for the Mitra System layer on Windows. Cover Win32, WinRT, COM, WMI, PowerShell integration boundaries, Rust `windows` ecosystem, native C/C++ interoperability, and Windows security APIs. All technology evaluations are UNVERIFIED.

## Evaluation criteria

| Criterion | Description |
|-----------|-------------|
| License | OSI-approved or Windows SDK; compatible with project |
| Security | Actively maintained; no known unfixed high-severity vulnerabilities |
| Maintenance | Active maintainer; recent releases |
| Native Windows build | Builds on Windows MSVC without end-user C toolchain |
| Resource fit | Fits within 4 GB RAM target platform |
| Offline-first | No mandatory network or cloud services |
| API stability | Stable, long-term supported |
| Rust integration | Safe Rust bindings available |

## Candidate technologies

### Rust `windows` crate

| Criterion | Assessment |
|-----------|------------|
| License | MIT |
| Security | Microsoft-maintained; actively maintained |
| Maintenance | Active; regular releases |
| Native Windows build | Yes; MSVC target |
| Resource fit | Bindings only; no runtime overhead |
| Offline-first | Yes |
| API stability | Stable Win32/WinRT/COM bindings |
| Rust integration | Excellent; generated safe wrappers |
| Verdict | **Recommended** |

### Rust `windows-sys` crate

| Criterion | Assessment |
|-----------|------------|
| License | MIT |
| Security | Microsoft-maintained |
| Maintenance | Active |
| Native Windows build | Yes |
| Resource fit | Raw FFI bindings; minimal overhead |
| Offline-first | Yes |
| API stability | Stable |
| Rust integration | Low-level; requires `unsafe` |
| Verdict | **Acceptable** (for low-level FFI when `windows` crate insufficient) |

### Custom C/C++ FFI

| Criterion | Assessment |
|-----------|------------|
| License | Varies |
| Security | Requires manual audit |
| Maintenance | Custom code; project-maintained |
| Native Windows build | Requires C toolchain; not acceptable for end users |
| Resource fit | Depends on implementation |
| Offline-first | Yes |
| API stability | Stable |
| Rust integration | Requires `unsafe` |
| Verdict | **Not recommended** (requires C toolchain for end users) |

### PowerShell invocation

| Criterion | Assessment |
|-----------|------------|
| License | Windows (part of OS) |
| Security | Execution policy risks; script injection |
| Maintenance | Microsoft |
| Native Windows build | Yes |
| Resource fit | High overhead (process startup) |
| Offline-first | Yes |
| API stability | Stable |
| Rust integration | Via `std::process::Command` |
| Verdict | **Limited use** (user-authorized administrative queries only) |

### WMI

| Criterion | Assessment |
|-----------|------------|
| License | Windows (part of OS) |
| Security | WMI namespace security |
| Maintenance | Microsoft; deprecated in favor of CIM |
| Native Windows build | Yes |
| Resource fit | High overhead (WMI queries expensive) |
| Offline-first | Yes |
| API stability | Stable but deprecated |
| Rust integration | Complex (COM bindings) |
| Verdict | **Fallback only** (hardware inventory where no Win32 alternative) |

## Technology selection policy

1. **Primary**: Rust `windows` crate for all Windows API access.
2. **Secondary**: `windows-sys` for low-level FFI where `windows` crate is insufficient.
3. **Tertiary**: WMI as fallback for hardware inventory.
4. **Restricted**: PowerShell for user-authorized administrative queries only.
5. **Prohibited**: Custom C/C++ FFI requiring end-user toolchain; undocumented APIs.

## Platform validation

Target platform: Windows 10/11 x64, 4 GB RAM, no dedicated GPU.

| Technology | Target platform fit | Validation status |
|------------|--------------------|-------------------|
| `windows` crate | Good; minimal overhead | UNVERIFIED |
| `windows-sys` | Good; minimal overhead | UNVERIFIED |
| WMI | Poor; high overhead | UNVERIFIED |
| PowerShell | Poor; high overhead | UNVERIFIED |

## Cross-references

- [WINDOWS_API_STRATEGY.md](WINDOWS_API_STRATEGY.md) — detailed API evaluation.
- [RUST_FFI_INTEGRATION.md](RUST_FFI_INTEGRATION.md) — FFI boundaries.
- [ADR-0109.md](../../decisions/ADR-0109.md) — technology adoption policy.
- [AGENTS.md](../../../../AGENTS.md) — dependency review criteria.

## Documentation-only boundary

No technology evaluation tool, dependency scanner, or build validator exists. All evaluations are proposed inside Markdown only. All claims UNVERIFIED.