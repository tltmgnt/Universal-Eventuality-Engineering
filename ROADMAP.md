# Roadmap

## Stage 0 — Foundation
- [x] Define six independent assurance dimensions.
- [x] Implement Rust data model and local validation.
- [x] Bind evidence metadata to exact source commits and SHA-256 artifact digests.
- [x] Add negative tests for malformed evidence and incomplete assessments.
- [x] Execute Rust CI on the canonical taxonomy branch.

## Stage 1 — Governed taxonomy
- [x] Reserve E001–E160 without inventing meanings.
- [x] Enforce lifecycle metadata, uniqueness, and namespace completeness.
- [x] Generate 960 initial NOT_ASSESSED obligations and a deterministic matrix.
- [ ] Establish named taxonomy authority and approve definitions.
- [ ] Define event applicability profiles and versioned change history.

## Stage 2 — Host integration contracts
- [x] Publish IMIA coverage export contract v1.0.0.
- [x] Preserve IMIA's six dimensions and applicability/exclusion semantics.
- [x] Add Rust adapter validation, JSON Schema, fixture, and negative compatibility tests.
- [ ] Validate against an export generated directly by IMIA CI.
- [ ] Add digest-backed evidence envelope and independent-verifier provenance.
- [ ] Publish ResearchOS integration profile.

## Stage 3 — Durable evidence and recovery
- [ ] Append-only evidence event format.
- [ ] Content-addressed evidence storage.
- [ ] Idempotency and duplicate-intent handling.
- [ ] Crash-safe write protocol and reconciliation.
- [ ] Tamper-evident chain and independent integrity verification.

## Stage 4 — Authorization and governance
- [ ] Identity and role-policy integration contracts.
- [ ] Approval request digest binding.
- [ ] One-time approval consumption semantics.
- [ ] Crash reconciliation after consumption.
- [ ] Key custody and revocation model.

## Stage 5 — Verification
- [ ] Property-based and mutation testing.
- [ ] Fault injection: partial writes, stale heads, process crashes, storage loss.
- [ ] Independent implementation and reproduction.
- [ ] Lean proofs for core invariants.
- [ ] Rust-to-Lean refinement and security review.

## Stage 6 — Integration and scale
- [ ] IMIA clean-export round-trip test.
- [ ] ResearchOS adapter and compatibility tests.
- [ ] Versioned schema migration policy.
- [ ] Performance and scale benchmarks.
