# Roadmap

## Stage 0 — Foundation (current)
- [x] Define six independent assurance dimensions.
- [x] Implement Rust data model and local validation.
- [x] Bind evidence metadata to full commit SHA and SHA-256 artifact digest.
- [x] Add negative tests for missing/duplicate dimensions and unsupported verification.
- [ ] Execute CI and record exact-head results.

## Stage 0A — TGA-Ω reference engine (in progress)\n- [x] Add typed ten-dimension TGA-Ω model and comparison engine.\n- [x] Add recursive hierarchy validation and hierarchy paths.\n- [x] Preserve missing, unknown, contradictory, and unexpected outcomes distinctly.\n- [x] Add required relationship comparison and hard-constraint blocking.\n- [x] Publish formal specification, acceptance standard, and JSON report schema.\n- [ ] Execute exact-head CI and independent review.\n- [ ] Add domain adapters, target-absence constraints, and cross-subsystem propagation.\n\n## Stage 1 — Canonical taxonomy
- [ ] Establish taxonomy governance and ownership.
- [ ] Define canonical eventuality identifiers and precise definitions.
- [ ] Map each eventuality to applicable system boundaries.
- [ ] Version taxonomy changes and preserve deprecated identifiers.
- [ ] Do not treat the proposed E001–E160 range as normative until reviewed.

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
