# Technology validation matrix

Candidates only; verify official docs, license and maintenance at selection time.

Graphify, Archify and Mermaid are documentation/development tools and are excluded from the proposed production runtime. The current documentation-only phases do not adopt any row as a runtime dependency.

## Evaluation order

- Phase 02 shortlist: Tokio for bounded asynchronous tasks, windows-rs for narrow Windows APIs, Serde for configuration and Clap for a growing CLI. None is needed by the Phase 01 foundation. Validate Windows/MSVC builds and memory impact before adoption.
- Storage candidates: SQLite and rusqlite for durable task state; test migrations, locking, corruption recovery and encryption boundaries before choosing them.
- HTTP candidates: Reqwest and Rustls for optional network adapters; validate TLS trust, proxy handling, timeouts, SSRF controls and binary size.
- UI candidates: Ratatui for a terminal interface and egui for a desktop interface. Compare accessibility, idle memory and packaging on 4 GB hardware.
- Voice candidates: CPAL, Rustpotter, Whisper.cpp, Sherpa-ONNX, Piper and Windows SAPI. Prototype offline language coverage, model size, CPU latency and licensing. Do not load a general model continuously.
- Windows and release candidates: ConPTY, DPAPI and Inno Setup. Verify user-session, privilege, custom-drive install, update and rollback behavior.
- Research and connector candidates: Obscura and MCP. Validate current project status, security boundaries, licensing and native Rust integration before commitment.

All rows below remain NOT VALIDATED; the evaluation order is a test plan, not a production selection.

| Candidate | Platform | License | Maintenance | Rust integration | Native deps | Resource, security and limits | Status |
|---|---|---|---|---|---|---|---|
| Tokio | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| windows-rs | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| Serde | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| Reqwest | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| Rustls | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| SQLite | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| rusqlite | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| Clap | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| Ratatui | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| egui | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| CPAL | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| Rustpotter | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| Whisper.cpp | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| Sherpa-ONNX | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| Piper | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| Windows SAPI | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| ConPTY | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| Obscura | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| MCP | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| Windows DPAPI | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
| Inno Setup | Windows target; verify | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Benchmark memory; review supply chain, privilege and compatibility | NOT VALIDATED |
