# IMIA Integration Contract v1

## Purpose and authority boundary

UEE accepts a versioned export of IMIA's existing six-dimensional eventuality coverage. This is an interchange and validation contract, not a migration of authority.

- IMIA remains authoritative for E001–E160 meanings, applicability, lifecycle, event journal, evidence store, actor identity, authorization, approvals, TECT-X, and claim/workflow state.
- UEE owns the versioned interchange schema, reusable structural validation, and cross-host compatibility tests.
- Importing an IMIA record does not authorize a state transition, alter IMIA persistence, or certify a scientific/mathematical claim.

## Version 1.0.0 payload

Schema: `schemas/imia-coverage-export.v1.schema.json`.

The bundle carries `schema_version`, `taxonomy_version`, `source_repository`, `source_commit`, and event coverage rows. Each row preserves IMIA's fields: `event_id`, `applicable`, six dimension statuses, optional `exclusion_reason`, `implementation_ref`, `test_ref`, and `tested_commit`.

The six dimensions are exactly Detection, Classification, Handling, Evidence, Recovery, Governance. This matches IMIA's current `EventCoverage` model; it does not redefine either system's dimension semantics.

## Applicability and status crosswalk

| IMIA source status | UEE interpretation | Promotion rule |
|---|---|---|
| `NOT_IMPLEMENTED` | Host reports no implementation | Preserve as source status; may be summarized as unmapped, never verified |
| `NOT_TESTED` | Host has not tested the control | Preserve as source status; never pass |
| `PASS` | Host-reported test pass | Preserve as `host_reported_pass`; **not** UEE `Verified` |
| `FAIL` | Host-reported failure | Preserve as `host_reported_fail`; do not infer regression history |
| `BLOCKED` | Host reports a verification blocker | Preserve as blocked |
| `NOT_APPLICABLE` | Explicit applicability exclusion | Valid only when `applicable=false`, all six dimensions are excluded, and a non-empty reason is supplied |

A source `PASS` requires implementation reference, test reference, and a full tested commit SHA. UEE still does not promote it to `Verified`: the current IMIA coverage row does not carry the digest of the exact evidence bytes. Digest-backed evidence import and independent verifier provenance are a later contract extension.

A source `FAIL` is not automatically `RegressionDetected`; that status requires evidence of a previously satisfied condition and a subsequent regression.

## Validation and failure behavior

The Rust adapter rejects unsupported schema versions, malformed source/test commits, invalid IDs, duplicate IDs, partial applicability exclusions, exclusions without reasons, and PASS rows missing provenance. The JSON Schema independently checks shape, enums, ID syntax, and applicability consistency. Unknown fields fail closed.

An absent row is not an implicit pass or exclusion. A missing event remains unassessed by the host's own completeness policy.

## Compatibility policy

Version 1 is additive only within its declared optional reference fields. Any change to dimension names/order/meaning, status semantics, or applicability rules requires a new major schema version and explicit migration tests. Consumers must pin the schema version and must not silently coerce unknown statuses.

## Example and tests

`fixtures/imia-coverage-export.v1.json` contains one host-reported PASS and one justified exclusion. Rust tests exercise positive import, duplicate IDs, malformed SHAs, missing PASS provenance, unsupported versions, and invalid applicability combinations.
