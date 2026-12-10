---
name: native-ffi-engineering
description: C/C++ ABI, unsafe contracts and memory ownership.
---

# native-ffi-engineering

Activate only when work directly concerns c/c++ abi, unsafe contracts and memory ownership.
Required inputs: task acceptance criteria, scoped AGENTS.md, exact source, tests and resource constraints.
Workflow: inspect the relevant boundary; make the smallest safe change; check authorization, cancellation and resource limits; update owning docs.
Verification: run applicable focused tests and repository validation. Record commands and actual results.
Failure handling: reproduce, investigate, repair and rerun with bounded attempts. Mark unverified or blocked work PARTIAL.
Output: changed files, evidence, security/resource impact and remaining risk. Follow root AGENTS.md.
