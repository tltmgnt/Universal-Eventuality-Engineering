# Universal Eventuality Engineering (UEE) Ω∞

A reusable, evidence-driven framework for identifying, modeling, testing, recovering from, and governing system eventualities.

> **Maturity:** experimental engineering foundation. Rust validation and CI are implemented; taxonomy definitions, production security controls, formal refinement, independent reproduction, and complete host integrations remain subject to their own gates.

## Mission

UEE provides reusable standards, schemas, contracts, reference algorithms, tests, and formal specifications for systems whose failures may arise from normal operation, concurrency, interruption, partial persistence, adversarial inputs, authority boundaries, or recovery.

It separates six independent assurance dimensions:

1. **Detection**
2. **Classification**
3. **Handling**
4. **Evidence**
5. **Recovery**
6. **Governance**

A mapped test is not a verified control. A test's existence is not evidence that it passed. Missing evidence is never PASS.

## Repository boundaries

- UEE owns reusable versioned schemas, contracts, reference algorithms, tests, and formal specifications.
- IMIA and ResearchOS remain independent applications and may consume versioned UEE contracts.
- UEE does not duplicate application-specific event stores, approval registries, identity/authorization systems, or TECT-X controllers.
- Integration adapters preserve host authority, applicability, provenance, and status semantics.

## Current implementation

- Rust workspace and assurance model.
- Governed E001–E160 reserved-ID registry; definitions remain subject to approval.
- 960 initial NOT_ASSESSED obligations across six dimensions.
- Commit-bound evidence metadata and SHA-256 artifact digests.
- IMIA coverage export contract v1.0.0 with applicability-preserving Rust validation and JSON Schema.
- CI checks formatting, tests, taxonomy/matrix consistency, schema/fixture validity, and Clippy.
- Lean specification scaffold; substantive proof and Rust refinement remain pending.

## Quick start

```bash
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p uee-core --bin uee-validate-taxonomy -- taxonomy/registry.v1.json
```

## IMIA integration

See [IMIA Integration Contract v1](docs/IMIA_INTEGRATION_V1.md). The adapter preserves IMIA's six dimension statuses and applicability decisions. An IMIA source `PASS` is not automatically UEE `Verified`: the current IMIA coverage model does not include a digest of exact evidence bytes.

## Status

| Area | Status |
|---|---|
| Rust assurance model | Initial implementation |
| E001–E160 namespace | Reserved IDs; definitions await governed review |
| Assessment obligations | 960 NOT_ASSESSED baseline entries |
| IMIA coverage contract | v1.0.0 implemented; exact-head CI pending |
| ResearchOS adapter | Not implemented |
| Lean proofs/refinement | Specification scaffold; pending |
| Security review/independent reproduction | Pending |

See [ROADMAP.md](ROADMAP.md), [ARCHITECTURE.md](docs/ARCHITECTURE.md), [TAXONOMY_GOVERNANCE.md](docs/TAXONOMY_GOVERNANCE.md), and [EVENTUALITY_MASTER_MATRIX.md](docs/EVENTUALITY_MASTER_MATRIX.md).

## License

MIT. See [LICENSE](LICENSE).
