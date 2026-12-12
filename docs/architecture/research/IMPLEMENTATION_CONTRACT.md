# Implementation Contract

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define illustrative Rust module boundaries and trait signatures for the Phase 07 research subsystem. These are conceptual interfaces only — no implementation, no crate additions, no dependency changes.

## Module boundaries

| Module | Responsibility | Subsystem boundary |
|--------|--------------|-------------------|
| `mitra_research::gateway` | Research Gateway — entry point, task admission | Mitra Core ↔ Brain |
| `mitra_research::planner` | Research Planner — decomposes questions into subquestions | Brain internal |
| `mitra_research::query` | Query Generator — generates search queries | Brain internal |
| `mitra_research::router` | Search Provider Router — routes queries to providers | Connect boundary |
| `mitra_research::retrieval` | Retrieval Router — preferred sequence + fallback | Connect boundary |
| `mitra_research::http` | Native HTTP Fetcher — bounded HTTP retrieval | Connect boundary |
| `mitra_research::obscura` | Obscura Adapter — UNVERIFIED, provider-neutral fallback | Connect boundary |
| `mitra_research::browser` | Browser Session Manager + Browser Automation Adapter | Voice/System boundary |
| `mitra_research::extract` | Content Extractor + Document Parser | Brain internal |
| `mitra_research::source` | Source Registry — provenance, lifecycle, dedup | Memory boundary |
| `mitra_research::evidence` | Evidence Store, Claim Extractor, Evidence Validator | Memory boundary |
| `mitra_research::contradiction` | Contradiction Analyzer | Brain internal |
| `mitra_research::memory` | Research Memory Adapter — cache, working, catalog, semantic | Memory boundary |
| `mitra_research::citation` | Citation Manager — citation verification | Brain internal |
| `mitra_research::synthesizer` | Research Synthesizer | Brain internal |
| `mitra_research::report` | Report Generator | Mitra Core output |
| `mitra_research::supervisor` | Research Supervisor — lifecycle, budgets, cancellation | Mitra Core ↔ Brain |
| `mitra_research::observability` | Research Observability | Mitra Core observability |

## Illustrative trait signatures (conceptual only)

```rust
/// Research Gateway — entry point for research tasks.
pub trait ResearchGateway {
    type Error;
    fn admit(&self, request: ResearchRequest) -> Result<TaskId, Self::Error>;
    fn status(&self, task_id: TaskId) -> Result<TaskStatus, Self::Error>;
    fn cancel(&self, task_id: TaskId) -> Result<(), Self::Error>;
}

/// Search Provider Router — routes queries to search providers.
pub trait SearchProviderRouter {
    type Error;
    fn search(&self, request: SearchRequest) -> Result<SearchResult, Self::Error>;
}

/// Retrieval Router — preferred sequence with fallback.
pub trait RetrievalRouter {
    type Error;
    fn retrieve(&self, url: Url) -> Result<RetrievedPage, Self::Error>;
}

/// Content Extractor — extracts text from retrieved content.
pub trait ContentExtractor {
    type Error;
    fn extract(&self, content: RawContent) -> Result<ExtractedContent, Self::Error>;
}

/// Evidence Validator — validates claims against sources.
pub trait EvidenceValidator {
    type Error;
    fn validate(&self, claim: Claim, source: Source) -> Result<ValidationResult, Self::Error>;
}

/// Citation Manager — creates and verifies citations.
pub trait CitationManager {
    type Error;
    fn create_citation(&self, source: Source) -> Result<Citation, Self::Error>;
    fn verify(&self, citation: Citation) -> Result<VerificationResult, Self::Error>;
}

/// Research Memory Adapter — memory storage boundaries.
pub trait ResearchMemoryAdapter {
    type Error;
    fn store_temporary(&self, data: TemporaryData) -> Result<(), Self::Error>;
    fn store_semantic(&self, data: SemanticData, consent: bool) -> Result<(), Self::Error>;
}

/// Research Supervisor — lifecycle and budget management.
pub trait ResearchSupervisor {
    type Error;
    fn plan(&self, task: ResearchTask) -> Result<Plan, Self::Error>;
    fn enforce_budget(&self, task_id: TaskId) -> Result<BudgetStatus, Self::Error>;
}
```

## Conceptual data structures

```rust
pub struct ResearchRequest {
    pub question: String,
    pub profile: ResearchProfile,
    pub budget: ResearchBudget,
    pub consent: UserConsent,
}

pub struct SearchRequest {
    pub query: String,
    pub provider_preference: Vec<String>,
    pub budget: SearchBudget,
}

pub struct SearchResult {
    pub sources: Vec<SourceCandidate>,
    pub total_count: usize,
    pub provider_used: String,
}

pub struct SourceCandidate {
    pub url: Url,
    pub title: Option<String>,
    pub trust_classification: TrustClassification,
    pub access_restrictions: AccessRestrictions,
}

pub struct Claim {
    pub id: ClaimId,
    pub text: String,
    pub source: SourceReference,
    pub confidence_rationale: String,
}

pub struct EvidenceItem {
    pub id: EvidenceId,
    pub claim_id: ClaimId,
    pub source: SourceReference,
    pub relationship: EvidenceRelationship,
}

pub struct Citation {
    pub source: SourceReference,
    pub locator: Option<Locator>,
    pub verified: bool,
}
```

## Error handling contract

All research operations return `Result<T, ResearchError>` where `ResearchError` covers:

- `AdmissionDenied` — task rejected by admission control
- `BudgetExhausted` — research budget exhausted
- `SourceInaccessible` — source cannot be retrieved
- `ProviderRateLimited` — search provider rate limited
- `BrowserCrash` — browser process crashed
- `CitationMismatch` — citation does not match source
- `ContradictionDetected` — conflicting claims found
- `SensitiveContent` — sensitive content requires consent
- `SsrfBlocked` — SSRF attempt blocked
- `CancellationRequested` — user cancelled the task

## Module dependency direction

```
mitra_research::gateway
    → mitra_research::supervisor
    → mitra_research::planner
    → mitra_research::query
    → mitra_research::router
    → mitra_research::retrieval
    → mitra_research::http
    → mitra_research::obscura   (UNVERIFIED, fallback only)
    → mitra_research::browser
    → mitra_research::extract
    → mitra_research::source
    → mitra_research::evidence
    → mitra_research::contradiction
    → mitra_research::memory
    → mitra_research::citation
    → mitra_research::synthesizer
    → mitra_research::report
    → mitra_research::observability
```

Dependencies flow one direction: gateway → supervisor → … → report → observability. No cycles.

## Documentation-only boundary

No Rust modules, traits, crates, or dependencies exist. All signatures and structures above are conceptual guidance inside Markdown only. No implementation is authorized.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem and 22 components.
- [RESEARCH_BUDGETS.md](RESEARCH_BUDGETS.md) — research budgets and stopping conditions.
- [RESEARCH_SECURITY.md](RESEARCH_SECURITY.md) — research threat model and security controls.
- [SOURCE_PROVENANCE.md](SOURCE_PROVENANCE.md) — source registry and lifecycle.
- [EVIDENCE_MODEL.md](EVIDENCE_MODEL.md) — claim and evidence models.
