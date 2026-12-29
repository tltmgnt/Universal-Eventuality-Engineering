//! Core types for Universal Eventuality Engineering.
//!
//! This crate intentionally distinguishes a requirement mapping from verified
//! evidence. It does not claim that a local record proves system-wide coverage.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use thiserror::Error;

pub const DIMENSIONS: [Dimension; 6] = [
    Dimension::Detection,
    Dimension::Classification,
    Dimension::Handling,
    Dimension::Evidence,
    Dimension::Recovery,
    Dimension::Governance,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dimension {
    Detection,
    Classification,
    Handling,
    Evidence,
    Recovery,
    Governance,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoverageStatus {
    NotAssessed,
    Unmapped,
    PartiallyMapped,
    Mapped,
    Verified,
    RegressionDetected,
    Blocked,
    Inconclusive,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evidence {
    /// Exact immutable source revision (normally a full Git commit SHA).
    pub commit: String,
    /// Lowercase SHA-256 digest of the evidence artifact bytes.
    pub sha256: String,
    pub artifact: String,
    pub outcome: EvidenceOutcome,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceOutcome {
    Pass,
    Fail,
    Inconclusive,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DimensionAssessment {
    pub dimension: Dimension,
    pub status: CoverageStatus,
    pub evidence: Vec<Evidence>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Eventuality {
    /// Stable identifier, e.g. E001. Identifier syntax is validated, taxonomy
    /// meaning and ownership are maintained by the adopting program.
    pub id: String,
    pub title: String,
    pub assessments: Vec<DimensionAssessment>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ValidationError {
    #[error("eventuality identifier must match E followed by three digits")]
    InvalidId,
    #[error("eventuality title must not be empty")]
    EmptyTitle,
    #[error("duplicate dimension assessment")]
    DuplicateDimension,
    #[error("duplicate taxonomy identifier")]
    DuplicateTaxonomyId,
    #[error("all six assurance dimensions must be present")]
    MissingDimension,
    #[error("verified status requires passing evidence bound to an exact commit")]
    VerifiedWithoutEvidence,
    #[error("evidence commit must be a full 40-character hexadecimal SHA")]
    InvalidCommit,
    #[error("evidence digest must be 64 lowercase hexadecimal characters")]
    InvalidDigest,
    #[error("evidence artifact path must not be empty")]
    EmptyArtifact,
    #[error("taxonomy schema version and taxonomy version must not be empty")]
    InvalidTaxonomyVersion,
    #[error("taxonomy entry metadata is inconsistent with its lifecycle status")]
    InvalidTaxonomyEntry,
    #[error("canonical taxonomy must contain each identifier E001 through E160 exactly once")]
    IncompleteTaxonomy,
    #[error("supersession target must be a different, existing taxonomy identifier")]
    InvalidSupersession,
}

impl Evidence {
    /// Build evidence metadata from the exact artifact bytes and source commit.
    pub fn from_bytes(
        commit: impl Into<String>,
        artifact: impl Into<String>,
        bytes: &[u8],
        outcome: EvidenceOutcome,
    ) -> Self {
        let digest = Sha256::digest(bytes);
        Self {
            commit: commit.into(),
            sha256: format!("{digest:x}"),
            artifact: artifact.into(),
            outcome,
        }
    }

    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.commit.len() != 40 || !self.commit.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(ValidationError::InvalidCommit);
        }
        if self.sha256.len() != 64
            || !self
                .sha256
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        {
            return Err(ValidationError::InvalidDigest);
        }
        if self.artifact.trim().is_empty() {
            return Err(ValidationError::EmptyArtifact);
        }
        Ok(())
    }
}

impl Eventuality {
    pub fn validate(&self) -> Result<(), ValidationError> {
        let bytes = self.id.as_bytes();
        if bytes.len() != 4 || bytes[0] != b'E' || !bytes[1..].iter().all(u8::is_ascii_digit) {
            return Err(ValidationError::InvalidId);
        }
        if self.title.trim().is_empty() {
            return Err(ValidationError::EmptyTitle);
        }

        let mut seen = BTreeSet::new();
        for assessment in &self.assessments {
            if !seen.insert(assessment.dimension) {
                return Err(ValidationError::DuplicateDimension);
            }
            for evidence in &assessment.evidence {
                evidence.validate()?;
            }
            if assessment.status == CoverageStatus::Verified
                && !assessment
                    .evidence
                    .iter()
                    .any(|e| e.outcome == EvidenceOutcome::Pass)
            {
                return Err(ValidationError::VerifiedWithoutEvidence);
            }
        }
        if seen.len() != DIMENSIONS.len() || DIMENSIONS.iter().any(|d| !seen.contains(d)) {
            return Err(ValidationError::MissingDimension);
        }
        Ok(())
    }

    pub fn verified_dimensions(&self) -> usize {
        self.assessments
            .iter()
            .filter(|a| a.status == CoverageStatus::Verified)
            .count()
    }
}

/// The reviewed lifecycle of a canonical eventuality definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaxonomyLifecycle {
    Reserved,
    Proposed,
    Approved,
    Deprecated,
    Superseded,
}

/// A governed taxonomy record. Reserved entries intentionally carry no invented meaning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxonomyEntry {
    pub id: String,
    pub lifecycle: TaxonomyLifecycle,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub definition: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rationale: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_reference: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub superseded_by: Option<String>,
}

/// Versioned registry for the controlled E001–E160 namespace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxonomyRegistry {
    pub schema_version: String,
    pub taxonomy_version: String,
    pub entries: Vec<TaxonomyEntry>,
}

/// One of the six generated assessment obligations for a taxonomy entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssessmentObligation {
    pub eventuality_id: String,
    pub dimension: Dimension,
    pub status: CoverageStatus,
}

pub const CANONICAL_EVENTUALITY_COUNT: usize = 160;
pub const CANONICAL_OBLIGATION_COUNT: usize = CANONICAL_EVENTUALITY_COUNT * DIMENSIONS.len();

fn nonempty(value: &Option<String>) -> bool {
    value.as_ref().is_some_and(|text| !text.trim().is_empty())
}

impl TaxonomyEntry {
    pub fn validate(&self) -> Result<(), ValidationError> {
        let id_bytes = self.id.as_bytes();
        if id_bytes.len() != 4
            || id_bytes[0] != b'E'
            || !id_bytes[1..].iter().all(u8::is_ascii_digit)
            || !(1..=CANONICAL_EVENTUALITY_COUNT)
                .contains(&self.id[1..].parse::<usize>().unwrap_or(0))
        {
            return Err(ValidationError::InvalidId);
        }

        let descriptive_fields = [&self.title, &self.definition, &self.owner, &self.rationale];
        match self.lifecycle {
            TaxonomyLifecycle::Reserved => {
                if descriptive_fields.iter().any(|field| field.is_some())
                    || self.approved_by.is_some()
                    || self.approval_reference.is_some()
                    || self.superseded_by.is_some()
                {
                    return Err(ValidationError::InvalidTaxonomyEntry);
                }
            }
            TaxonomyLifecycle::Proposed => {
                if descriptive_fields.iter().any(|field| !nonempty(field))
                    || self.approved_by.is_some()
                    || self.approval_reference.is_some()
                    || self.superseded_by.is_some()
                {
                    return Err(ValidationError::InvalidTaxonomyEntry);
                }
            }
            TaxonomyLifecycle::Approved => {
                if descriptive_fields.iter().any(|field| !nonempty(field))
                    || !nonempty(&self.approved_by)
                    || !nonempty(&self.approval_reference)
                    || self.superseded_by.is_some()
                {
                    return Err(ValidationError::InvalidTaxonomyEntry);
                }
            }
            TaxonomyLifecycle::Deprecated => {
                if !nonempty(&self.title)
                    || !nonempty(&self.definition)
                    || !nonempty(&self.owner)
                    || !nonempty(&self.rationale)
                    || !nonempty(&self.approved_by)
                    || !nonempty(&self.approval_reference)
                    || self.superseded_by.is_some()
                {
                    return Err(ValidationError::InvalidTaxonomyEntry);
                }
            }
            TaxonomyLifecycle::Superseded => {
                if !nonempty(&self.title)
                    || !nonempty(&self.definition)
                    || !nonempty(&self.owner)
                    || !nonempty(&self.rationale)
                    || !nonempty(&self.approved_by)
                    || !nonempty(&self.approval_reference)
                    || !nonempty(&self.superseded_by)
                    || self.superseded_by.as_deref() == Some(self.id.as_str())
                {
                    return Err(ValidationError::InvalidTaxonomyEntry);
                }
            }
        }
        Ok(())
    }
}

impl TaxonomyRegistry {
    /// Validate version metadata, entry lifecycle rules, uniqueness, and references.
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.schema_version.trim().is_empty() || self.taxonomy_version.trim().is_empty() {
            return Err(ValidationError::InvalidTaxonomyVersion);
        }
        let mut ids = BTreeSet::new();
        for entry in &self.entries {
            entry.validate()?;
            if !ids.insert(entry.id.as_str()) {
                return Err(ValidationError::DuplicateTaxonomyId);
            }
        }
        for entry in &self.entries {
            if let Some(target) = entry.superseded_by.as_deref() {
                let target_entry = self.entries.iter().find(|candidate| candidate.id == target);
                if target == entry.id
                    || !matches!(
                        target_entry.map(|candidate| candidate.lifecycle),
                        Some(TaxonomyLifecycle::Approved)
                    )
                {
                    return Err(ValidationError::InvalidSupersession);
                }
            }
        }
        Ok(())
    }

    /// Require a complete, gap-free E001–E160 identifier namespace.
    pub fn validate_complete(&self) -> Result<(), ValidationError> {
        self.validate()?;
        if self.entries.len() != CANONICAL_EVENTUALITY_COUNT
            || (1..=CANONICAL_EVENTUALITY_COUNT).any(|number| {
                !self
                    .entries
                    .iter()
                    .any(|entry| entry.id == format!("E{number:03}"))
            })
        {
            return Err(ValidationError::IncompleteTaxonomy);
        }
        Ok(())
    }

    /// Materialize six NOT_ASSESSED obligations per canonical eventuality.
    pub fn assessment_obligations(&self) -> Result<Vec<AssessmentObligation>, ValidationError> {
        self.validate_complete()?;
        let mut obligations = Vec::with_capacity(CANONICAL_OBLIGATION_COUNT);
        let mut entries: Vec<&TaxonomyEntry> = self.entries.iter().collect();
        entries.sort_by(|left, right| left.id.cmp(&right.id));
        for entry in entries {
            for dimension in DIMENSIONS {
                obligations.push(AssessmentObligation {
                    eventuality_id: entry.id.clone(),
                    dimension,
                    status: CoverageStatus::NotAssessed,
                });
            }
        }
        Ok(obligations)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_event() -> Eventuality {
        Eventuality {
            id: "E001".into(),
            title: "Example interruption".into(),
            assessments: DIMENSIONS
                .iter()
                .map(|dimension| DimensionAssessment {
                    dimension: *dimension,
                    status: CoverageStatus::NotAssessed,
                    evidence: vec![],
                })
                .collect(),
        }
    }

    fn passing_evidence() -> Evidence {
        Evidence::from_bytes(
            "0123456789abcdef0123456789abcdef01234567",
            "artifacts/test.log",
            b"test passed",
            EvidenceOutcome::Pass,
        )
    }

    #[test]
    fn six_dimensions_are_required() {
        let mut event = empty_event();
        event.assessments.pop();
        assert_eq!(event.validate(), Err(ValidationError::MissingDimension));
    }

    #[test]
    fn duplicate_dimensions_are_rejected() {
        let mut event = empty_event();
        event.assessments[1].dimension = event.assessments[0].dimension;
        assert_eq!(event.validate(), Err(ValidationError::DuplicateDimension));
    }

    #[test]
    fn verified_without_passing_evidence_is_rejected() {
        let mut event = empty_event();
        event.assessments[0].status = CoverageStatus::Verified;
        assert_eq!(
            event.validate(),
            Err(ValidationError::VerifiedWithoutEvidence)
        );
    }

    #[test]
    fn verified_with_passing_commit_bound_evidence_is_accepted() {
        let mut event = empty_event();
        event.assessments[0].status = CoverageStatus::Verified;
        event.assessments[0].evidence.push(passing_evidence());
        assert_eq!(event.validate(), Ok(()));
        assert_eq!(event.verified_dimensions(), 1);
    }

    #[test]
    fn failing_evidence_does_not_verify_dimension() {
        let mut event = empty_event();
        event.assessments[0].status = CoverageStatus::Verified;
        let mut evidence = passing_evidence();
        evidence.outcome = EvidenceOutcome::Fail;
        event.assessments[0].evidence.push(evidence);
        assert_eq!(
            event.validate(),
            Err(ValidationError::VerifiedWithoutEvidence)
        );
    }

    #[test]
    fn malformed_commit_is_rejected() {
        let mut evidence = passing_evidence();
        evidence.commit = "main".into();
        assert_eq!(evidence.validate(), Err(ValidationError::InvalidCommit));
    }

    #[test]
    fn artifact_digest_is_sha256() {
        let evidence = passing_evidence();
        assert_eq!(evidence.sha256.len(), 64);
        assert!(evidence.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
    }

    fn reserved_registry() -> TaxonomyRegistry {
        TaxonomyRegistry {
            schema_version: "1.0.0".into(),
            taxonomy_version: "0.1.0-reserved".into(),
            entries: (1..=CANONICAL_EVENTUALITY_COUNT)
                .map(|number| TaxonomyEntry {
                    id: format!("E{number:03}"),
                    lifecycle: TaxonomyLifecycle::Reserved,
                    title: None,
                    definition: None,
                    owner: None,
                    rationale: None,
                    approved_by: None,
                    approval_reference: None,
                    superseded_by: None,
                })
                .collect(),
        }
    }

    #[test]
    fn complete_reserved_registry_generates_960_unassessed_obligations() {
        let registry = reserved_registry();
        let obligations = registry.assessment_obligations().unwrap();

        assert_eq!(obligations.len(), CANONICAL_OBLIGATION_COUNT);
        assert!(obligations
            .iter()
            .all(|item| item.status == CoverageStatus::NotAssessed));
        assert_eq!(
            obligations
                .iter()
                .filter(|item| item.eventuality_id == "E001")
                .count(),
            DIMENSIONS.len()
        );
        assert_eq!(
            obligations
                .iter()
                .filter(|item| item.eventuality_id == "E160")
                .count(),
            DIMENSIONS.len()
        );
    }

    #[test]
    fn registry_rejects_duplicate_identifier() {
        let mut registry = reserved_registry();
        registry.entries[1].id = "E001".into();
        assert_eq!(
            registry.validate(),
            Err(ValidationError::DuplicateTaxonomyId)
        );
    }

    #[test]
    fn registry_rejects_missing_identifier() {
        let mut registry = reserved_registry();
        registry.entries.pop();
        assert_eq!(
            registry.validate_complete(),
            Err(ValidationError::IncompleteTaxonomy)
        );
    }

    #[test]
    fn reserved_entry_cannot_smuggle_unreviewed_definition() {
        let mut registry = reserved_registry();
        registry.entries[0].title = Some("Unapproved definition".into());
        assert_eq!(
            registry.validate(),
            Err(ValidationError::InvalidTaxonomyEntry)
        );
    }

    #[test]
    fn approved_entry_requires_explicit_approval_provenance() {
        let mut registry = reserved_registry();
        {
            let entry = &mut registry.entries[0];
            entry.lifecycle = TaxonomyLifecycle::Approved;
            entry.title = Some("Reviewed event".into());
            entry.definition = Some("A precisely bounded condition.".into());
            entry.owner = Some("taxonomy-review-board".into());
            entry.rationale = Some("Supported by reviewed source material.".into());
        }
        assert_eq!(
            registry.validate(),
            Err(ValidationError::InvalidTaxonomyEntry)
        );
        {
            let entry = &mut registry.entries[0];
            entry.approved_by = Some("reviewer-role".into());
            entry.approval_reference = Some("decision-record-001".into());
        }
        assert_eq!(registry.validate(), Ok(()));
    }

    #[test]
    fn supersession_must_reference_an_existing_approved_replacement() {
        let mut registry = reserved_registry();
        {
            let entry = &mut registry.entries[1];
            entry.lifecycle = TaxonomyLifecycle::Superseded;
            entry.title = Some("Retired definition".into());
            entry.definition = Some("A prior reviewed definition.".into());
            entry.owner = Some("taxonomy-review-board".into());
            entry.rationale = Some("Replaced after review.".into());
            entry.approved_by = Some("reviewer-role".into());
            entry.approval_reference = Some("decision-record-002".into());
            entry.superseded_by = Some("E999".into());
        }
        assert_eq!(
            registry.validate(),
            Err(ValidationError::InvalidSupersession)
        );
        registry.entries[1].superseded_by = Some("E001".into());
        assert_eq!(
            registry.validate(),
            Err(ValidationError::InvalidSupersession)
        );
        {
            let target = &mut registry.entries[0];
            target.lifecycle = TaxonomyLifecycle::Approved;
            target.title = Some("Replacement definition".into());
            target.definition = Some("The reviewed replacement.".into());
            target.owner = Some("taxonomy-review-board".into());
            target.rationale = Some("Approved after review.".into());
            target.approved_by = Some("reviewer-role".into());
            target.approval_reference = Some("decision-record-003".into());
        }
        assert_eq!(registry.validate(), Ok(()));
    }

    #[test]
    fn generated_obligations_are_stably_sorted_by_identifier() {
        let mut registry = reserved_registry();
        registry.entries.reverse();
        let obligations = registry.assessment_obligations().unwrap();
        assert_eq!(obligations.first().unwrap().eventuality_id, "E001");
        assert_eq!(obligations.last().unwrap().eventuality_id, "E160");
    }
}

pub mod integration;
