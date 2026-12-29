# Architecture

## Assurance model

For each eventuality (e_i), UEE tracks six independent assessments:

`A(e_i) = (D, C, H, P, G, V)`

where detection, classification, handling, persistence, governance, and verification are separately assessed. An aggregate percentage must never conceal a critical unverified dimension.

## Evidence binding

A verification record contains:
- an immutable source revision (full Git commit SHA);
- a SHA-256 digest of the exact evidence bytes;
- an artifact locator;
- a declared outcome (pass, fail, inconclusive).

A passing artifact is necessary but not sufficient for a system-level assurance claim. The adopting project must also establish test relevance, execution environment, trustworthiness of the runner, and independent reproduction where required.

## Status rules

- `NotAssessed`: no assessment has been performed.
- `Unmapped`: no control or requirement mapping exists.
- `PartiallyMapped`: mapping is incomplete.
- `Mapped`: mapping exists; it is not proof of operation.
- `Verified`: at least one passing evidence artifact is attached and commit-bound.
- `RegressionDetected`: a previously satisfied condition has regressed.
- `Blocked`: verification cannot proceed due to a known dependency or authority gap.
- `Inconclusive`: available evidence does not establish pass or fail.

The Rust core validates local record consistency. It does not yet enforce monotonic history, event-store append-only semantics, identity, signatures, revocation, or independent reproduction. Those are roadmap items.

## Trust boundaries

1. **Evidence producer** — may be faulty or adversarial.
2. **Evidence storage** — must preserve bytes and provenance.
3. **Verifier** — must be independent of the producer where the assurance contract requires it.
4. **Governance authority** — controls state promotion and must be explicitly identified by the host.
5. **Source revision** — must be immutable and resolvable.

## Application integration

Applications should consume versioned UEE contracts through adapters. UEE must not become the authority for an application's scientific claim, user identity, approvals, or domain-specific event store.
