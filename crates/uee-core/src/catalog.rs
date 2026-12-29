//! Typed interoperability boundary for the canonical IMIA eventuality catalog.
//!
//! IMIA owns event definitions, applicability, dependency declarations, and
//! operational coverage. UEE imports and validates those records; it does not
//! create a parallel catalog or infer missing edges/coverage.

use crate::Dimension;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

pub const IMIA_REPOSITORY: &str =
    "https://github.com/tltmgnt/IMIA-Integrated-Multidisciplinary-Intelligence-Architecture";
pub const CATALOG_PATH: &str = "research/p-vs-np/eventuality/EVENTUALITY_CATALOG.json";
pub const REGISTRY_PATH: &str = "research/p-vs-np/eventuality/UNIVERSAL_EVENTUALITY_REGISTRY.json";
pub const CATALOG_SCHEMA: &str = "imia.eventuality_catalog.v1";
pub const REGISTRY_ID: &str = "imia.omega.universal_eventuality_registry";
pub const EXPECTED_EVENT_COUNT: usize = 160;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum InteropError {
    #[error("invalid JSON in {0}")]
    InvalidJson(&'static str),
    #[error("unsupported or malformed catalog identity")]
    InvalidCatalogIdentity,
    #[error("source commit must be a full 40-character hexadecimal SHA")]
    InvalidSourceCommit,
    #[error("catalog or registry digest must be 64 lowercase hexadecimal characters")]
    InvalidDigest,
    #[error("catalog and registry event counts must both be exactly 160")]
    InvalidEventCount,
    #[error("duplicate or malformed event identifier: {0}")]
    InvalidEventId(String),
    #[error("catalog and registry definitions disagree for event {0}")]
    DefinitionMismatch(String),
    #[error("dependency declaration is malformed for event {0}")]
    InvalidDependency(String),
    #[error("dependency edge is missing its reciprocal declaration: {0} -> {1}")]
    NonReciprocalDependency(String, String),
    #[error("coverage applicability is partially NOT_APPLICABLE for event {0}")]
    PartialApplicability(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImiaCoverageDimension {
    Detection,
    Classification,
    Handling,
    EvidencePersistence,
    Recovery,
    Governance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UeeToImiaTarget {
    Operational(ImiaCoverageDimension),
    VerificationGateOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImiaToUeeTarget {
    Operational(Dimension),
    HostSpecific,
}

/// UEE Verification is a gate, not an IMIA operational coverage dimension.
/// IMIA Recovery remains host-specific and is not aliased to UEE Verification.
pub fn uee_to_imia_dimension(dimension: Dimension) -> UeeToImiaTarget {
    match dimension {
        Dimension::Detection => {
            UeeToImiaTarget::Operational(ImiaCoverageDimension::Detection)
        }
        Dimension::Classification => {
            UeeToImiaTarget::Operational(ImiaCoverageDimension::Classification)
        }
        Dimension::Handling => UeeToImiaTarget::Operational(ImiaCoverageDimension::Handling),
        Dimension::Persistence => {
            UeeToImiaTarget::Operational(ImiaCoverageDimension::EvidencePersistence)
        }
        Dimension::Governance => {
            UeeToImiaTarget::Operational(ImiaCoverageDimension::Governance)
        }
        Dimension::Verification => UeeToImiaTarget::VerificationGateOnly,
    }
}

pub fn imia_to_uee_dimension(dimension: ImiaCoverageDimension) -> ImiaToUeeTarget {
    match dimension {
        ImiaCoverageDimension::Detection => ImiaToUeeTarget::Operational(Dimension::Detection),
        ImiaCoverageDimension::Classification => {
            ImiaToUeeTarget::Operational(Dimension::Classification)
        }
        ImiaCoverageDimension::Handling => ImiaToUeeTarget::Operational(Dimension::Handling),
        ImiaCoverageDimension::EvidencePersistence => {
            ImiaToUeeTarget::Operational(Dimension::Persistence)
        }
        ImiaCoverageDimension::Governance => {
            ImiaToUeeTarget::Operational(Dimension::Governance)
        }
        ImiaCoverageDimension::Recovery => ImiaToUeeTarget::HostSpecific,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogReference {
    pub repository: &'static str,
    pub catalog_path: &'static str,
    pub registry_path: &'static str,
    pub catalog_schema: String,
    pub catalog_version: String,
    pub registry_version: String,
    pub source_commit: String,
    pub catalog_sha256: String,
    pub registry_sha256: String,
}

impl CatalogReference {
    /// Re-checks the identity and provenance fields before a reference is reused.
    pub fn validate(&self) -> Result<(), InteropError> {
        if self.repository != IMIA_REPOSITORY
            || self.catalog_path != CATALOG_PATH
            || self.registry_path != REGISTRY_PATH
            || self.catalog_schema != CATALOG_SCHEMA
            || self.catalog_version.trim().is_empty()
            || self.registry_version.trim().is_empty()
        {
            return Err(InteropError::InvalidCatalogIdentity);
        }
        if !valid_commit(&self.source_commit) {
            return Err(InteropError::InvalidSourceCommit);
        }
        if !valid_digest(&self.catalog_sha256) || !valid_digest(&self.registry_sha256) {
            return Err(InteropError::InvalidDigest);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventApplicability {
    Applicable,
    NotApplicable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ImiaCoverageStatus {
    NotImplemented,
    NotTested,
    Pass,
    Fail,
    Blocked,
    NotApplicable,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ImiaCoverage {
    pub detection: ImiaCoverageStatus,
    pub classification: ImiaCoverageStatus,
    pub handling: ImiaCoverageStatus,
    pub evidence_persistence: ImiaCoverageStatus,
    pub recovery: ImiaCoverageStatus,
    pub governance: ImiaCoverageStatus,
}

impl ImiaCoverage {
    fn statuses(&self) -> [ImiaCoverageStatus; 6] {
        [
            self.detection,
            self.classification,
            self.handling,
            self.evidence_persistence,
            self.recovery,
            self.governance,
        ]
    }

    fn applicability(&self, event_id: &str) -> Result<EventApplicability, InteropError> {
        let statuses = self.statuses();
        let excluded = statuses
            .iter()
            .filter(|status| **status == ImiaCoverageStatus::NotApplicable)
            .count();
        if excluded == statuses.len() {
            Ok(EventApplicability::NotApplicable)
        } else if excluded == 0 {
            Ok(EventApplicability::Applicable)
        } else {
            Err(InteropError::PartialApplicability(event_id.to_owned()))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ImiaDependencies {
    pub upstream_event_ids: Vec<String>,
    pub downstream_event_ids: Vec<String>,
    pub status: DependencyStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DependencyStatus {
    NotMapped,
    Mapped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedEvent {
    pub event_id: String,
    pub domain: String,
    pub title: String,
    pub trigger: String,
    pub required_response: String,
    pub proposed_transition: String,
    pub failure_response: String,
    pub recovery_action: String,
    pub terminal_disposition: String,
    pub dependencies: ImiaDependencies,
    pub coverage: ImiaCoverage,
    pub applicability: EventApplicability,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedRegistry {
    pub reference: CatalogReference,
    pub events: Vec<ImportedEvent>,
}

#[derive(Debug, Deserialize)]
struct CatalogDocument {
    schema: String,
    version: String,
    event_count: usize,
    events: Vec<CatalogEvent>,
}

#[derive(Debug, Deserialize)]
struct CatalogEvent {
    event_id: String,
    domain: String,
    trigger: String,
    eventuality: String,
    required_response: String,
    proposed_transition: String,
    failure_response: String,
    recovery_action: String,
    terminal_disposition: String,
}

#[derive(Debug, Deserialize)]
struct RegistryDocument {
    registry_id: String,
    registry_version: String,
    catalog_ref: String,
    catalog_schema: String,
    catalog_event_count: usize,
    events: Vec<RegistryEvent>,
}

#[derive(Debug, Deserialize)]
struct RegistryEvent {
    event_id: String,
    domain: String,
    eventuality: String,
    trigger: String,
    required_response: String,
    proposed_transition: String,
    failure_response: String,
    recovery_action: String,
    terminal_disposition: String,
    dependencies: ImiaDependencies,
    coverage: ImiaCoverage,
}

fn valid_commit(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn valid_event_id(value: &str) -> bool {
    value
        .strip_prefix('E')
        .and_then(|number| number.parse::<usize>().ok())
        .is_some_and(|number| {
            (1..=EXPECTED_EVENT_COUNT).contains(&number) && value == format!("E{number:03}")
        })
}

fn unique_event_map<T>(
    events: Vec<T>,
    id: impl for<'a> Fn(&'a T) -> &'a str,
) -> Result<BTreeMap<String, T>, InteropError> {
    let mut mapped = BTreeMap::new();
    for event in events {
        let event_id = id(&event);
        if !valid_event_id(event_id) || mapped.contains_key(event_id) {
            return Err(InteropError::InvalidEventId(event_id.to_owned()));
        }
        mapped.insert(event_id.to_owned(), event);
    }
    if mapped.len() != EXPECTED_EVENT_COUNT {
        return Err(InteropError::InvalidEventCount);
    }
    for number in 1..=EXPECTED_EVENT_COUNT {
        let expected = format!("E{number:03}");
        if !mapped.contains_key(&expected) {
            return Err(InteropError::InvalidEventId(expected));
        }
    }
    Ok(mapped)
}

fn validate_dependencies(events: &BTreeMap<String, RegistryEvent>) -> Result<(), InteropError> {
    for (event_id, event) in events {
        let upstream: BTreeSet<_> = event
            .dependencies
            .upstream_event_ids
            .iter()
            .cloned()
            .collect();
        let downstream: BTreeSet<_> = event
            .dependencies
            .downstream_event_ids
            .iter()
            .cloned()
            .collect();
        if upstream.len() != event.dependencies.upstream_event_ids.len()
            || downstream.len() != event.dependencies.downstream_event_ids.len()
            || upstream.contains(event_id)
            || downstream.contains(event_id)
        {
            return Err(InteropError::InvalidDependency(event_id.clone()));
        }
        for related in upstream.iter().chain(downstream.iter()) {
            if !events.contains_key(related) {
                return Err(InteropError::InvalidDependency(event_id.clone()));
            }
        }
        match event.dependencies.status {
            DependencyStatus::NotMapped if !upstream.is_empty() || !downstream.is_empty() => {
                return Err(InteropError::InvalidDependency(event_id.clone()));
            }
            DependencyStatus::Mapped if upstream.is_empty() && downstream.is_empty() => {
                return Err(InteropError::InvalidDependency(event_id.clone()));
            }
            _ => {}
        }
        for related in upstream {
            let reciprocal = &events[&related].dependencies.downstream_event_ids;
            if !reciprocal.contains(event_id) {
                return Err(InteropError::NonReciprocalDependency(
                    related,
                    event_id.clone(),
                ));
            }
        }
        for related in downstream {
            let reciprocal = &events[&related].dependencies.upstream_event_ids;
            if !reciprocal.contains(event_id) {
                return Err(InteropError::NonReciprocalDependency(
                    event_id.clone(),
                    related,
                ));
            }
        }
    }
    Ok(())
}

/// Imports the IMIA catalog and registry as one commit-bound snapshot.
///
/// The caller supplies the exact bytes read from the two canonical paths and
/// the Git commit from which both were read. Digests are computed locally;
/// caller-provided digest strings are never trusted.
pub fn import_imia_snapshot(
    catalog_json: &[u8],
    registry_json: &[u8],
    source_commit: &str,
) -> Result<ImportedRegistry, InteropError> {
    if !valid_commit(source_commit) {
        return Err(InteropError::InvalidSourceCommit);
    }
    let catalog: CatalogDocument = serde_json::from_slice(catalog_json)
        .map_err(|_| InteropError::InvalidJson("IMIA catalog"))?;
    let registry: RegistryDocument = serde_json::from_slice(registry_json)
        .map_err(|_| InteropError::InvalidJson("IMIA registry"))?;

    if catalog.schema != CATALOG_SCHEMA
        || catalog.version.trim().is_empty()
        || registry.registry_id != REGISTRY_ID
        || registry.registry_version.trim().is_empty()
        || registry.catalog_ref != "./EVENTUALITY_CATALOG.json"
        || registry.catalog_schema != CATALOG_SCHEMA
    {
        return Err(InteropError::InvalidCatalogIdentity);
    }
    if catalog.event_count != EXPECTED_EVENT_COUNT
        || registry.catalog_event_count != EXPECTED_EVENT_COUNT
    {
        return Err(InteropError::InvalidEventCount);
    }

    let catalog_events = unique_event_map(catalog.events, |event| &event.event_id)?;
    let registry_events = unique_event_map(registry.events, |event| &event.event_id)?;
    validate_dependencies(&registry_events)?;

    let mut imported = Vec::with_capacity(EXPECTED_EVENT_COUNT);
    for (event_id, catalog_event) in catalog_events {
        let registry_event = &registry_events[&event_id];
        if catalog_event.domain != registry_event.domain
            || catalog_event.eventuality != registry_event.eventuality
            || catalog_event.trigger != registry_event.trigger
            || catalog_event.required_response != registry_event.required_response
            || catalog_event.proposed_transition != registry_event.proposed_transition
            || catalog_event.failure_response != registry_event.failure_response
            || catalog_event.recovery_action != registry_event.recovery_action
            || catalog_event.terminal_disposition != registry_event.terminal_disposition
        {
            return Err(InteropError::DefinitionMismatch(event_id));
        }
        let applicability = registry_event.coverage.applicability(&event_id)?;
        imported.push(ImportedEvent {
            event_id,
            domain: catalog_event.domain.clone(),
            title: catalog_event.eventuality.clone(),
            trigger: catalog_event.trigger.clone(),
            required_response: catalog_event.required_response.clone(),
            proposed_transition: catalog_event.proposed_transition.clone(),
            failure_response: catalog_event.failure_response.clone(),
            recovery_action: catalog_event.recovery_action.clone(),
            terminal_disposition: catalog_event.terminal_disposition.clone(),
            dependencies: registry_event.dependencies.clone(),
            coverage: registry_event.coverage.clone(),
            applicability,
        });
    }

    let reference = CatalogReference {
        repository: IMIA_REPOSITORY,
        catalog_path: CATALOG_PATH,
        registry_path: REGISTRY_PATH,
        catalog_schema: catalog.schema,
        catalog_version: catalog.version,
        registry_version: registry.registry_version,
        source_commit: source_commit.to_owned(),
        catalog_sha256: digest(catalog_json),
        registry_sha256: digest(registry_json),
    };
    reference.validate()?;
    Ok(ImportedRegistry {
        reference,
        events: imported,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    fn fixtures() -> (Vec<u8>, Vec<u8>) {
        let mut catalog_events = Vec::new();
        let mut registry_events = Vec::new();
        for number in 1..=EXPECTED_EVENT_COUNT {
            let id = format!("E{number:03}");
            let base = json!({
                "event_id": id,
                "domain": "Test domain",
                "eventuality": format!("Event {number}"),
                "trigger": format!("Trigger {number}"),
                "required_response": "Record and contain",
                "proposed_transition": "REVIEW",
                "failure_response": "Quarantine",
                "recovery_action": "Retry only when safe",
                "terminal_disposition": "REVIEW"
            });
            catalog_events.push(base.clone());

            let mut registry = base;
            registry["dependencies"] = json!({
                "upstream_event_ids": [],
                "downstream_event_ids": [],
                "status": "NOT_MAPPED"
            });
            registry["coverage"] = json!({
                "detection": "NOT_IMPLEMENTED",
                "classification": "NOT_IMPLEMENTED",
                "handling": "NOT_IMPLEMENTED",
                "evidence_persistence": "NOT_IMPLEMENTED",
                "recovery": "NOT_IMPLEMENTED",
                "governance": "NOT_IMPLEMENTED"
            });
            registry_events.push(registry);
        }
        let catalog = json!({
            "schema": CATALOG_SCHEMA,
            "version": "1.0-proposed",
            "event_count": EXPECTED_EVENT_COUNT,
            "events": catalog_events
        });
        let registry = json!({
            "registry_id": REGISTRY_ID,
            "registry_version": "1.0.0",
            "catalog_ref": "./EVENTUALITY_CATALOG.json",
            "catalog_schema": CATALOG_SCHEMA,
            "catalog_event_count": EXPECTED_EVENT_COUNT,
            "events": registry_events
        });
        (
            serde_json::to_vec(&catalog).unwrap(),
            serde_json::to_vec(&registry).unwrap(),
        )
    }

    fn import(catalog: &[u8], registry: &[u8]) -> Result<ImportedRegistry, InteropError> {
        import_imia_snapshot(catalog, registry, COMMIT)
    }

    fn mutate_registry<F>(registry: &[u8], mutate: F) -> Vec<u8>
    where
        F: FnOnce(&mut Value),
    {
        let mut value: Value = serde_json::from_slice(registry).unwrap();
        mutate(&mut value);
        serde_json::to_vec(&value).unwrap()
    }

    #[test]
    fn imports_canonical_inventory_and_computes_commit_bound_digests() {
        let (catalog, registry) = fixtures();
        let imported = import(&catalog, &registry).unwrap();
        assert_eq!(imported.events.len(), EXPECTED_EVENT_COUNT);
        assert_eq!(imported.events[0].event_id, "E001");
        assert_eq!(
            imported.events[0].applicability,
            EventApplicability::Applicable
        );
        assert_eq!(imported.reference.source_commit, COMMIT);
        assert_eq!(imported.reference.catalog_sha256, digest(&catalog));
        assert_eq!(imported.reference.registry_sha256, digest(&registry));
        assert_eq!(imported.reference.validate(), Ok(()));
        assert_eq!(
            imported.events[0].coverage.detection,
            ImiaCoverageStatus::NotImplemented
        );
    }

    #[test]
    fn rejects_wrong_source_commit_and_duplicate_ids() {
        let (catalog, registry) = fixtures();
        assert_eq!(
            import_imia_snapshot(&catalog, &registry, "main"),
            Err(InteropError::InvalidSourceCommit)
        );
        let duplicate = mutate_registry(&registry, |value| {
            value["events"][1]["event_id"] = json!("E001");
        });
        assert!(matches!(
            import(&catalog, &duplicate),
            Err(InteropError::InvalidEventId(_))
        ));
    }

    #[test]
    fn rejects_catalog_registry_definition_drift() {
        let (catalog, registry) = fixtures();
        let drifted = mutate_registry(&registry, |value| {
            value["events"][0]["required_response"] = json!("different response");
        });
        assert!(matches!(
            import(&catalog, &drifted),
            Err(InteropError::DefinitionMismatch(_))
        ));
    }

    #[test]
    fn rejects_unmapped_dependency_edges_and_nonreciprocal_edges() {
        let (catalog, registry) = fixtures();
        let contradictory = mutate_registry(&registry, |value| {
            value["events"][0]["dependencies"]["downstream_event_ids"] = json!(["E002"]);
        });
        assert!(matches!(
            import(&catalog, &contradictory),
            Err(InteropError::InvalidDependency(_))
        ));

        let asymmetric = mutate_registry(&registry, |value| {
            value["events"][0]["dependencies"]["status"] = json!("MAPPED");
            value["events"][0]["dependencies"]["downstream_event_ids"] = json!(["E002"]);
            value["events"][1]["dependencies"]["status"] = json!("MAPPED");
        });
        assert!(matches!(
            import(&catalog, &asymmetric),
            Err(InteropError::NonReciprocalDependency(_, _))
        ));
    }

    #[test]
    fn rejects_partial_not_applicable_coverage() {
        let (catalog, registry) = fixtures();
        let partial = mutate_registry(&registry, |value| {
            value["events"][0]["coverage"]["detection"] = json!("NOT_APPLICABLE");
        });
        assert_eq!(
            import(&catalog, &partial),
            Err(InteropError::PartialApplicability("E001".into()))
        );
    }

    #[test]
    fn all_not_applicable_dimensions_exclude_event_without_erasing_record() {
        let (catalog, registry) = fixtures();
        let excluded = mutate_registry(&registry, |value| {
            for dimension in [
                "detection",
                "classification",
                "handling",
                "evidence_persistence",
                "recovery",
                "governance",
            ] {
                value["events"][0]["coverage"][dimension] = json!("NOT_APPLICABLE");
            }
        });
        let imported = import(&catalog, &excluded).unwrap();
        assert_eq!(
            imported.events[0].applicability,
            EventApplicability::NotApplicable
        );
        assert_eq!(imported.events.len(), EXPECTED_EVENT_COUNT);
    }


    #[test]
    fn five_operational_dimensions_round_trip_without_positional_aliasing() {
        for (uee, imia) in [
            (Dimension::Detection, ImiaCoverageDimension::Detection),
            (Dimension::Classification, ImiaCoverageDimension::Classification),
            (Dimension::Handling, ImiaCoverageDimension::Handling),
            (
                Dimension::Persistence,
                ImiaCoverageDimension::EvidencePersistence,
            ),
            (Dimension::Governance, ImiaCoverageDimension::Governance),
        ] {
            assert_eq!(
                uee_to_imia_dimension(uee),
                UeeToImiaTarget::Operational(imia)
            );
            assert_eq!(
                imia_to_uee_dimension(imia),
                ImiaToUeeTarget::Operational(uee)
            );
        }
    }

    #[test]
    fn crosswalk_does_not_alias_verification_and_recovery() {
        assert_eq!(
            uee_to_imia_dimension(Dimension::Verification),
            UeeToImiaTarget::VerificationGateOnly
        );
        assert_eq!(
            imia_to_uee_dimension(ImiaCoverageDimension::Recovery),
            ImiaToUeeTarget::HostSpecific
        );
        assert_eq!(
            uee_to_imia_dimension(Dimension::Persistence),
            UeeToImiaTarget::Operational(ImiaCoverageDimension::EvidencePersistence)
        );
    }
}
