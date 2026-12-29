# Assessment Obligation Inventory

## Purpose

The registry defines a deterministic obligation space for assessing the E001–E160 namespace against six independent assurance dimensions. This document describes the generated inventory; it does not assert that all 160 eventualities are defined.

## Dimensions

| Code | Dimension | Required question |
|---|---|---|
| D | Detection | Can the condition/event be detected, including delayed or partial signals? |
| C | Classification | Can it be identified, scoped, and distinguished from unknown or contradictory events? |
| H | Handling | Is a safe, explicit response or safe termination defined? |
| E | Evidence | Are exact inputs, outputs, provenance, failures, and negative results preserved? |
| R | Recovery | Can interrupted or failed operations be replayed/reconciled without erasing history? |
| G | Governance | Are identity, authority, preconditions, and state transitions enforced? |

## Count and status

- Eventuality namespace slots: 160.
- Dimensions per slot: 6.
- Total generated obligations: 960.
- Initial status of every obligation: `NOT_ASSESSED`.

No numerator or coverage percentage is reported until there are event-specific applicability decisions and evidence-backed assessment states. Unknown, reserved, unreviewed, and untested are not PASS.

## Stable obligation identity

An obligation is identified by the pair:

`(eventuality_id, dimension)`

For example, `(E001, detection)` and `(E001, recovery)` are separate obligations. The current generator materializes these pairs from the validated registry and initializes each status to `not_assessed`. The generated 160-row, six-column view is checked in at [EVENTUALITY_MASTER_MATRIX.md](EVENTUALITY_MASTER_MATRIX.md); the JSON registry remains the source of truth.

## Next work

1. Govern and approve event definitions.
2. Add applicability profiles with explicit justification for any not-applicable dimension.
3. Add executable tests for each approved event/dimension obligation.
4. Bind test artifacts to exact commits and immutable digests.
5. Add durable append-only assessment events and recovery/replay semantics.
6. Calculate coverage per dimension with explicit denominators, exclusions, and evidence status.
