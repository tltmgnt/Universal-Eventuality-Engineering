# TGA-Ω 10/10 Acceptance Standard v1.0

## Scoring policy

A dimension is not rated 10/10 because a design document describes it. Each dimension requires a specification, implementation where applicable, positive and negative tests, evidence, limitations, and independent review. A critical unresolved defect blocks a 10/10 rating for the affected dimension.

The ten dimensions are independently gated. Strong performance in one dimension cannot compensate for failure in another.

## Acceptance matrix

| # | Dimension | Required artifacts | Minimum acceptance tests |
|---|---|---|---|
| 1 | Conceptual originality | Prior-art comparison, contribution statement, domain boundary | Independent comparison; counterexamples where TGA-Ω adds no value are recorded |
| 2 | Mathematical foundation | Typed state space, operators, assumptions, propositions, proof status | Property tests; counterexamples; formal proofs for claimed invariants |
| 3 | Systems architecture | Component model, schemas, interfaces, threat boundaries | Contract tests; compatibility tests; failure isolation |
| 4 | Recursive analysis | Hierarchy model, dependency graph, propagation specification | Deep hierarchy; cycle rejection; cross-boundary edge tests; scale tests |
| 5 | Eventuality coverage | Versioned taxonomy, applicability registry, unknown handling | Boundary, partial, interrupted, adversarial, and unclassified cases |
| 6 | Evidence and verification | Provenance model, digest binding, verifier contracts | Tampering, stale commit, missing artifact, conflicting verifier tests |
| 7 | Agentic implementation | Runtime, planner/executor adapters, policy gates, audit journal | Permission denial, timeout, crash recovery, unsafe action rejection |
| 8 | Scientific rigor | Falsifiable claims, benchmark protocol, controls, uncertainty | Pre-registered comparisons, negative results, independent replication |
| 9 | Operational readiness | Deployment guide, monitoring, resource controls, recovery plan | Load, fault injection, security review, restore and migration drills |
| 10 | Reproducibility | Pinned source/toolchain/configuration, run manifest, artifact store | Fresh-runner reconstruction and independent result comparison |

## Engine v1.0 executable acceptance tests

The Rust reference crate must demonstrate:
- missing target element is reported;
- absent observation is not treated as present;
- unknown observation remains unresolved;
- contradictory observation remains unresolved;
- unexpected elements remain visible without reducing target coverage;
- missing required relationship is reported;
- duplicate semantic relationships are rejected;
- missing parents and hierarchy cycles are rejected;
- invalid, negative, infinite, and NaN weights are rejected;
- hard gaps set hard_blocked regardless of aggregate coverage;
- zero-weight or empty target requirements produce undefined coverage rather than fabricated 100%;
- every report contains explicit limitations;
- deterministic ordering of gap records.

## Evidence record requirements

Every acceptance result must record:
- repository and exact commit;
- toolchain and dependency versions;
- exact command and arguments;
- input model digests;
- exit code and output artifact digests;
- environment and resource limits;
- reviewer or reproducer identity;
- scope and limitations.

A skipped test is not a pass. A passing unit test is not independent reproduction. A local consistency check is not a proof of real-world system completeness.

## Rating states

Use only:
- NOT_ASSESSED
- IN_PROGRESS
- PASS
- FAIL
- BLOCKED
- INCONCLUSIVE
- NOT_APPLICABLE (with justification)

A 10/10 dimension requires PASS for all applicable mandatory criteria and independent review. NOT_APPLICABLE cannot be used to avoid a difficult criterion without a documented scope argument.

## v1.0 known limitations

- Evidence references are not authenticated by the TGA crate.
- The ten dimensions are typed categories; domain semantics remain adapter-defined.
- The normalized gap is a weighted discrepancy ratio, not a probability or universal metric.
- Target absence/prohibition constraints are not yet modeled.
- Causal propagation, transitive dependency impact, and automatic prioritization are not implemented.
- Eventuality enumeration cannot establish exhaustiveness.
- No production agent runtime is implied by this engine.

These limitations are acceptance-visible and must remain in release notes until resolved by tested implementation.
