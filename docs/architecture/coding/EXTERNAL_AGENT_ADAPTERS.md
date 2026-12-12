# External Coding-Agent Adapters

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Evaluate optional integration with existing coding-agent tools, including Codex CLI and other user-authorized developer tools. Design a provider-neutral adapter so Mitra Code does not depend on one vendor. No external coding-agent installation or execution in this phase.

## Research areas

| Area | Investigation required |
|------|----------------------|
| Official invocation methods | CLI flags, configuration, session handling |
| Supported platforms | Windows, macOS, Linux |
| Authentication | OAuth, API keys, session tokens |
| Licensing | Commercial, open source, restrictions |
| Permission models | How the external agent handles permissions |
| Noninteractive execution | Batch mode, script mode |
| Session handling | Session persistence, resumption |
| Output formats | JSON, text, structured output |
| Tool restrictions | Which tools the external agent can use |
| Resource overhead | Memory, CPU, disk usage |

## Adapter design principles

- Provider-neutral: adapter abstracts external agent behind common interface.
- No vendor dependency: Mitra Code works without any external agent.
- No undocumented CLI flags: only officially documented invocation methods.
- No assumption of safe embedding: external agent not assumed safe to embed.
- No redistribution: external agent not bundled with Mitra Code.
- User authorization required: user must explicitly authorize external agent use.

## Adapter interface (conceptual)

```rust
// Conceptual trait sketch; not implemented.
pub trait CodingAgentAdapter {
    type Error;
    fn analyze_repository(&self, path: PathBuf) -> Result<Analysis, Self::Error>;
    fn implement_feature(&self, plan: Plan) -> Result<Diff, Self::Error>;
    fn run_tests(&self, target: PathBuf) -> Result<TestResult, Self::Error>;
    fn cancel(&self) -> Result<(), Self::Error>;
}
```

## Security considerations

- External agent treated as untrusted code.
- External agent runs under same permission gate as internal agents.
- External agent cannot bypass workspace isolation.
- External agent output validated before trust.
- External agent cannot access credentials without explicit authorization.

## No external agent in this phase

- No external coding-agent installation.
- No external coding-agent execution.
- No adapter implementation.
- All integration is proposed design only.

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [MULTI_AGENT_CODING.md](MULTI_AGENT_CODING.md) — multi-agent architecture.
- [MODEL_ROUTING.md](MODEL_ROUTING.md) — model gateway integration.
- docs/security/PERMISSION_MODEL.md — permission gate.

## Documentation-only boundary

No external agent adapter exists. No external coding-agent integration is implemented. All concepts are proposed contracts inside Markdown only.
