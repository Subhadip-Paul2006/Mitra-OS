# Documentation and diagram standards

## Authority and scope

The [master PRD](../requirements/MASTER_PRD.md) owns product requirements; [architecture views](../architecture/SYSTEM_ARCHITECTURE.md) own design intent; the [subsystem registry](../../registry/subsystems.toml) owns identifiers and declared dependencies; ADRs record alternatives and status. Cross-link rather than copying full sections. Mark unverified claims and separate a proposed interface from implemented code.

## Architecture document contract

For each major design view, state purpose and scope, component responsibilities, a focused Mermaid diagram where useful, data flow or lifecycle, trust boundary, resource implications, failures, dependencies, acceptance criteria, open decisions and references. Omit a section when genuinely inapplicable. Keep each diagram focused on one question and consistent with prose and the registry.

Use GitHub-compatible Mermaid fenced blocks. Prefer short labels and standard flowchart, sequence, state, ERD, class, journey and Gantt syntax. Avoid styling or experimental syntax needed only by one renderer. Run `node scripts/validate-mermaid.mjs` with the [development-only setup](../development/ARCHIFY_WORKFLOW.md), then review the arrows against the document. Parser success does not prove the diagram is semantically correct or visually clear.

Graphify provides repository navigation; Archify provides optional interactive architecture views; Mermaid remains the Markdown source of diagrams. No tool is a production dependency. The [Archify workflow](../development/ARCHIFY_WORKFLOW.md) records validation gates and source limitations.
