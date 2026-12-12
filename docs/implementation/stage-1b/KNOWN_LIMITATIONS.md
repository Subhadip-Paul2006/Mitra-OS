# Known Limitations — Stage 1B

**Project:** Mitra OS
**Stage:** 1B
**Date:** 2026-12-11

## Limitations (by design)

| # | Limitation | Reason | Deferred to |
|---|---|---|---|
| L-01 | No full scheduler (Scheduled/Queued/Admitted task scheduling) | Not in Stage 1B scope; execution boundary limited | Stage 03+ |
| L-02 | No real Windows command execution | Stage 1B restriction: no arbitrary command execution | Stage 03+ |
| L-03 | No arbitrary filesystem operations | Stage 1B restriction | Stage 03+ |
| L-04 | No browser automation | Stage 1B restriction | Stage 03+ |
| L-05 | No external connectors | Stage 1B restriction | Stage 06+ |
| L-06 | No AI model inference | Stage 1B restriction | Phase 03+ |
| L-07 | No autonomous coding agents | Stage 1B restriction | Phase 09+ |
| L-08 | No medical assistance | Stage 1B restriction | Phase 11+ |
| L-09 | No network services | Stage 1B restriction | Stage 03+ |
| L-10 | No desktop GUI | Stage 1B restriction | Phase 12+ |
| L-11 | No privileged process control | Stage 1B restriction | Stage 10+ |
| L-12 | No background Windows services | Stage 1B restriction | Stage 03+ |
| L-13 | In-memory `TaskTable` retained for non-durable use | SQLite is the durable path; `TaskTable` kept for backward compatibility | Stage 02+ |
| L-14 | No secret vault / DPAPI integration | Deferred per AGENTS.md; Stage 1B handles no secrets | Stage 0 Loop E |
| L-15 | No process sandboxing | Consistent with 4 GB constraint; deferred per ADR-0069 | Stage 03+ |

## Not implemented (explicitly out of scope)

- Commit, push, stage, reset, or clean Git (not authorized)
- Deletion of untracked documentation (not authorized)
- Paid API calls (not authorized)
- Bypassing security classifiers (not authorized)
- Dependency additions without justification and approval (rusqlite was the only addition, pre-approved)

## Cross-refs

[[PERSISTENCE_DESIGN]], [[IMPLEMENTATION_SUMMARY]], [[SECURITY_REVIEW]]
