# IMIA Canonical Catalog Interoperability v1

## Ownership and source of truth

IMIA remains authoritative for the event definitions, applicability, dependency declarations, and six operational coverage statuses. The canonical inputs are:

- `research/p-vs-np/eventuality/EVENTUALITY_CATALOG.json`
- `research/p-vs-np/eventuality/UNIVERSAL_EVENTUALITY_REGISTRY.json`

UEE imports both documents as one commit-bound snapshot. It does not create a competing event registry and does not infer missing definitions, dependencies, or coverage.

## Import contract

`uee_core::catalog::import_imia_snapshot` accepts the exact bytes of both files and the full Git commit SHA from which they were read. It:

1. validates catalog and registry identity/version fields;
2. requires the exact contiguous E001–E160 inventory in both documents;
3. compares duplicated definition fields across the catalog and registry;
4. computes SHA-256 digests of the exact imported bytes;
5. validates dependency IDs, duplicate/self edges, declared mapping status, and reciprocal upstream/downstream edges;
6. rejects partial NOT_APPLICABLE coverage; all six dimensions must be applicable or all six must be NOT_APPLICABLE;
7. preserves source coverage statuses without promoting them to UEE Verified.

The resulting `CatalogReference` binds the import to repository paths, schema/version identifiers, source commit, and both content digests. The caller is responsible for obtaining both files from that exact commit.

## Dependency semantics

- `NOT_MAPPED` requires empty upstream and downstream arrays.
- `MAPPED` requires at least one edge.
- Every referenced event must exist.
- Every upstream edge must have a reciprocal downstream edge, and vice versa.
- Cycles are not rejected by this version; the IMIA source contract does not currently declare that the dependency graph must be acyclic.

The currently published IMIA registry has 160 `NOT_MAPPED` dependency records and no declared edges. UEE preserves that state; it does not manufacture relationships.

## Applicability and coverage

An event is `NotApplicable` only when all six IMIA operational coverage dimensions are `NOT_APPLICABLE`. Partial exclusion is rejected. Other coverage statuses are carried verbatim; `NOT_IMPLEMENTED`, `NOT_TESTED`, or a catalog mapping does not become evidence of implementation or verification.

## Six-dimension crosswalk

| UEE dimension | IMIA meaning |
|---|---|
| Detection | Detection |
| Classification | Classification |
| Handling | Handling |
| Persistence | Evidence persistence |
| Governance | Governance |
| Verification | Verification gate only; not an operational coverage dimension |

IMIA Recovery remains host-specific and is not aliased to UEE Verification. The crosswalk is semantic, not positional.

## Assurance boundary

A valid import proves only that the supplied documents are structurally consistent with this adapter's contract at the supplied source commit and their byte digests match the imported bytes. It does not prove catalog exhaustiveness, event implementation, scientific truth, TECT-X authorization, independent reproduction, or system-wide assurance.
