# UEE Engineering Curriculum

The curriculum is cumulative and failure-driven. A module is not complete merely because its specification is written; completion requires implementation, exact-head test evidence, adversarial evaluation where relevant, and documented limitations.

| Module | Subject | Completion evidence |
|---|---|---|
| 01 | UEE foundations and assurance boundaries | Architecture review |
| 02 | Universal eventuality taxonomy | Versioned registry, lifecycle validation, 960 generated obligations; definitions still require governed approval |
| 03 | Six-dimensional coverage model (Detection, Classification, Handling, Evidence, Recovery, Governance) | Schema and validator tests |
| 04 | Evidence identity and provenance | Digest and commit-binding tests |
| 05 | Append-only event records | Replay and tamper tests |
| 06 | Durable snapshots and recovery | Crash-injection evidence |
| 07 | Cross-store consistency | Reconciliation tests |
| 08 | Identity, authorization, and approvals | Negative authorization tests |
| 09 | Temporal state-transition assurance | Invariant and model tests |
| 10 | Fault injection and adversarial testing | Reproducible fault campaign |
| 11 | Rust runtime assurance | Exact-head CI and mutation tests |
| 12 | Lean formal specification | Compiled, nontrivial proofs |
| 13 | Rust-to-Lean refinement | Explicit correspondence evidence |
| 14 | Independent reproduction | Distinct implementation/operator/environment |
| 15 | Application integration | Compatibility tests in host repositories |
| 16 | System acceptance and continuous assurance | Reviewed acceptance dossier |

## Completion rule

Every module records: scope, preconditions, implementation, failure modes, regression tests, adversarial tests, evidence commit, verification status, independent reproduction status, and residual risks.


## Current taxonomy engineering cycle

- **Work item:** canonical E001–E160 namespace registry and 960 assessment-obligation foundation.
- **Implementation:** versioned registry, lifecycle validation, executable Rust validator, deterministic obligation generation, checked-in 160 × 6 matrix, and CI drift check.
- **Negative cases:** duplicate identifiers, missing namespace slots, reserved entries carrying invented definitions, missing approval provenance, invalid supersession references, and supersession to a non-approved target.
- **Status:** implementation and exact-head CI verified at `79c69871c470d36aee90dbad9e9ae8dd2444e8fe` by GitHub Actions run [52532528458](https://github.com/tltmgnt/Universal-Eventuality-Engineering/actions/runs/52532528458). Formatting, all 14 Rust unit tests, registry and matrix validation, JSON Schema validation, and Clippy passed. Independent clean-checkout reproduction and Lean compilation remain pending. Module 02 is not complete because the 160 eventuality definitions have not undergone governed review and approval.
- **Residual gaps:** authenticated reviewer identity, append-only change events, applicability profiles, and durable assessment evidence.
