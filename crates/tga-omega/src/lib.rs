//! Topological Gap Analysis Ω (TGA-Ω).
//!
//! This crate compares an observed system model with an explicit target model.
//! It reports typed gaps and coverage; it does not infer that unobserved states
//! are impossible, and it never lets an aggregate score conceal a hard gap.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

pub const DIMENSIONS: [GapDimension; 10] = [
    GapDimension::Structural,
    GapDimension::Functional,
    GapDimension::Temporal,
    GapDimension::Constraint,
    GapDimension::Information,
    GapDimension::Logical,
    GapDimension::Mechanistic,
    GapDimension::Causal,
    GapDimension::Transition,
    GapDimension::Evidence,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GapDimension {
    Structural,
    Functional,
    Temporal,
    Constraint,
    Information,
    Logical,
    Mechanistic,
    Causal,
    Transition,
    Evidence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ElementState {
    Present,
    Absent,
    Unknown,
    Contradictory,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Element {
    pub id: String,
    pub dimension: GapDimension,
    pub description: String,
    /// Parent element creates a recursive subsystem hierarchy.
    pub parent_id: Option<String>,
    pub state: ElementState,
    /// Non-negative prioritization weight; this is not a probability.
    pub weight: f64,
    /// Hard requirements cannot be compensated by strengths elsewhere.
    pub hard_constraint: bool,
    pub evidence_refs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Relationship {
    pub id: String,
    pub from: String,
    pub to: String,
    pub kind: String,
    pub required: bool,
    /// Non-negative contribution to structural coverage; not a probability.
    pub weight: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SystemModel {
    pub model_id: String,
    pub revision: String,
    pub elements: Vec<Element>,
    pub relationships: Vec<Relationship>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GapKind {
    Missing,
    Unexpected,
    Unknown,
    Contradictory,
    MissingRelationship,
    UnexpectedRelationship,
    HierarchyMismatch,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gap {
    pub id: String,
    pub dimension: GapDimension,
    pub kind: GapKind,
    pub subject_id: String,
    pub description: String,
    pub weight: f64,
    pub hard_constraint: bool,
    pub hierarchy_path: Vec<String>,
    pub evidence_refs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DimensionScore {
    pub dimension: GapDimension,
    pub required_weight: f64,
    pub unresolved_weight: f64,
    /// 1.0 means all weighted target requirements in this dimension are met.
    /// None means the target has no scored requirements in this dimension.
    pub coverage: Option<f64>,
    pub gap_count: usize,
    pub unknown_count: usize,
    pub hard_gap_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnalysisReport {
    pub observed_model_id: String,
    pub observed_revision: String,
    pub target_model_id: String,
    pub target_revision: String,
    pub gaps: Vec<Gap>,
    pub dimensions: Vec<DimensionScore>,
    /// Weighted unresolved / weighted required target elements, in [0, 1].
    /// None means no weighted target requirements exist.
    pub normalized_gap: Option<f64>,
    pub hard_blocked: bool,
    pub limitations: Vec<String>,
}

#[derive(Debug, Error, PartialEq)]
pub enum ModelError {
    #[error("model identifier and revision must be non-empty")]
    EmptyModelIdentity,
    #[error("element identifier must be unique and non-empty: {0}")]
    InvalidOrDuplicateElement(String),
    #[error("element description must be non-empty: {0}")]
    EmptyDescription(String),
    #[error("target elements must declare the required state as present: {0}")]
    InvalidTargetState(String),
    #[error("element weight must be finite and non-negative: {0}")]
    InvalidWeight(String),
    #[error("parent element does not exist: {0}")]
    MissingParent(String),
    #[error("hierarchy contains a cycle at element: {0}")]
    HierarchyCycle(String),
    #[error("relationship identifier must be unique and non-empty: {0}")]
    InvalidOrDuplicateRelationship(String),
    #[error("relationship endpoint does not exist: {0}")]
    MissingEndpoint(String),
    #[error("required relationship has invalid weight semantics: {0}")]
    InvalidRelationship(String),
    #[error("duplicate semantic relationship: {0}")]
    DuplicateSemanticRelationship(String),
}

impl SystemModel {
    pub fn validate(&self) -> Result<(), ModelError> {
        if self.model_id.trim().is_empty() || self.revision.trim().is_empty() {
            return Err(ModelError::EmptyModelIdentity);
        }
        let mut ids = BTreeSet::new();
        let by_id: BTreeMap<&str, &Element> =
            self.elements.iter().map(|e| (e.id.as_str(), e)).collect();
        for e in &self.elements {
            if e.id.trim().is_empty() || !ids.insert(e.id.as_str()) {
                return Err(ModelError::InvalidOrDuplicateElement(e.id.clone()));
            }
            if e.description.trim().is_empty() {
                return Err(ModelError::EmptyDescription(e.id.clone()));
            }
            if !e.weight.is_finite() || e.weight < 0.0 {
                return Err(ModelError::InvalidWeight(e.id.clone()));
            }
            if let Some(parent) = &e.parent_id {
                if !by_id.contains_key(parent.as_str()) {
                    return Err(ModelError::MissingParent(parent.clone()));
                }
            }
        }
        for e in &self.elements {
            let mut visited = BTreeSet::new();
            let mut current = Some(e.id.as_str());
            while let Some(id) = current {
                if !visited.insert(id) {
                    return Err(ModelError::HierarchyCycle(id.to_string()));
                }
                current = by_id.get(id).and_then(|node| node.parent_id.as_deref());
            }
        }
        let mut edge_ids = BTreeSet::new();
        let mut semantic_edges = BTreeSet::new();
        for edge in &self.relationships {
            if edge.id.trim().is_empty() || !edge_ids.insert(edge.id.as_str()) {
                return Err(ModelError::InvalidOrDuplicateRelationship(edge.id.clone()));
            }
            if !by_id.contains_key(edge.from.as_str()) {
                return Err(ModelError::MissingEndpoint(edge.from.clone()));
            }
            if !by_id.contains_key(edge.to.as_str()) {
                return Err(ModelError::MissingEndpoint(edge.to.clone()));
            }
            if edge.kind.trim().is_empty() || !edge.weight.is_finite() || edge.weight < 0.0 {
                return Err(ModelError::InvalidRelationship(edge.id.clone()));
            }
            let semantic = (edge.from.as_str(), edge.to.as_str(), edge.kind.as_str());
            if !semantic_edges.insert(semantic) {
                return Err(ModelError::DuplicateSemanticRelationship(edge.id.clone()));
            }
        }
        Ok(())
    }
}

fn hierarchy_path(element: &Element, elements: &BTreeMap<&str, &Element>) -> Vec<String> {
    let mut path = vec![element.id.clone()];
    let mut parent = element.parent_id.as_deref();
    while let Some(id) = parent {
        path.push(id.to_string());
        parent = elements.get(id).and_then(|e| e.parent_id.as_deref());
    }
    path.reverse();
    path
}

fn gap_id(kind: GapKind, subject: &str) -> String {
    let prefix = match kind {
        GapKind::Missing => "missing",
        GapKind::Unexpected => "unexpected",
        GapKind::Unknown => "unknown",
        GapKind::Contradictory => "contradictory",
        GapKind::MissingRelationship => "missing_relationship",
        GapKind::UnexpectedRelationship => "unexpected_relationship",
        GapKind::HierarchyMismatch => "hierarchy_mismatch",
    };
    format!("{prefix}:{subject}")
}

/// Compare observed state with target requirements.
///
/// Target elements define required state. An observed element marked Unknown or
/// Contradictory remains unresolved. Unexpected observed elements are reported
/// separately and do not reduce target coverage. Required edges are compared
/// by (from, to, kind), not by arbitrary edge identifiers.
pub fn analyze(observed: &SystemModel, target: &SystemModel) -> Result<AnalysisReport, ModelError> {
    observed.validate()?;
    target.validate()?;
    if let Some(element) = target
        .elements
        .iter()
        .find(|e| e.state != ElementState::Present)
    {
        return Err(ModelError::InvalidTargetState(element.id.clone()));
    }

    let observed_by_id: BTreeMap<&str, &Element> = observed
        .elements
        .iter()
        .map(|e| (e.id.as_str(), e))
        .collect();
    let target_by_id: BTreeMap<&str, &Element> =
        target.elements.iter().map(|e| (e.id.as_str(), e)).collect();

    let mut gaps = Vec::new();
    for required in &target.elements {
        let path = hierarchy_path(required, &target_by_id);
        match observed_by_id.get(required.id.as_str()) {
            None => gaps.push(Gap {
                id: gap_id(GapKind::Missing, &required.id),
                dimension: required.dimension,
                kind: GapKind::Missing,
                subject_id: required.id.clone(),
                description: format!(
                    "Required target element is absent: {}",
                    required.description
                ),
                weight: required.weight,
                hard_constraint: required.hard_constraint,
                hierarchy_path: path,
                evidence_refs: required.evidence_refs.clone(),
            }),
            Some(actual) => {
                let mismatch = if actual.dimension != required.dimension {
                    Some((
                        GapKind::Contradictory,
                        format!(
                            "Element '{}' is classified as {:?}, but target requires {:?}",
                            required.id, actual.dimension, required.dimension
                        ),
                    ))
                } else {
                    match actual.state {
                        ElementState::Present => None,
                        ElementState::Absent => Some((
                            GapKind::Missing,
                            format!("Target element '{}' is absent", required.id),
                        )),
                        ElementState::Unknown => Some((
                            GapKind::Unknown,
                            format!("Target element '{}' is unknown", required.id),
                        )),
                        ElementState::Contradictory => Some((
                            GapKind::Contradictory,
                            format!(
                                "Target element '{}' has contradictory observations",
                                required.id
                            ),
                        )),
                    }
                };
                if let Some((kind, description)) = mismatch {
                    gaps.push(Gap {
                        id: gap_id(kind, &required.id),
                        dimension: required.dimension,
                        kind,
                        subject_id: required.id.clone(),
                        description,
                        weight: required.weight,
                        hard_constraint: required.hard_constraint,
                        hierarchy_path: path.clone(),
                        evidence_refs: actual.evidence_refs.clone(),
                    });
                } else if actual.parent_id != required.parent_id {
                    gaps.push(Gap {
                        id: gap_id(GapKind::HierarchyMismatch, &required.id),
                        dimension: GapDimension::Structural,
                        kind: GapKind::HierarchyMismatch,
                        subject_id: required.id.clone(),
                        description: format!(
                            "Element '{}' has observed parent {:?}, expected {:?}",
                            required.id, actual.parent_id, required.parent_id
                        ),
                        weight: required.weight,
                        hard_constraint: required.hard_constraint,
                        hierarchy_path: path,
                        evidence_refs: actual.evidence_refs.clone(),
                    });
                }
            }
        }
    }

    for actual in &observed.elements {
        if !target_by_id.contains_key(actual.id.as_str()) {
            gaps.push(Gap {
                id: gap_id(GapKind::Unexpected, &actual.id),
                dimension: actual.dimension,
                kind: GapKind::Unexpected,
                subject_id: actual.id.clone(),
                description: format!(
                    "Observed element is not declared in target: {}",
                    actual.description
                ),
                weight: actual.weight,
                hard_constraint: false,
                hierarchy_path: hierarchy_path(actual, &observed_by_id),
                evidence_refs: actual.evidence_refs.clone(),
            });
        }
    }

    let edge_key = |e: &Relationship| (e.from.clone(), e.to.clone(), e.kind.clone());
    let observed_edges: BTreeSet<_> = observed.relationships.iter().map(edge_key).collect();
    let target_edges: BTreeSet<_> = target.relationships.iter().map(edge_key).collect();
    for edge in &target.relationships {
        if edge.required && !observed_edges.contains(&edge_key(edge)) {
            let endpoint = target_by_id[edge.from.as_str()];
            gaps.push(Gap {
                id: gap_id(GapKind::MissingRelationship, &edge.id),
                dimension: GapDimension::Structural,
                kind: GapKind::MissingRelationship,
                subject_id: edge.id.clone(),
                description: format!(
                    "Required relationship missing: {} -[{}]-> {}",
                    edge.from, edge.kind, edge.to
                ),
                weight: edge.weight,
                hard_constraint: endpoint.hard_constraint,
                hierarchy_path: hierarchy_path(endpoint, &target_by_id),
                evidence_refs: vec![],
            });
        }
    }
    for edge in &observed.relationships {
        if !target_edges.contains(&edge_key(edge)) {
            let endpoint = observed_by_id[edge.from.as_str()];
            gaps.push(Gap {
                id: gap_id(GapKind::UnexpectedRelationship, &edge.id),
                dimension: GapDimension::Structural,
                kind: GapKind::UnexpectedRelationship,
                subject_id: edge.id.clone(),
                description: format!(
                    "Observed relationship is not declared in target: {} -[{}]-> {}",
                    edge.from, edge.kind, edge.to
                ),
                weight: 0.0,
                hard_constraint: false,
                hierarchy_path: hierarchy_path(endpoint, &observed_by_id),
                evidence_refs: vec![],
            });
        }
    }

    gaps.sort_by(|a, b| a.id.cmp(&b.id));
    let mut dimensions = Vec::with_capacity(DIMENSIONS.len());
    let mut total_required = 0.0;
    let mut total_unresolved = 0.0;
    for dimension in DIMENSIONS {
        let requirements: Vec<&Element> = target
            .elements
            .iter()
            .filter(|e| e.dimension == dimension)
            .collect();
        let mut required_weight: f64 = requirements.iter().map(|e| e.weight).sum();
        if dimension == GapDimension::Structural {
            required_weight += target
                .relationships
                .iter()
                .filter(|e| e.required)
                .map(|e| e.weight)
                .sum::<f64>();
            required_weight += target
                .elements
                .iter()
                .filter(|e| e.parent_id.is_some())
                .map(|e| e.weight)
                .sum::<f64>();
        }
        let unresolved_weight: f64 = gaps
            .iter()
            .filter(|g| {
                g.dimension == dimension
                    && !matches!(
                        g.kind,
                        GapKind::Unexpected | GapKind::UnexpectedRelationship
                    )
            })
            .map(|g| g.weight)
            .sum();
        let relevant: Vec<&Gap> = gaps.iter().filter(|g| g.dimension == dimension).collect();
        total_required += required_weight;
        total_unresolved += unresolved_weight;
        dimensions.push(DimensionScore {
            dimension,
            required_weight,
            unresolved_weight,
            coverage: if required_weight > 0.0 {
                Some((1.0 - unresolved_weight / required_weight).clamp(0.0, 1.0))
            } else {
                None
            },
            gap_count: relevant.len(),
            unknown_count: relevant
                .iter()
                .filter(|g| g.kind == GapKind::Unknown)
                .count(),
            hard_gap_count: relevant
                .iter()
                .filter(|g| {
                    g.hard_constraint
                        && !matches!(
                            g.kind,
                            GapKind::Unexpected | GapKind::UnexpectedRelationship
                        )
                })
                .count(),
        });
    }

    let hard_blocked = gaps.iter().any(|g| {
        g.hard_constraint
            && !matches!(
                g.kind,
                GapKind::Unexpected | GapKind::UnexpectedRelationship
            )
    });
    let mut limitations = vec![
        "Coverage is computed from declared target elements and weights; it is not a probability.".to_string(),
        "Unknown and contradictory states remain unresolved; unmodeled eventualities cannot be ruled out.".to_string(),
        "Causal, temporal, and logical semantics are represented as typed dimensions but require domain-specific modeling.".to_string(),
        "A passing evidence reference is not independently authenticated by this crate.".to_string(),
    ];
    if target.elements.is_empty() {
        limitations.push("Target contains no elements; normalized gap is undefined.".to_string());
    }
    Ok(AnalysisReport {
        observed_model_id: observed.model_id.clone(),
        observed_revision: observed.revision.clone(),
        target_model_id: target.model_id.clone(),
        target_revision: target.revision.clone(),
        gaps,
        dimensions,
        normalized_gap: if total_required > 0.0 {
            Some((total_unresolved / total_required).clamp(0.0, 1.0))
        } else {
            None
        },
        hard_blocked,
        limitations,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn element(id: &str, state: ElementState, hard: bool) -> Element {
        Element {
            id: id.into(),
            dimension: GapDimension::Functional,
            description: format!("element {id}"),
            parent_id: None,
            state,
            weight: 1.0,
            hard_constraint: hard,
            evidence_refs: vec![],
        }
    }
    fn model(id: &str, elements: Vec<Element>, relationships: Vec<Relationship>) -> SystemModel {
        SystemModel {
            model_id: id.into(),
            revision: "a".repeat(40),
            elements,
            relationships,
        }
    }

    #[test]
    fn detects_missing_required_element_and_hard_block() {
        let observed = model("observed", vec![], vec![]);
        let target = model(
            "target",
            vec![element("f1", ElementState::Present, true)],
            vec![],
        );
        let report = analyze(&observed, &target).unwrap();
        assert_eq!(report.gaps[0].kind, GapKind::Missing);
        assert!(report.hard_blocked);
        assert_eq!(report.normalized_gap, Some(1.0));
    }

    #[test]
    fn unknown_is_not_treated_as_present_or_absent() {
        let observed = model(
            "observed",
            vec![element("f1", ElementState::Unknown, false)],
            vec![],
        );
        let target = model(
            "target",
            vec![element("f1", ElementState::Present, false)],
            vec![],
        );
        let report = analyze(&observed, &target).unwrap();
        assert_eq!(report.gaps[0].kind, GapKind::Unknown);
        assert_eq!(report.dimensions[1].unknown_count, 1);
    }

    #[test]
    fn contradictory_state_remains_unresolved() {
        let observed = model(
            "observed",
            vec![element("f1", ElementState::Contradictory, false)],
            vec![],
        );
        let target = model(
            "target",
            vec![element("f1", ElementState::Present, false)],
            vec![],
        );
        let report = analyze(&observed, &target).unwrap();
        assert_eq!(report.gaps[0].kind, GapKind::Contradictory);
        assert_eq!(report.normalized_gap, Some(1.0));
    }

    #[test]
    fn unexpected_elements_are_reported_without_masking_target_coverage() {
        let observed = model(
            "observed",
            vec![element("extra", ElementState::Present, false)],
            vec![],
        );
        let target = model(
            "target",
            vec![element("required", ElementState::Present, false)],
            vec![],
        );
        let report = analyze(&observed, &target).unwrap();
        assert!(report.gaps.iter().any(|g| g.kind == GapKind::Unexpected));
        assert_eq!(report.normalized_gap, Some(1.0));
    }

    #[test]
    fn detects_missing_required_relationship() {
        let observed = model(
            "observed",
            vec![
                element("a", ElementState::Present, false),
                element("b", ElementState::Present, false),
            ],
            vec![],
        );
        let target = model(
            "target",
            vec![
                element("a", ElementState::Present, false),
                element("b", ElementState::Present, false),
            ],
            vec![Relationship {
                id: "r1".into(),
                from: "a".into(),
                to: "b".into(),
                kind: "depends_on".into(),
                required: true,
                weight: 1.0,
            }],
        );
        let report = analyze(&observed, &target).unwrap();
        assert!(report
            .gaps
            .iter()
            .any(|g| g.kind == GapKind::MissingRelationship));
    }

    #[test]
    fn rejects_hierarchy_cycle() {
        let mut a = element("a", ElementState::Present, false);
        let mut b = element("b", ElementState::Present, false);
        a.parent_id = Some("b".into());
        b.parent_id = Some("a".into());
        let m = model("cycle", vec![a, b], vec![]);
        assert!(matches!(m.validate(), Err(ModelError::HierarchyCycle(_))));
    }

    #[test]
    fn rejects_nan_weight() {
        let mut e = element("a", ElementState::Present, false);
        e.weight = f64::NAN;
        let m = model("nan", vec![e], vec![]);
        assert_eq!(m.validate(), Err(ModelError::InvalidWeight("a".into())));
    }

    #[test]
    fn hierarchy_mismatch_is_reported_even_when_elements_exist() {
        let root = element("root", ElementState::Present, false);
        let mut target_child = element("child", ElementState::Present, false);
        target_child.parent_id = Some("root".into());
        let observed = model(
            "observed",
            vec![root.clone(), element("child", ElementState::Present, false)],
            vec![],
        );
        let target = model("target", vec![root, target_child], vec![]);
        let report = analyze(&observed, &target).unwrap();
        assert!(report
            .gaps
            .iter()
            .any(|g| g.kind == GapKind::HierarchyMismatch));
    }

    #[test]
    fn dimension_misclassification_is_not_counted_as_coverage() {
        let mut actual = element("f1", ElementState::Present, false);
        actual.dimension = GapDimension::Structural;
        let observed = model("observed", vec![actual], vec![]);
        let target = model(
            "target",
            vec![element("f1", ElementState::Present, false)],
            vec![],
        );
        let report = analyze(&observed, &target).unwrap();
        assert_eq!(report.gaps[0].kind, GapKind::Contradictory);
        assert_eq!(report.normalized_gap, Some(1.0));
    }

    #[test]
    fn required_edge_weight_is_included_in_structural_coverage() {
        let observed = model(
            "observed",
            vec![
                element("a", ElementState::Present, false),
                element("b", ElementState::Present, false),
            ],
            vec![],
        );
        let target = model(
            "target",
            vec![
                element("a", ElementState::Present, false),
                element("b", ElementState::Present, false),
            ],
            vec![Relationship {
                id: "r1".into(),
                from: "a".into(),
                to: "b".into(),
                kind: "depends_on".into(),
                required: true,
                weight: 3.0,
            }],
        );
        let report = analyze(&observed, &target).unwrap();
        let structural = report
            .dimensions
            .iter()
            .find(|d| d.dimension == GapDimension::Structural)
            .unwrap();
        assert_eq!(structural.required_weight, 3.0);
        assert_eq!(structural.unresolved_weight, 3.0);
    }

    #[test]
    fn rejects_target_absence_state_until_prohibition_operator_exists() {
        let observed = model("observed", vec![], vec![]);
        let target = model(
            "target",
            vec![element("forbidden", ElementState::Absent, false)],
            vec![],
        );
        assert_eq!(
            analyze(&observed, &target),
            Err(ModelError::InvalidTargetState("forbidden".into()))
        );
    }

    #[test]
    fn rejects_duplicate_semantic_relationships() {
        let a = element("a", ElementState::Present, false);
        let b = element("b", ElementState::Present, false);
        let edge = Relationship {
            id: "r1".into(),
            from: "a".into(),
            to: "b".into(),
            kind: "depends_on".into(),
            required: true,
            weight: 1.0,
        };
        let mut duplicate = edge.clone();
        duplicate.id = "r2".into();
        let m = model("duplicate", vec![a, b], vec![edge, duplicate]);
        assert!(matches!(
            m.validate(),
            Err(ModelError::DuplicateSemanticRelationship(_))
        ));
    }

    #[test]
    fn hierarchy_path_is_preserved_on_gap() {
        let root = element("root", ElementState::Present, false);
        let mut observed_child = element("child", ElementState::Absent, false);
        observed_child.parent_id = Some("root".into());
        let mut target_child = observed_child.clone();
        target_child.state = ElementState::Present;
        let observed = model(
            "observed",
            vec![root.clone(), observed_child],
            vec![],
        );
        let target = model("target", vec![root, target_child], vec![]);
        let report = analyze(&observed, &target).unwrap();
        assert_eq!(report.gaps[0].hierarchy_path, vec!["root", "child"]);
    }
}
