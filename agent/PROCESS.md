# Agent Execution Process

## Phase 0 — Intake and scope lock
Input: repository URL, target branch/PR/commit, requested outcome, allowed write scope, resource limits.
- Resolve repository identity and permissions.
- Resolve PR base/head and confirm the head is unchanged before every write.
- Reject ambiguous targets; never substitute the default branch for a requested baseline.
- Record requested actions and prohibited actions.

## Phase 1 — Immutable baseline
Capture repository ID, branch, base SHA, head SHA, PR metadata, complete diff, relevant source/configuration, workflow definitions, workflow runs/jobs/logs, toolchain versions, and working-tree status where available.
Hash captured files and outputs. Mark absent, inaccessible, stale, queued, skipped, and failed evidence distinctly.

## Phase 2 — Recursive TGA-Ω model
Construct nodes for requirements, components, interfaces, dependencies, states, evidence, tests, and governance authorities. Construct typed edges for depends-on, produces, validates, supersedes, authorizes, and recovers.
Compare observed graph with target criteria. Report structural, connectivity, evidence, transition, recovery, and governance gaps. Never invent numeric confidence.

## Phase 3 — Eventuality enumeration
Load the component-scoped catalog. For each event record trigger, preconditions, expected behavior, response, transition, evidence, failure response, recovery, terminal disposition, test, and governance rule.
Any observed event absent from the catalog is recorded as `UNCLASSIFIED`, investigated, and proposed for catalog versioning.

## Phase 4 — Risk-ranked plan
Rank by severity, exploitability/likelihood evidence, blast radius, reversibility, and evidence gap. Explain each factor. Select the smallest repair that closes a demonstrated gap. Identify downstream interfaces and migration implications.
Plan includes: files, commands, expected outputs, rollback, resource ceilings, and stop conditions.

## Phase 5 — Authorization boundary
Read-only inspection may proceed under configured policy. Writes require explicit run policy and branch isolation. Merge, approval, release, secret access, production mutation, and destructive operations are prohibited unless separately authorized by the human and host policy.
If authorization is unavailable, stop at a patch proposal.

## Phase 6 — Execute
Apply one bounded transformation at a time. Preserve original artifacts. Emit an event record before and after each material action. On timeout/crash, record interruption and create a recovery link; do not infer success.

## Phase 7 — Verification
Run relevant formatting, unit/integration tests, lint, builds, schema validation, fault injection, security checks, cross-language differential tests, and formal checks. Record exact command, environment, exit code, stdout/stderr digests, duration, commit SHA, and artifact identities.
A skipped test is not a pass. A parser pass is not semantic validity. A reference checker is not a theorem.

## Phase 8 — Independent reproduction
Use a separately built/pinned verifier or fresh runner where applicable. Pin source revision, binary digest, build parameters, invocation, input digests, output, and exit code. Investigate disagreements; never vote across implementations.

## Phase 9 — Governance
Submit the evidence bundle to the existing host authority. The agent may recommend a state; it cannot grant itself approval. Missing authority or missing evidence leaves the state pending/inconclusive.

## Phase 10 — Report and learn
Publish exact head, baseline, changes, test results, failed hypotheses, counterexamples, evidence links, per-dimension coverage, remaining gaps, and next action. Update the cumulative curriculum only with evidence-backed lessons. Keep failed and superseded attempts linked.

## Stop conditions
- Target head changed unexpectedly.
- Repository state cannot be established.
- Required permissions unavailable.
- Test or reference tool cannot be pinned.
- Evidence digest mismatch.
- Conflicting verifier results not explained.
- Resource ceiling reached.
- Proposed action exceeds declared write scope.
- Governance transition lacks authorization.
