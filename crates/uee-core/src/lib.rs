//! Core types for Universal Eventuality Engineering.
//!
//! This crate intentionally distinguishes a requirement mapping from verified
//! evidence. It does not claim that a local record proves system-wide coverage.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use thiserror::Error;

pub const SCHEMA_VERSION: &str = "1.0.0";

pub const DIMENSIONS: [Dimension; 6] = [
    Dimension::Detection,
    Dimension::Classification,
    Dimension::Handling,
    Dimension::Persistence,
    Dimension::Governance,
    Dimension::Verification,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dimension {
    Detection,
    Classification,
    Handling,
    Persistence,
    Governance,
    Verification,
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
    /// Explicit schema contract version; unknown versions fail validation.
    pub schema_version: String,
    /// Stable identifier, e.g. E001. Identifier syntax is validated, taxonomy
    /// meaning and ownership are maintained by the adopting program.
    pub id: String,
    pub title: String,
    pub assessments: Vec<DimensionAssessment>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ValidationError {
    #[error("unsupported eventuality schema version")]
    UnsupportedSchemaVersion,
    #[error("eventuality identifier must match E followed by three digits")]
    InvalidId,
    #[error("eventuality title must not be empty")]
    EmptyTitle,
    #[error("duplicate dimension assessment")]
    DuplicateDimension,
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
        if self.schema_version != SCHEMA_VERSION {
            return Err(ValidationError::UnsupportedSchemaVersion);
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_event() -> Eventuality {
        Eventuality {
            schema_version: SCHEMA_VERSION.into(),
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
    fn unknown_schema_versions_fail_closed() {
        let mut event = empty_event();
        event.schema_version = "2.0.0".into();
        assert_eq!(
            event.validate(),
            Err(ValidationError::UnsupportedSchemaVersion)
        );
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
}
