# Integration Contract

## Purpose

This document defines the initial boundary for applications consuming UEE. It is intentionally small until schema versioning and compatibility tests are implemented.

## Host responsibilities

The host application remains authoritative for:
- domain-specific eventuality definitions and applicability;
- actor identity, role policy, and authorization;
- primary event and evidence persistence;
- cryptographic key custody and signing;
- claim, experiment, and workflow state;
- deciding whether independent reproduction is mandatory.

UEE validates assessment record structure. It does not grant authority to promote a host application's claim or workflow state.

## Data exchange

A host may export an eventuality assessment conforming to `schemas/eventuality.schema.json`. The host must preserve:
- stable eventuality identifier and taxonomy version;
- lifecycle state and approval provenance for approved definitions;
- explicit taxonomy/schema version;
- one assessment per applicable dimension (Detection, Classification, Handling, Evidence, Recovery, Governance);
- exact source commit;
- digest of exact evidence bytes;
- outcome and artifact locator.

## Failure behavior

Consumers must reject malformed identifiers, duplicate dimensions, missing dimensions, invalid commit identifiers, malformed digests, and VERIFIED records without passing evidence. Unknown schema versions must fail closed or enter an explicitly documented compatibility path.

## Compatibility policy

Schema changes will be versioned. Breaking changes require a new major schema version and migration notes. No consumer should infer that a field omitted from an export is satisfied.
