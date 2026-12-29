# Integration Contract

UEE defines versioned interchange and reusable validation. Host applications retain their domain authority and primary stores.

## Supported profile

- **IMIA coverage export v1.0.0:** see [IMIA Integration Contract v1](IMIA_INTEGRATION_V1.md) and [JSON Schema](../schemas/imia-coverage-export.v1.schema.json).
- IMIA's six dimensions are Detection, Classification, Handling, Evidence, Recovery, and Governance.
- The adapter preserves IMIA's source statuses and applicability decisions. It does not rewrite IMIA's registry, lifecycle journal, evidence store, approvals, or TECT-X controller.
- An IMIA `PASS` remains a host-reported pass. It is not promoted to UEE `Verified` without digest-backed evidence and the relevant verifier assurance.

## Host responsibilities

The host application remains authoritative for domain-specific eventuality definitions and applicability; actor identity and authorization; primary event/evidence persistence; key custody/signing; claim, experiment, and workflow state; and whether independent reproduction is mandatory.

UEE validates interchange structure and compatibility. It does not grant authority to promote a host application's claim or workflow state.

## Failure behavior

Consumers reject malformed identifiers, duplicate identifiers, invalid source/test commits, invalid applicability combinations, missing exclusion reasons, missing PASS provenance, and unsupported schema versions. Unknown schema versions fail closed.

No consumer should infer that an omitted event or dimension is satisfied.
