use std::sync::Arc;

use genius_locus_kit::estate_database_classifier::classify;
use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatStore, EstateFormatVersion, MigrationRequiredCause};
use genius_locus_kit::signal_read::SignalReadError;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use uuid::Uuid;

mod support;
use support::FailingStorage;

#[test]
fn estate_format_error_display() {
    let cases = [
        (
            EstateFormatError::MigrationRequired {
                current: EstateFormatVersion::CURRENT,
                cause: MigrationRequiredCause::Unstamped,
            },
            "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped",
        ),
        (
            EstateFormatError::Unsupported {
                found: EstateFormatVersion::V1_18,
                current: EstateFormatVersion::V1_19,
            },
            "estate format 1.18 is not directly supported by GLK 1.19",
        ),
        (EstateFormatError::Storage("disk gone".into()), "estate format storage failure: disk gone"),
    ];
    let mut failures = Vec::new();
    for (error, expected) in cases {
        let actual = error.to_string();
        if actual != expected {
            failures.push(format!("{error:?}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn signal_read_error_display() {
    let cases = [
        (SignalReadError::InvalidMode("x".into()), "invalid signal mode: x"),
        (SignalReadError::InvalidLimit(0), "invalid signal limit: 0"),
        (SignalReadError::InvalidBudget(0), "invalid signal budget: 0"),
        (SignalReadError::EmptyQuery, "empty signal query"),
        (SignalReadError::UnsupportedFilter, "unsupported signal filter"),
        (SignalReadError::Underlying("r".into()), "signal read failed: r"),
        (SignalReadError::CentroidCommitLost, "container centroid commit lost to a concurrent fold; retry"),
    ];
    let mut failures = Vec::new();
    for (error, expected) in cases {
        let actual = error.to_string();
        if actual != expected {
            failures.push(format!("{error:?}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn read_if_present_reports_storage_display() {
    let storage = FailingStorage(EstateConfiguration::new(Uuid::nil(), BackendConfiguration::InMemory));
    assert_eq!(
        EstateFormatStore::new(Arc::new(storage)).read_if_present(),
        Err(EstateFormatError::Storage("backend unavailable: injected".into())),
    );
}

#[test]
fn stamp_reports_storage_display() {
    let storage = FailingStorage(EstateConfiguration::new(Uuid::nil(), BackendConfiguration::InMemory));
    assert_eq!(
        EstateFormatStore::new(Arc::new(storage)).stamp(EstateFormatVersion::CURRENT, 0),
        Err(EstateFormatError::Storage("backend unavailable: injected".into())),
    );
}

#[test]
fn classify_reports_storage_display() {
    let cases = [
        ("in-memory catalog", BackendConfiguration::InMemory),
        ("sqlite ledger", BackendConfiguration::Sqlite { path: "unused".into(), busy_timeout_secs: 0.0 }),
    ];
    let mut failures = Vec::new();
    for (label, backend) in cases {
        let storage = FailingStorage(EstateConfiguration::new(Uuid::nil(), backend));
        if !matches!(
            classify(&storage),
            Err(EstateFormatError::Storage(reason)) if reason == "backend unavailable: injected"
        ) {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "failed cases: {}", failures.join(", "));
}

#[test]
fn grant_store_error_display() {
    use genius_locus_kit::grants::GrantStoreError as E;
    let cases = [
        (E::CorruptRow("bad row".into()), "corrupt grant row: bad row"),
        (E::CorruptIssuedAt { stored_text: "bad date".into() }, "grants.issued_at is not an ISO-8601 date: bad date"),
        (E::StorageFailure("disk gone".into()), "grant store storage failure: disk gone"),
        (E::InvalidRevocationTime { text: "bad time".into() }, "revocation time is not ISO-8601 text: bad time"),
        (E::LegacyWireForm { column: "scope_json".into(), fix_it: "upgrade the estate".into() }, "upgrade the estate"),
        (E::UnconvertedWireForm { id: Uuid::nil(), column: "lifetime_json".into(), fix_it: "reissue the grant".into() }, "reissue the grant"),
    ];
    let failures: Vec<_> = cases.into_iter().filter_map(|(error, expected)| {
        let actual = error.to_string();
        (actual != expected).then(|| format!("{error:?}: expected {expected:?}, got {actual:?}"))
    }).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn derivation_store_error_display() {
    use genius_locus_kit::derivations::DerivationStoreError as E;
    let cases = [
        (E::Invalid("bad".into()), "invalid derivation: bad"),
        (E::Collision("duplicate".into()), "derivation collision: duplicate"),
        (E::SourceChanged, "derivation source changed"),
        (E::Storage("disk gone".into()), "derivation store storage failure: disk gone"),
    ];
    let failures: Vec<_> = cases.into_iter().filter_map(|(error, expected)| {
        let actual = error.to_string();
        (actual != expected).then(|| format!("{error:?}: expected {expected:?}, got {actual:?}"))
    }).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn lattice_verb_error_display() {
    use genius_locus_kit::lattice_scoring::LatticeVerbError as E;
    let cases = [
        (E::EstateNotOpen { estate_uuid: [7; 16] }, "estate 07070707-0707-0707-0707-070707070707 is not open in this kit"),
        (E::InvalidPolicy, "invalid lattice policy"),
        (E::Underlying { reason: "disk gone".into() }, "disk gone"),
    ];
    let failures: Vec<_> = cases.into_iter().filter_map(|(error, expected)| {
        let actual = error.to_string();
        (actual != expected).then(|| format!("{error:?}: expected {expected:?}, got {actual:?}"))
    }).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn estate_database_state_display_vectors() {
    use genius_locus_kit::estate_database_classifier::EstateDatabaseState as State;
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/Conformance/estate_database_state_display_vectors.json");
    let fixture: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let storage = persistence_kit::inmemory::InMemoryStorage::with_estate(Uuid::nil());
    let mut failures = Vec::new();
    for row in fixture["cases"].as_array().unwrap() {
        let name = row["state"].as_str().unwrap();
        let state = match name {
            "new" => classify(&storage).unwrap(),
            "notAnEstate" => State::NotAnEstate,
            "migrationRequired" => State::MigrationRequired,
            "stamped" => State::Stamped(EstateFormatVersion {
                major: u32::try_from(row["major"].as_u64().unwrap()).unwrap(),
                minor: u32::try_from(row["minor"].as_u64().unwrap()).unwrap(),
            }),
            other => panic!("unknown state {other}"),
        };
        let expected = row["expected"].as_str().unwrap();
        let actual = state.to_string();
        if actual != expected { failures.push(format!("{name}: expected {expected:?}, got {actual:?}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn query_room_topics_reports_stale_handle_display() {
    let kit = genius_locus_kit::EstateCoordinator::new();
    let handle = genius_locus_kit::EstateHandle::new([7; 16], 0, 100).unwrap();
    let result = kit.query_room_topics(&handle, "room", "query", &locus_kit::filter::Filter::Unconfirmed, 1, 1, None);
    assert!(matches!(result, Err(SignalReadError::Underlying(reason)) if reason == "estate 07070707-0707-0707-0707-070707070707 is not open in this kit"));
}

#[test]
fn query_scoped_lsa_reports_stale_handle_display() {
    let kit = genius_locus_kit::EstateCoordinator::new();
    let handle = genius_locus_kit::EstateHandle::new([7; 16], 0, 100).unwrap();
    let result = kit.query_scoped_lsa(&handle, "query", &["wing".into()], &locus_kit::filter::Filter::Unconfirmed, 1, None, None);
    assert!(matches!(result, Err(SignalReadError::Underlying(reason)) if reason == "estate 07070707-0707-0707-0707-070707070707 is not open in this kit"));
}

#[test]
fn worker_preference_json_reports_stale_handle_display() {
    let kit = genius_locus_kit::EstateCoordinator::new();
    let handle = genius_locus_kit::EstateHandle::new([7; 16], 0, 100).unwrap();
    assert_eq!(kit.worker_preference_json(&handle, "feature_preference.fact-extraction"),
        Err("estate 07070707-0707-0707-0707-070707070707 is not open in this kit".into()));
}

#[test]
fn review_lattice_scores_reports_stale_handle_display() {
    let kit = genius_locus_kit::EstateCoordinator::new();
    let handle = genius_locus_kit::EstateHandle::new([7; 16], 0, 100).unwrap();
    let catalog = lattice_lib::lattice_scoring::LatticeLabelCatalog {
        catalog_id: "catalog".into(), lattice_digest: "digest".into(), language: "en".into(),
        depth: 1, labels: Vec::new(),
    };
    let policy = genius_locus_kit::lattice_suggestion_adapter::LatticeScorePolicy {
        catalog_id: "catalog".into(), policy_revision: "revision".into(),
        quality_ranks: Default::default(), minimum_score_by_profile: Default::default(),
    };
    let result = kit.review_lattice_scores(&handle, &[], &catalog, &policy);
    assert!(matches!(result, Err(reason) if reason == "estate 07070707-0707-0707-0707-070707070707 is not open in this kit"));
}
