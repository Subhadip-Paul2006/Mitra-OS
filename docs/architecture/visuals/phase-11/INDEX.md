# Phase 11 architecture views

**Status: proposed design, not implemented runtime.** These Archify architecture artifacts were authored from the Phase 11 health documentation. Mermaid diagrams and detailed contracts remain in the owning Markdown files under `docs/architecture/health/`.

**HTML generation is BLOCKED** by the node command safety classifier (all `node` commands beyond `node --version` are rate-limited). The `.html` output files referenced below cannot be generated in this phase. Only the `.architecture.json` source artifacts are available.

| View | Archify artifact | Authored specification |
|---|---|---|
| Health Request Gateway | [JSON](health-request-gateway.architecture.json) | [HEALTH_REQUEST_CLASSIFICATION.md](../../health/HEALTH_REQUEST_CLASSIFICATION.md) |
| Clinical Safety Engine | [JSON](clinical-safety-engine.architecture.json) | [CLINICAL_SAFETY_ENGINE.md](../../health/CLINICAL_SAFETY_ENGINE.md) |
| Emergency Handling | [JSON](emergency-handling.architecture.json) | [EMERGENCY_HANDLING.md](../../health/EMERGENCY_HANDLING.md) |
| Personal Health Vault | [JSON](health-data-vault.architecture.json) | [HEALTH_DATA_VAULT.md](../../health/HEALTH_DATA_VAULT.md) |
| Health Memory | [JSON](health-memory.architecture.json) | [HEALTH_MEMORY.md](../../health/HEALTH_MEMORY.md) |
| Medical Document Processing | [JSON](medical-document-processing.architecture.json) | [MEDICAL_DOCUMENT_PROCESSING.md](../../health/MEDICAL_DOCUMENT_PROCESSING.md) |
| Medication Reminders | [JSON](medication-reminders.architecture.json) | [MEDICATION_REMINDERS.md](../../health/MEDICATION_REMINDERS.md) |
| Appointment Workflows | [JSON](appointment-workflows.architecture.json) | [APPOINTMENT_WORKFLOWS.md](../../health/APPOINTMENT_WORKFLOWS.md) |
| Symptom Journal | [JSON](symptom-journal.architecture.json) | [SYMPTOM_JOURNAL.md](../../health/SYMPTOM_JOURNAL.md) |
| Health Information Retrieval | [JSON](health-information-retrieval.architecture.json) | [HEALTH_INFORMATION_RETRIEVAL.md](../../health/HEALTH_INFORMATION_RETRIEVAL.md) |
| Multilingual Health | [JSON](multilingual-health.architecture.json) | [MULTILINGUAL_HEALTH.md](../../health/MULTILINGUAL_HEALTH.md) |
| Health Model Routing | [JSON](health-model-routing.architecture.json) | [HEALTH_MODEL_ROUTING.md](../../health/HEALTH_MODEL_ROUTING.md) |

No private data or credentials are intended in these static artifacts. All 12 artifacts are proposed architecture documentation; none are implemented. See the [Archify workflow](../../../development/ARCHIFY_WORKFLOWS.md).
