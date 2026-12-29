# TGA-Ω Formal Specification v1.0

## 1. Purpose and scope

Topological Gap Analysis Ω (TGA-Ω) compares an observed system model with an explicit target model and returns typed, traceable discrepancies. It is an analysis engine, not an autonomous authority, a proof of system completeness, or a substitute for domain-specific validation.

The v1.0 reference implementation supports:
- typed system elements across ten gap dimensions;
- hierarchical parent-child decomposition;
- typed directed relationships;
- required target elements and required relationships;
- present, absent, unknown, and contradictory observations;
- weighted discrepancy reporting and non-compensable hard constraints;
- explicit limitations in every analysis report.

The implementation is deliberately conservative. An unknown observation is unresolved, not assumed present. Unexpected elements are reported but do not reduce target-requirement coverage. The engine does not infer that an unmodeled eventuality is impossible.

## 2. Mathematical objects

Let a model be:

\[
S=(V,E,\delta,\pi,\sigma,w,h,\rho)
\]

where:
- \(V\) is a finite set of uniquely identified elements;
- \(E\subseteq V\times V\times K\) is a set of directed, typed relationships;
- \(\delta:V\rightarrow D\) assigns one of ten gap dimensions;
- \(\pi:V\rightarrow V\cup\{\bot\}\) assigns an optional parent;
- \(\sigma:V\rightarrow\{P,A,U,C\}\) assigns observed state (present, absent, unknown, contradictory);
- \(w:V\rightarrow\mathbb{R}_{\geq0}\) assigns a prioritization weight;
- \(h:V\rightarrow\{0,1\}\) marks a hard requirement;
- \(\rho\) contains evidence references.

Each relationship has a unique ID, source, destination, type, required flag, and non-negative weight. Relationship weights contribute to the structural dimension.

A target model \(S^*\) is declarative: every target element must have state Present. Absence, unknown, and contradiction are properties of observations, not desired target states. v1.0 does not model required-absence constraints; those require a later explicit prohibition operator.

## 3. Gap dimensions

\[
D=\{S,F,T,C,I,L,M,A,R,E\}
\]

| Symbol | Dimension | Examples |
|---|---|---|
| S | Structural | Missing component, required edge, disconnected interface |
| F | Functional | Missing capability or behavior |
| T | Temporal | Ordering, deadline, continuity requirement |
| C | Constraint | Unsatisfied dependency or incompatible bound |
| I | Information | Missing or inaccessible required information |
| L | Logical | Missing decision rule or invalid inference |
| M | Mechanistic | Missing process or operational mechanism |
| A | Causal | Unresolved causal relationship or hypothesis |
| R | Transition | Missing state transition or recovery path |
| E | Evidence | Missing verification artifact or provenance |

The crate provides the typed dimension labels. Domain adapters are responsible for assigning elements to dimensions and supplying meaningful evidence references.

## 4. Comparison semantics

For each target element \(v^*\):
- no observed element with the same ID produces Missing;
- observed Absent produces Missing;
- observed Unknown produces Unknown;
- observed Contradictory produces Contradictory;
- observed Present closes that element requirement only when its dimension classification and parent relationship also match the target.

For each observed element absent from the target, report Unexpected. Unexpected elements do not reduce target coverage; they remain visible for review.

Required relationships are matched by the semantic triple (source ID, destination ID, relationship type), not by arbitrary relationship IDs. A required target relationship without a matching observed relationship produces MissingRelationship. Duplicate semantic relationships are invalid input. An observed/target dimension classification mismatch produces Contradictory. Required relationships inherit the hard-constraint flag of their source element in v1.0.

## 5. Recursive topology

Parent links define a hierarchy. Every parent must exist and the parent relation must be acyclic. Each reported element gap includes a root-to-element hierarchy path. When an observed element's parent differs from the target parent, emit HierarchyMismatch in the structural dimension. A target child with a parent contributes an additional structural requirement weight equal to that child's weight.

Cross-subsystem dependencies are represented by directed relationships and are reported when required edges are missing. v1.0 does not compute transitive causal propagation, graph centrality, strongly connected component risk, or automatic dependency impact. Those are future extensions and must not be implied by the current report.

## 6. Scoring

For dimension \(d\), define target requirement weight:

\[
W_d=\sum_{v\in V^*_d}w(v)+
\mathbf{1}_{d=S}\left(\sum_{e\in E^*_{required}}w(e)+\sum_{v\in V^*: \pi(v)\neq\bot}w(v)\right)
\]

Define unresolved weight as the sum of weights of missing, unknown, contradictory, and missing-required-relationship and hierarchy-mismatch gaps in that dimension:

\[
U_d=\sum_{g\in G_d^{unresolved}}w(g)
\]

If \(W_d>0\), dimension coverage is:

\[
C_d=\max(0,\min(1,1-U_d/W_d))
\]

If \(W_d=0\), coverage is undefined (None), not 100%.

The normalized gap is:

\[
\Delta_\Omega=
\frac{\sum_d U_d}{\sum_d W_d}
\]

when the denominator is positive; otherwise it is undefined. It is a weighted discrepancy ratio, not a probability, confidence estimate, universal metric, or proof of completeness.

Unexpected elements and unexpected relationships are reported separately and do not enter the target coverage denominator. Consumers must inspect them rather than silently discard them.

Hard constraints are non-compensable:

\[
Blocked=\exists g\in G^{unresolved}:h(g)=1
\]

A high aggregate coverage cannot override a hard gap.

## 7. Validation invariants

A valid model must satisfy:
1. non-empty model ID and revision;
2. unique, non-empty element IDs;
3. non-empty element descriptions;
4. finite, non-negative element weights;
5. existing parent references and acyclic hierarchy;
6. unique relationship IDs and semantic relationship triples;
7. existing relationship endpoints;
8. non-empty relationship kinds;
9. finite, non-negative relationship weights;
10. target elements declare state Present.

## 8. Evidence and epistemic limits

Evidence references are opaque strings in v1.0. This crate does not authenticate evidence bytes, verify signatures, prove source provenance, assess test adequacy, or establish independent reproduction. The evidence dimension is available for domain-specific requirements; a gap analysis result itself is not a verification certificate.

Unknown, contradictory, absent, and unmodeled are distinct conditions. The engine must not transform unknown into pass, treat a missing model entry as proof of impossibility, or claim exhaustive eventuality discovery.

## 9. Complexity

Let \(n=|V|\), \(m=|E|\). Model validation and comparison use ordered maps/sets and hierarchy path traversal. The current straightforward hierarchy validation can take \(O(nh\log n)\) where \(h\) is maximum hierarchy depth; graph edge processing is \(O(m\log m)\). A future optimized implementation may memoize hierarchy validation and paths, but must preserve identical semantics.

## 10. Versioning and compatibility

This document specifies v1.0 semantics. Changes to identity matching, gap kinds, scoring, hierarchy, or hard-constraint behavior are breaking semantic changes and require a schema/API version increment plus migration tests. Additional dimensions are additive only when consumers can safely reject or preserve unknown enum values.

## 11. Explicit non-claims

TGA-Ω v1.0 does not claim:
- universal or exhaustive discovery of all possible gaps;
- a mathematically universal distance metric;
- causal identification from topology alone;
- proof that a system is safe or correct;
- automatic repair or authorization;
- production readiness or benchmark superiority.
