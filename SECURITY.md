# Security Policy

## Scope

UEE is an experimental engineering framework. It is not currently certified, production-hardened, or suitable as the sole safety control for high-consequence systems.

## Reporting

Please report suspected vulnerabilities privately through GitHub's repository security advisory feature when available. Do not publish exploit details before maintainers have had an opportunity to assess and coordinate a fix.

## Security invariants

- Missing evidence is never interpreted as PASS.
- A mapped control is not a verified control.
- Verification evidence must identify an immutable source commit and the digest of exact artifact bytes.
- Failed and inconclusive outcomes remain visible.
- Application identity, authorization, key custody, and domain-specific state remain host responsibilities unless a future reviewed contract explicitly delegates them.

## Current limitations

The initial Rust crate validates local record structure. It does not yet provide authenticated evidence ingestion, signed attestations, secure key management, append-only remote storage, anti-rollback protection, or independent execution. Do not use its `Verified` status as a standalone security certification.
