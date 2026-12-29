# Integration Contract

## Purpose

This document defines the boundary for applications consuming UEE v1. The assessment schema is explicitly versioned; consumers must fail closed on an unsupported version.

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

A host may export an eventuality assessment conforming to `schemas/eventuality.schema.json`. Version 1.0.0 requires:
- `schema_version: "1.0.0"`;
- stable eventuality identifier;
- exactly one assessment for each of the six UEE dimensions;
- exact source commit;
- SHA-256 digest of exact evidence bytes;
- evidence outcome and artifact locator.

The JSON Schema and Rust validator both enforce the six distinct dimensions. The host's own catalog remains authoritative for the meaning, ownership, applicability, and lifecycle of each eventuality.

## Failure behavior

Consumers must reject malformed identifiers, duplicate or missing dimensions, unsupported schema versions, invalid commit identifiers, malformed digests, and VERIFIED records without passing evidence. Unknown schema versions must fail closed; compatibility must be implemented explicitly rather than inferred.

## Compatibility policy

Version 1.0.0 is the first explicit wire-contract version. Additive optional fields may be considered in a compatible minor schema revision. Changes to required fields, dimension semantics, or validation meaning require a new major schema version and migration notes. No consumer should infer that a field omitted from an export is satisfied.
