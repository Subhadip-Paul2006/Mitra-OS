# Privacy and Regulatory Research — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Research applicable legal and regulatory frameworks using authoritative sources. Do not claim universal compliance. Document applicability assumptions, jurisdiction, effective dates, consent requirements, data subject rights, security obligations, regulatory uncertainties, and the need for qualified legal and clinical review.

## Regulatory frameworks considered

| # | Framework | Applicability | Status |
|---|-----------|---------------|--------|
| 1 | India's Digital Personal Data Protection (DPDP) framework | Potentially applicable if processing Indian users' personal data | UNVERIFIED |
| 2 | Applicable Indian health-data guidance | Potentially applicable to health data in India | UNVERIFIED |
| 3 | ABDM (Ayushman Bharat Digital Mission) requirements | Potentially relevant where relevant to Indian health digital infrastructure | UNVERIFIED |
| 4 | Medical device software classification | Potentially applicable if software qualifies as a medical device | UNVERIFIED |
| 5 | GDPR | Potentially applicable only if future EU deployment and processing EU residents' data | UNVERIFIED |
| 6 | HIPAA | Applicable only where actual US covered-entity or business-associate relationships make it relevant | UNVERIFIED |

No universal compliance is claimed. Each framework's applicability is an assumption requiring qualified legal review.

## Regulatory documentation requirements

| # | Requirement | Description |
|---|-------------|-------------|
| 1 | Applicability assumptions | Document which frameworks are assumed to apply and why |
| 2 | Jurisdiction | Document the jurisdiction(s) in which the framework is considered applicable |
| 3 | Effective dates | Document effective dates of relevant provisions (where known) |
| 4 | Consent requirements | Document consent requirements under each applicable framework |
| 5 | Data subject rights | Document data subject rights (access, correction, deletion, portability) |
| 6 | Security obligations | Document security obligations under each applicable framework |
| 7 | Regulatory uncertainties | Document uncertainties and areas requiring legal review |
| 8 | Qualified legal and clinical review | Document the need for qualified legal and clinical review before implementation |

## Privacy principles

1. **Health data local by default.** Health data is kept on the user's device unless explicit consent is given for transmission.
2. **Explicit consent.** Consent for health data collection, storage, sharing, and cloud processing is explicit, recorded, and revocable.
3. **Data minimization.** Only health data the user explicitly enters or imports is stored.
4. **Purpose limitation.** Health data is used only for the purposes the user has consented to.
5. **Access control.** Health data access is consent-gated and audited.
6. **Retention and deletion.** Health data retention is defined; user deletion requests are honored; deletion completeness is verified.
7. **No silent sharing.** Health data is never silently shared with third parties, caregivers, or cloud services without explicit consent.
8. **Medical data not transmitted to free AI providers.** Medical data is never transmitted to free AI providers without explicit consent (Phase 03 principle).

## Consent requirements (proposed)

| Consent type | Required for | Revocable |
|--------------|--------------|-----------|
| Health data collection | Storing user-entered health data | Yes |
| Health data sharing | Sharing with caregivers or third parties | Yes |
| Cloud processing | Transmitting health data to cloud models | Yes |
| Caregiver access | Granting caregiver access to health data | Yes |
| Calendar integration | Reading calendar for appointment reminders | Yes |

## Regulatory uncertainties

- Whether Mitra Health software qualifies as a medical device under any jurisdiction — UNVERIFIED; requires legal review.
- Which Indian health-data guidance applies — UNVERIFIED; requires legal review.
- Whether GDPR applies — depends on future EU deployment; UNVERIFIED.
- Whether HIPAA applies — depends on actual US covered-entity/business-associate relationships; UNVERIFIED.
- ABDM integration requirements — UNVERIFIED.

## Need for review

Before any implementation:
- Qualified legal review of applicable privacy and regulatory frameworks.
- Qualified clinical review of health safety boundaries.
- Verification of consent and data subject rights implementation.
- Verification of deletion and revocation completeness.

## Documentation-only boundary

Privacy and regulatory research is proposed architecture documentation. No compliance has been verified. No legal or clinical review has been performed. Implementation requires explicit owner authorization and qualified legal and clinical review.

## Open decisions

- Applicable regulatory frameworks — all UNVERIFIED; require legal review.
- Medical device software classification — UNVERIFIED.
- Consent management implementation approach — UNVERIFIED.
- Data subject rights verification — to be defined.
