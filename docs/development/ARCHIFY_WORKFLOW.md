# Archify and Mermaid workflow

## Purpose

Mitra OS uses Graphify to navigate the repository, Mermaid for editable diagrams in Markdown, and Archify for optional interactive architecture artifacts. All are development tools, not production runtime dependencies.

## Verified Archify source and capability

The [official Archify repository](https://github.com/tt-a1i/archify) and [authoring cookbook](https://github.com/tt-a1i/archify/blob/main/docs/authoring-cookbook.md) describe a Node.js 18+ CLI with schema validation and standalone HTML delivery. A sparse development checkout at `.tools/archify-sparse` is ignored by Git. At revision `f128173`, `node .tools/archify-sparse/archify/bin/archify.mjs doctor` passed on Node 22.23.2. The checked-in [system diagram source](../architecture/visuals/mitra-overview.architecture.json) is authored JSON, not generated from Mermaid or live code; the repository has no commit to pin as source evidence.

The first supported `finalize architecture` run passed schema, delivery and integrity gates but failed browser cleanup because Chrome did not exit. A retry with a separate evidence directory passed all four gates, including the real-browser check. See the [HTML](../architecture/visuals/mitra-overview.html) and [passing receipt](../architecture/visuals/review-2/mitra-overview.finalize-summary.json). Automated gates establish valid delivery; perceptual visual review was not requested or claimed.

## Documentation pattern

Keep one question per view, a compact component map, explicit direction and trust boundaries, and an editable source next to the delivered artifact. Never claim speculative topology is implemented. Keep Mermaid diagrams in the owning Markdown file; use Archify when an interactive standalone view materially improves review. Validate Mermaid syntax and compare every diagram with the registry and prose after changes. See [system architecture](../architecture/SYSTEM_ARCHITECTURE.md) and [context policy](../governance/CONTEXT_POLICY.md).

The local Mermaid parser is development-only: `npm --prefix .tools/mermaid-check install mermaid@12.4.1 jsdom@31.0.1 --no-save --ignore-scripts --cache .tools/npm-cache`, then `node scripts/validate-mermaid.mjs`. The `.tools/` directory is ignored by Git and Graphify. GitHub renders Mermaid fenced blocks in Markdown; use common flowchart, sequence, state, ERD, class, journey and Gantt syntax and keep labels short. See [GitHub's diagram guidance](https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/creating-diagrams).
