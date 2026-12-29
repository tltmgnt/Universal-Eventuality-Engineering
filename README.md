# Universal Eventuality Engineering (UEE) Ω∞

A reusable, evidence-driven framework for identifying, modeling, testing, recovering from, and governing system eventualities.

> **Maturity:** initial scaffold / experimental. The reference Rust library and tests are an initial implementation, not a certified assurance product. No canonical E001–E160 taxonomy is asserted by this repository yet.

## Mission

UEE provides a common engineering discipline for systems whose failures may arise from normal operation, concurrency, interruption, partial persistence, adversarial inputs, authority boundaries, or recovery.

It separates six assurance dimensions:

1. **Detection** — can the system observe the eventuality?
2. **Classification** — can it identify and distinguish the condition?
3. **Handling** — is there a defined, safe response?
4. **Persistence** — is the event and its outcome durably recorded?
5. **Governance** — are authority, approval, and state-transition rules enforced?
6. **Verification** — is there reproducible evidence that the control works?

A mapped test is not a verified control. A test's existence is not evidence that it passed. Missing evidence is never PASS.

## Repository boundaries

- UEE owns reusable schemas, contracts, reference algorithms, tests, and formal specifications.
- IMIA and ResearchOS remain independent applications and may consume versioned UEE contracts.
- UEE does not duplicate application-specific event stores, approval registries, or TECT-X controllers.
- Integration adapters must preserve the authority and provenance of their host systems.

## Current implementation

- Rust workspace with the `uee-core` assurance model and the `tga-omega` analysis engine.
- TGA-Ω typed ten-dimension gap analysis, recursive hierarchy validation, directed relationship comparison, uncertainty preservation, weighted reporting, and hard-constraint blocking.
- Formal specification, 10/10 acceptance standard, and JSON report schema in `docs/` and `schemas/`.
- Six independent coverage dimensions per eventuality.
- Evidence records bound to an exact source commit and content digest.
- Explicit status distinctions; no automatic promotion from mapping to verification.
- Lean specification sketch for core evidence and status invariants.
- CI workflow for Rust tests and formatting.

## TGA-Ω usage

Add `tga-omega` as a workspace dependency, then construct an observed model and a target model:

```rust
use tga_omega::{analyze, Element, ElementState, GapDimension, SystemModel};

let observed = SystemModel {
    model_id: "service".into(),
    revision: "observed-revision".into(),
    elements: vec![Element {
        id: "authentication".into(),
        dimension: GapDimension::Functional,
        description: "Authentication capability".into(),
        parent_id: None,
        state: ElementState::Unknown,
        weight: 1.0,
        hard_constraint: true,
        evidence_refs: vec![],
    }],
    relationships: vec![],
};

let target = SystemModel {
    model_id: "service-target".into(),
    revision: "target-revision".into(),
    elements: vec![Element {
        id: "authentication".into(),
        dimension: GapDimension::Functional,
        description: "Authentication capability".into(),
        parent_id: None,
        state: ElementState::Present,
        weight: 1.0,
        hard_constraint: true,
        evidence_refs: vec![],
    }],
    relationships: vec![],
};

let report = analyze(&observed, &target)?;
assert!(report.hard_blocked);
# Ok::<(), tga_omega::ModelError>(())
```

The example deliberately produces an unresolved hard gap because the observed state is unknown. See the [formal specification](docs/TGA_OMEGA_FORMAL_SPEC_V1.md) for comparison and scoring semantics.

## Quick start

```bash
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

The Lean files are specification artifacts; proof completeness and compiler verification are pending.

## Coverage semantics

Each eventuality has six independent dimension records. Initial states are `NotAssessed`. `Mapped` means a requirement/control mapping exists. `Verified` is valid only when a passing evidence record is attached and bound to an exact commit. A failed, inconclusive, stale, or absent artifact cannot satisfy verification.

The initial implementation deliberately does **not** pre-populate E001–E160 with invented meanings. Canonical identifiers and definitions must be reviewed and approved before being declared normative.

## Status

| Area | Status |
|---|---|
| Rust assurance model | Initial implementation |
| TGA-Ω analysis engine | Initial implementation; independent validation pending |
| Unit tests | Authored; CI execution pending |
| E001–E160 taxonomy | Not yet established in this repository |
| External application adapters | Not implemented |
| Lean proofs | Specification sketch; pending |
| Security review | Pending |
| Independent reproduction | Pending |

## Roadmap

See [ROADMAP.md](ROADMAP.md), [ARCHITECTURE.md](docs/ARCHITECTURE.md), [TGA-Ω Formal Specification](docs/TGA_OMEGA_FORMAL_SPEC_V1.md), [TGA-Ω Acceptance Standard](docs/TGA_OMEGA_ACCEPTANCE_STANDARD_V1.md), and [CONTRIBUTING.md](CONTRIBUTING.md).

## License

MIT. See [LICENSE](LICENSE).
