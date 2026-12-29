# Architecture

## Six-dimensional eventuality assurance

For each eventuality (e_i), UEE tracks six independent assessments:

`A(e_i) = (D, C, H, E, R, G)`

- **Detection (D):** observe the event or condition.
- **Classification (C):** identify its type, severity, scope, and uncertainty.
- **Handling (H):** apply the defined safe response or terminate safely.
- **Evidence (E):** preserve inputs, outputs, provenance, digests, and negative results.
- **Recovery (R):** restore or reconcile safely without erasing history.
- **Governance (G):** enforce identity, authority, approvals, and permitted state transitions.

No aggregate percentage may conceal a critical unverified dimension. Coverage dimensions are independent obligations, not a weighted score.

## Canonical taxonomy registry

The versioned registry reserves E001–E160 and derives six `NOT_ASSESSED` obligations for each identifier (960 total). Reserved IDs are namespace slots, not approved definitions. A slot gains meaning only through a proposed definition with an owner and rationale, followed by an explicit approval record. Deprecated and superseded definitions remain addressable; identifiers are never silently recycled.

The Rust validator enforces lifecycle metadata, identifier uniqueness, complete E001–E160 coverage, and supersession references. The JSON Schema validates record shape; it does not replace Rust's cross-record invariants or the external governance authority.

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

The Rust core validates local record consistency. It does not yet enforce monotonic history, event-store append-only semantics, identity, signatures, revocation, or independent reproduction. Those remain separate implementation stages.

## Trust boundaries

1. **Evidence producer** — may be faulty or adversarial.
2. **Evidence storage** — must preserve bytes and provenance.
3. **Verifier** — must be independent of the producer where the assurance contract requires it.
4. **Governance authority** — controls state promotion and must be explicitly identified by the host.
5. **Source revision** — must be immutable and resolvable.

## Application integration

Applications should consume versioned UEE contracts through adapters. UEE must not become the authority for an application's scientific claim, user identity, approvals, or domain-specific event store.
