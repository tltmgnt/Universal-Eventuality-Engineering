# Initial Threat Model

## Assets

- Eventuality definitions and taxonomy versions.
- Assessment status and history.
- Evidence bytes, digests, source commits, and artifact locators.
- Approval and governance decisions made by host applications.
- Reconciliation and recovery records.

## Adversaries and failure sources

- Faulty or compromised test producers.
- Malicious or malformed assessment inputs.
- Stale or substituted artifacts.
- Concurrent writers and stale event-store heads.
- Process termination between related persistence operations.
- Storage corruption, deletion, or rollback.
- Unauthorized actors or compromised signing keys.
- Incorrect taxonomy mappings and false confidence from aggregate scores.

## Initial mitigations

| Threat | Initial control | Remaining gap |
|---|---|---|
| Missing evidence treated as success | VERIFIED requires passing evidence | External artifact authenticity |
| Artifact substitution | SHA-256 digest recorded | Trusted acquisition and immutable storage |
| Mutable source reference | Full commit SHA syntax required | Verify commit exists and is trusted |
| Duplicate dimensions | Rust validator rejects duplicates | JSON Schema alone does not enforce uniqueness by dimension |
| Missing dimension | Rust validator requires all six | Applicability-specific dimension profiles |
| Failed test promoted | Non-PASS evidence cannot satisfy VERIFIED | Durable outcome history and governance enforcement |
| Crash between stores | Documented as future reconciliation concern | No cross-store transaction protocol yet |
| Unauthorized promotion | Host authority boundary documented | Identity, policy, approval, and key-custody integration |

## Security assumptions

The initial crate trusts the caller to supply accurate evidence bytes, artifact paths, and outcome labels. It computes the digest only when `Evidence::from_bytes` is used; callers can also deserialize or construct records directly. A future hardened API should make validated constructors and signed evidence envelopes the preferred boundary.

## Non-goals of this scaffold

This implementation does not prove that a test was honestly executed, that a commit is benign, that evidence storage is immutable, or that an application is safe. Those claims require independent trust and operational controls.
