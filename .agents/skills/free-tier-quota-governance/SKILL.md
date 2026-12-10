---
name: free-tier-quota-governance
description: Verified free quotas and fail-closed routing.
---

# free-tier-quota-governance

Activate only when work directly concerns verified free quotas and fail-closed routing.
Required inputs: task acceptance criteria, scoped AGENTS.md, exact source, tests and resource constraints.
Workflow: inspect the relevant boundary; make the smallest safe change; check authorization, cancellation and resource limits; update owning docs.
Verification: run applicable focused tests and repository validation. Record commands and actual results.
Failure handling: reproduce, investigate, repair and rerun with bounded attempts. Mark unverified or blocked work PARTIAL.
Output: changed files, evidence, security/resource impact and remaining risk. Follow root AGENTS.md.
