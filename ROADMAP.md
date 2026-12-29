# Roadmap

## Stage 0 — Foundation (current)
- [x] Define six independent assurance dimensions.
- [x] Implement Rust data model and local validation.
- [x] Bind evidence metadata to full commit SHA and SHA-256 artifact digest.
- [x] Add negative tests for missing/duplicate dimensions and unsupported verification.
- [ ] Execute CI and record exact-head results.

## Stage 1 — Canonical taxonomy
- [x] Reserve E001–E160 in a versioned registry without inventing meanings.
- [x] Enforce lifecycle metadata, unique identifiers, and complete namespace validation.
- [x] Generate 960 initial NOT_ASSESSED obligations (160 × six dimensions).
- [x] Publish the 160 × 6 assessment matrix.
- [ ] Establish named taxonomy governance authority and review procedure.
- [ ] Propose and approve definitions with evidence, ownership, rationale, and approval references.
- [ ] Map approved eventualities to system boundaries and applicability profiles.
- [ ] Version taxonomy changes and preserve deprecated/superseded definitions.

## Stage 2 — Durable evidence
- [ ] Append-only evidence event format.
- [ ] Content-addressed evidence storage.
- [ ] Idempotency and duplicate-intent handling.
- [ ] Crash-safe write protocol and reconciliation.
- [ ] Tamper-evident chain and independent integrity verification.

## Stage 3 — Authorization and governance
- [ ] Identity and role-policy integration contracts.
- [ ] Approval request digest binding.
- [ ] One-time approval consumption semantics.
- [ ] Crash reconciliation after consumption.
- [ ] Key custody and revocation model.

## Stage 4 — Verification
- [ ] Property-based and mutation testing.
- [ ] Fault injection: partial writes, stale heads, process crashes, storage loss.
- [ ] Independent implementation and reproduction.
- [ ] Lean proofs for core invariants.
- [ ] Threat model and security review.

## Stage 5 — Integration
- [ ] IMIA adapter and compatibility tests.
- [ ] ResearchOS adapter and compatibility tests.
- [ ] Versioned schemas and migration policy.
- [ ] Performance and scale benchmarks.
