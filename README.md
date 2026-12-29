# Universal Eventuality Engineering (UEE) Ω∞

A reusable, evidence-driven framework for identifying, modeling, testing, recovering from, and governing system eventualities.

> **Maturity:** initial scaffold / experimental. The reference Rust library and tests are an initial implementation, not a certified assurance product. E001–E160 are reserved registry identifiers; definitions remain unapproved until governed review.

## Mission

UEE provides a common engineering discipline for systems whose failures may arise from normal operation, concurrency, interruption, partial persistence, adversarial inputs, authority boundaries, or recovery.

It separates six assurance dimensions:

1. **Detection** — can the system observe the eventuality?
2. **Classification** — can it identify and distinguish the condition?
3. **Handling** — is there a defined, safe response?
4. **Evidence** — are inputs, outputs, provenance, digests, and negative results preserved?
5. **Recovery** — can the system restore or reconcile safely without erasing history?
6. **Governance** — are authority, approval, and state-transition rules enforced?

A mapped test is not a verified control. A test's existence is not evidence that it passed. Missing evidence is never PASS.

## Repository boundaries

- UEE owns reusable schemas, contracts, reference algorithms, tests, and formal specifications.
- IMIA and ResearchOS remain independent applications and may consume versioned UEE contracts.
- UEE does not duplicate application-specific event stores, approval registries, or TECT-X controllers.
- Integration adapters must preserve the authority and provenance of their host systems.

## Current implementation

- Rust workspace with a small assurance model and validation rules.
- Six independent coverage dimensions per eventuality.
- Evidence records bound to an exact source commit and content digest.
- Explicit status distinctions; no automatic promotion from mapping to verification.
- Lean specification sketch for core evidence and status invariants.
- Versioned E001–E160 reserved-ID registry and Rust validator generating 960 NOT_ASSESSED obligations.
- CI workflow for Rust tests and formatting.

## Quick start

```bash
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p uee-core --bin uee-validate-taxonomy -- taxonomy/registry.v1.json
```

The Lean files are specification artifacts; proof completeness and compiler verification are pending.

## Coverage semantics

Each eventuality has six independent dimension records. Initial states are `NotAssessed`. `Mapped` means a requirement/control mapping exists. `Verified` is valid only when a passing evidence record is attached and bound to an exact commit. A failed, inconclusive, stale, or absent artifact cannot satisfy verification.

The registry reserves E001–E160 without inventing definitions. Each ID produces six NOT_ASSESSED assessment obligations (960 total). Definitions move through Reserved → Proposed → Approved, with Deprecated and Superseded retained as historical states. A reserved identifier is not a canonical definition.

## Status

| Area | Status |
|---|---|
| Rust assurance model | Initial implementation |
| Unit tests | 14 passed on exact feature-branch CI run; revalidate each new commit |
| E001–E160 namespace registry | Reserved IDs; definitions await governed review |
| External application adapters | Not implemented |
| Lean proofs | Specification sketch; pending |
| Security review | Pending |
| Independent reproduction | Pending |

## Roadmap

See [ROADMAP.md](ROADMAP.md), [ARCHITECTURE.md](docs/ARCHITECTURE.md), [TAXONOMY_GOVERNANCE.md](docs/TAXONOMY_GOVERNANCE.md), and [EVENTUALITY_MASTER_MATRIX.md](docs/EVENTUALITY_MASTER_MATRIX.md).

## License

MIT. See [LICENSE](LICENSE).
