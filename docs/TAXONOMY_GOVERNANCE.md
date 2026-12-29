# Canonical Taxonomy Governance

## Registry identity

- Registry file: `taxonomy/registry.v1.json`
- Schema: `schemas/taxonomy-registry.schema.json`
- Registry schema version: `1.0.0`
- Taxonomy version: `0.1.0-reserved`
- Namespace: `E001` through `E160`

The current registry reserves 160 identifiers only. The identifiers are stable namespace slots, not 160 approved event definitions. The repository intentionally does not invent meanings for them.

## Lifecycle

| Lifecycle | Meaning | Required metadata |
|---|---|---|
| `reserved` | Identifier allocated; no definition asserted | ID and lifecycle only |
| `proposed` | Definition submitted for review, not authoritative | Title, definition, owner, rationale |
| `approved` | Definition accepted by the designated governance authority | Proposed fields plus approver and approval reference |
| `deprecated` | Definition retained for history but no longer recommended | Definition, owner, rationale, retained approval provenance |
| `superseded` | Definition replaced by another registry entry | Definition, owner, rationale, retained approval provenance, replacement ID (`superseded_by`) |

The executable validator checks structural lifecycle requirements. It does not authenticate a reviewer, decide whether a rationale is scientifically adequate, or grant an application permission to act. Those remain external governance responsibilities.

## Change control

1. Never recycle an identifier.
2. Submit a proposed definition with scope, trigger, preconditions, expected behavior, response, state transition, evidence requirements, failure behavior, recovery path, terminal disposition, tests, and governance requirement.
3. Identify the owner and source/rationale for the proposed definition.
4. Review overlap, boundary ambiguity, dependencies, and cross-domain applicability.
5. Record explicit approval identity/role and a durable decision reference before setting lifecycle to `approved`.
6. Preserve prior definitions and approval records when deprecating or superseding.
7. Increment the taxonomy version for semantic changes; increment the schema version for structural breaking changes.
8. Regenerate and validate the assessment obligation inventory after every taxonomy change.

## Assessment obligations

Each registered identifier creates one obligation for each of the six dimensions:

1. Detection
2. Classification
3. Handling
4. Evidence
5. Recovery
6. Governance

The complete namespace therefore generates 960 distinct obligations. All 960 currently begin as `not_assessed`. The generated obligations are a planning inventory, not evidence of coverage or verification. A reserved ID does not become a defined event merely because its six assessment slots exist.

## Validation

Run:

```bash
cargo run -p uee-core --bin uee-validate-taxonomy -- taxonomy/registry.v1.json
```

The command fails closed on malformed JSON, invalid lifecycle metadata, duplicate or missing identifiers, incomplete E001–E160 coverage, and invalid supersession references.

## Known limitations

- The 160 definitions have not been approved.
- Reviewer identity and approval references are structurally recorded but not cryptographically authenticated by this crate.
- Registry history is currently Git-versioned; there is no dedicated append-only runtime event store or signed change ledger.
- Applicability profiles and event-specific coverage thresholds are not yet implemented.
- The six obligations are generated in memory; a durable event/evidence ledger is a later stage.
