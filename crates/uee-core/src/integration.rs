//! Versioned import contract for IMIA's existing six-dimensional coverage records.
//!
//! This module validates an interchange payload. It does not replace IMIA's
//! event registry, lifecycle journal, evidence store, or governance authority.
//! Source PASS/FAIL values are preserved and are never promoted automatically
//! to UEE Verified: IMIA's current coverage record has references and a tested
//! commit, but does not carry a digest of the exact evidence artifact.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use thiserror::Error;

pub const IMIA_COVERAGE_SCHEMA_VERSION: &str = "1.0.0";
pub const IMIA_DIMENSION_COUNT: usize = 6;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImiaCoverageBundle {
    pub schema_version: String,
    pub taxonomy_version: String,
    pub source_repository: String,
    pub source_commit: String,
    pub events: Vec<ImiaEventCoverage>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImiaEventCoverage {
    pub event_id: String,
    pub applicable: bool,
    pub detection: ImiaCoverageStatus,
    pub classification: ImiaCoverageStatus,
    pub handling: ImiaCoverageStatus,
    pub evidence: ImiaCoverageStatus,
    pub recovery: ImiaCoverageStatus,
    pub governance: ImiaCoverageStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exclusion_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub implementation_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tested_commit: Option<String>,
}

/// IMIA's source vocabulary is retained losslessly. It is intentionally not
/// aliased to UEE CoverageStatus because PASS and FAIL have different semantics
/// from UEE's evidence-backed Verified and RegressionDetected states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ImiaCoverageStatus {
    NotImplemented,
    NotTested,
    Pass,
    Fail,
    Blocked,
    NotApplicable,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ImiaContractError {
    #[error("unsupported IMIA coverage schema version")]
    UnsupportedSchemaVersion,
    #[error("taxonomy version and source repository are required")]
    MissingBundleMetadata,
    #[error("source commit must be a full 40-character hexadecimal SHA")]
    InvalidSourceCommit,
    #[error("event identifier must be E001-E160 or UNCLASSIFIED")]
    InvalidEventId,
    #[error("duplicate event identifier")]
    DuplicateEventId,
    #[error("NOT_APPLICABLE requires all six dimensions excluded and an exclusion reason")]
    InvalidExclusion,
    #[error("applicable events cannot mark an individual dimension NOT_APPLICABLE")]
    PartialExclusion,
    #[error("IMIA PASS requires implementation_ref, test_ref, and tested_commit")]
    PassWithoutProvenance,
    #[error("tested_commit must be a full 40-character hexadecimal SHA")]
    InvalidTestedCommit,
}

fn is_full_sha(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

impl ImiaEventCoverage {
    fn statuses(&self) -> [ImiaCoverageStatus; IMIA_DIMENSION_COUNT] {
        [
            self.detection,
            self.classification,
            self.handling,
            self.evidence,
            self.recovery,
            self.governance,
        ]
    }

    pub fn requires_digest_backed_evidence(&self) -> bool {
        self.statuses().contains(&ImiaCoverageStatus::Pass)
    }

    fn validate(&self) -> Result<(), ImiaContractError> {
        let valid_id = self.event_id == "UNCLASSIFIED"
            || self
                .event_id
                .strip_prefix('E')
                .filter(|number| {
                    number.len() == 3 && number.bytes().all(|byte| byte.is_ascii_digit())
                })
                .and_then(|number| number.parse::<u16>().ok())
                .is_some_and(|number| (1..=160).contains(&number));
        if !valid_id {
            return Err(ImiaContractError::InvalidEventId);
        }

        let statuses = self.statuses();
        if !self.applicable {
            if statuses
                .iter()
                .any(|status| *status != ImiaCoverageStatus::NotApplicable)
                || self
                    .exclusion_reason
                    .as_deref()
                    .unwrap_or("")
                    .trim()
                    .is_empty()
            {
                return Err(ImiaContractError::InvalidExclusion);
            }
        } else if statuses.contains(&ImiaCoverageStatus::NotApplicable) {
            return Err(ImiaContractError::PartialExclusion);
        }

        if self.requires_digest_backed_evidence() {
            if self
                .implementation_ref
                .as_deref()
                .unwrap_or("")
                .trim()
                .is_empty()
                || self.test_ref.as_deref().unwrap_or("").trim().is_empty()
                || self
                    .tested_commit
                    .as_deref()
                    .map_or(true, |sha| !is_full_sha(sha))
            {
                return Err(ImiaContractError::PassWithoutProvenance);
            }
        } else if let Some(sha) = self.tested_commit.as_deref() {
            if !is_full_sha(sha) {
                return Err(ImiaContractError::InvalidTestedCommit);
            }
        }
        Ok(())
    }
}

impl ImiaCoverageBundle {
    pub fn validate(&self) -> Result<(), ImiaContractError> {
        if self.schema_version != IMIA_COVERAGE_SCHEMA_VERSION {
            return Err(ImiaContractError::UnsupportedSchemaVersion);
        }
        if self.taxonomy_version.trim().is_empty() || self.source_repository.trim().is_empty() {
            return Err(ImiaContractError::MissingBundleMetadata);
        }
        if !is_full_sha(&self.source_commit) {
            return Err(ImiaContractError::InvalidSourceCommit);
        }
        let mut ids = BTreeSet::new();
        for event in &self.events {
            event.validate()?;
            if !ids.insert(event.event_id.as_str()) {
                return Err(ImiaContractError::DuplicateEventId);
            }
        }
        Ok(())
    }

    /// Count source-reported PASS dimensions. This is deliberately not a count
    /// of UEE Verified dimensions; digest-backed evidence validation is separate.
    pub fn host_reported_pass_dimensions(&self) -> usize {
        self.events
            .iter()
            .flat_map(ImiaEventCoverage::statuses)
            .filter(|status| *status == ImiaCoverageStatus::Pass)
            .count()
    }

    pub fn pass_dimensions_pending_digest_evidence(&self) -> usize {
        self.events
            .iter()
            .filter(|event| event.requires_digest_backed_evidence())
            .map(|event| {
                event
                    .statuses()
                    .iter()
                    .filter(|status| **status == ImiaCoverageStatus::Pass)
                    .count()
            })
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(id: &str) -> ImiaEventCoverage {
        ImiaEventCoverage {
            event_id: id.into(),
            applicable: true,
            detection: ImiaCoverageStatus::NotTested,
            classification: ImiaCoverageStatus::NotImplemented,
            handling: ImiaCoverageStatus::Blocked,
            evidence: ImiaCoverageStatus::NotTested,
            recovery: ImiaCoverageStatus::NotTested,
            governance: ImiaCoverageStatus::NotTested,
            exclusion_reason: None,
            implementation_ref: None,
            test_ref: None,
            tested_commit: None,
        }
    }

    fn bundle(events: Vec<ImiaEventCoverage>) -> ImiaCoverageBundle {
        ImiaCoverageBundle {
            schema_version: IMIA_COVERAGE_SCHEMA_VERSION.into(),
            taxonomy_version: "imia-eventualities-v1".into(),
            source_repository:
                "tltmgnt/IMIA-Integrated-Multidisciplinary-Intelligence-Architecture".into(),
            source_commit: "f".repeat(40),
            events,
        }
    }

    #[test]
    fn imports_shared_fixture_emitted_by_imia_exporter() {
        let payload = include_str!("../../../fixtures/imia-coverage-export.v1.json");
        let imported: ImiaCoverageBundle = serde_json::from_str(payload).unwrap();
        assert_eq!(imported.validate(), Ok(()));
        assert_eq!(imported.host_reported_pass_dimensions(), 1);
        assert_eq!(imported.pass_dimensions_pending_digest_evidence(), 1);
    }

    #[test]
    fn imports_applicable_and_explicitly_excluded_events() {
        let applicable = record("E001");
        let mut excluded = record("E002");
        excluded.applicable = false;
        excluded.detection = ImiaCoverageStatus::NotApplicable;
        excluded.classification = ImiaCoverageStatus::NotApplicable;
        excluded.handling = ImiaCoverageStatus::NotApplicable;
        excluded.evidence = ImiaCoverageStatus::NotApplicable;
        excluded.recovery = ImiaCoverageStatus::NotApplicable;
        excluded.governance = ImiaCoverageStatus::NotApplicable;
        excluded.exclusion_reason = Some("Outside this system boundary".into());

        assert_eq!(bundle(vec![applicable, excluded]).validate(), Ok(()));
    }

    #[test]
    fn rejects_exclusion_without_reason_or_with_mixed_statuses() {
        let mut excluded = record("E001");
        excluded.applicable = false;
        assert_eq!(
            excluded.validate(),
            Err(ImiaContractError::InvalidExclusion)
        );

        excluded.detection = ImiaCoverageStatus::NotApplicable;
        excluded.classification = ImiaCoverageStatus::NotApplicable;
        excluded.handling = ImiaCoverageStatus::NotApplicable;
        excluded.evidence = ImiaCoverageStatus::NotApplicable;
        excluded.recovery = ImiaCoverageStatus::NotApplicable;
        excluded.governance = ImiaCoverageStatus::NotApplicable;
        excluded.exclusion_reason = Some("Not applicable".into());
        assert_eq!(excluded.validate(), Ok(()));
    }

    #[test]
    fn rejects_partial_not_applicable_dimensions() {
        let mut event = record("E001");
        event.recovery = ImiaCoverageStatus::NotApplicable;
        assert_eq!(event.validate(), Err(ImiaContractError::PartialExclusion));
    }

    #[test]
    fn source_pass_requires_refs_and_exact_tested_commit() {
        let mut event = record("E001");
        event.detection = ImiaCoverageStatus::Pass;
        assert_eq!(
            event.validate(),
            Err(ImiaContractError::PassWithoutProvenance)
        );

        event.implementation_ref = Some("src/assurance.rs".into());
        event.test_ref = Some("coverage::pass_case".into());
        event.tested_commit = Some("a".repeat(40));
        assert_eq!(event.validate(), Ok(()));
        assert!(event.requires_digest_backed_evidence());
    }

    #[test]
    fn rejects_malformed_tested_commit() {
        let mut event = record("E001");
        event.tested_commit = Some("main".into());
        assert_eq!(
            event.validate(),
            Err(ImiaContractError::InvalidTestedCommit)
        );
    }

    #[test]
    fn rejects_unpadded_event_ids_that_schema_would_reject() {
        assert!(record("E1").validate().is_err());
    }

    #[test]
    fn rejects_duplicate_event_ids() {
        assert_eq!(
            bundle(vec![record("E001"), record("E001")]).validate(),
            Err(ImiaContractError::DuplicateEventId)
        );
    }

    #[test]
    fn rejects_unknown_schema_version_and_bad_source_commit() {
        let mut value = bundle(vec![]);
        value.schema_version = "2.0.0".into();
        assert_eq!(
            value.validate(),
            Err(ImiaContractError::UnsupportedSchemaVersion)
        );
        value.schema_version = IMIA_COVERAGE_SCHEMA_VERSION.into();
        value.source_commit = "short".into();
        assert_eq!(
            value.validate(),
            Err(ImiaContractError::InvalidSourceCommit)
        );
    }

    #[test]
    fn source_pass_is_not_counted_as_uee_verified() {
        let mut event = record("E001");
        event.detection = ImiaCoverageStatus::Pass;
        event.implementation_ref = Some("src/lib.rs".into());
        event.test_ref = Some("test::passing".into());
        event.tested_commit = Some("a".repeat(40));
        let imported = bundle(vec![event]);
        assert_eq!(imported.validate(), Ok(()));
        assert_eq!(imported.host_reported_pass_dimensions(), 1);
        assert_eq!(imported.pass_dimensions_pending_digest_evidence(), 1);
    }
}
