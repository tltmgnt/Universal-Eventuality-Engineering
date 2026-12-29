# Contributing

## Engineering rules

1. Inspect the current implementation and tests before changing behavior.
2. State the invariant and failure mode addressed by every nontrivial change.
3. Prefer minimal changes with regression tests.
4. Keep Rust as the primary executable implementation language.
5. Use Lean for formal specifications and proofs; do not confuse runtime tests with proofs.
6. Missing, stale, failed, or inconclusive evidence is never PASS.
7. Bind assurance claims to exact commits and reproducible artifacts.
8. Preserve negative and inconclusive outcomes.
9. Do not claim complete E001–E160 coverage until the canonical taxonomy is approved and each applicable dimension is independently evidenced.

## Local checks

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Pull requests

Include:
- problem statement and affected invariant;
- before/after behavior;
- regression and adversarial tests;
- exact commit and test evidence;
- known limitations and untested eventualities.
