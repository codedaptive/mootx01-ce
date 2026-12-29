//! Shared setup for the JSON import lane's unit tests: seed builders, the
//! parse-error matchers, the in-memory estate and the resume helpers.
//! Past 150 lines: the shared setup for this test folder; the determinism
//! setup is in support_determinism.rs.

use super::super::*;
use crate::drawer_mapping::DrawerMapping;
use crate::error::VaultKitError;
use crate::json_import_bridge::import_defaults::ADDED_BY;
use crate::test_support::TempPath;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::{
    adjectives::AdjectiveSensitivity,
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
};
use std::sync::{Arc, Mutex};

pub(super) fn fixture_seed_path() -> std::path::PathBuf {
    let manifest = env!("CARGO_MANIFEST_DIR");
    std::path::PathBuf::from(manifest)
        .join("../Tests/VaultKitTests/Fixtures/seedfile/valid_seed.json")
}

pub(super) fn parse_str(json: &str) -> Result<JsonSeedFile, VaultKitError> {
    JsonSeedFile::parse(json.as_bytes(), &JsonImportLimits::default(), 1_790_000_000_000)
}

/// Expect a SeedFileInvalid whose message contains every fragment.
pub(super) fn expect_parse_error(json: &str, limits: &JsonImportLimits, fragments: &[&str]) {
    match JsonSeedFile::parse(json.as_bytes(), limits, 1_790_000_000_000) {
        Ok(_) => panic!("expected SeedFileInvalid containing {fragments:?}; parse succeeded"),
        Err(VaultKitError::SeedFileInvalid(message)) => {
            for fragment in fragments {
                assert!(
                    message.contains(fragment),
                    "error message must contain \"{fragment}\"; got: {message}"
                );
            }
        }
        Err(other) => panic!("expected SeedFileInvalid; got {other:?}"),
    }
}

pub(super) fn expect_error(json: &str, fragments: &[&str]) {
    expect_parse_error(json, &JsonImportLimits::default(), fragments);
}

/// A minimal valid seed body the failure tests mutate one element at a
/// time.
pub(super) fn seed(records: &str, facts: &str, tunnels: &str) -> String {
    format!(
        "{{\"format_version\": 1, \"name\": \"t\", \"records\": {records}, \
         \"facts\": {facts}, \"tunnels\": {tunnels}}}"
    )
}

pub(super) const ONE_RECORD: &str = r#"[{"id": "r1", "content": "c1", "event_time": "2026-01-01T00:00:00Z", "room": "rm"}]"#;

pub(super) const NOW: i64 = 1_000_000_000_000i64;

pub(super) fn open_estate() -> (Arc<Mutex<EstateCoordinator>>, EstateHandle) {
    let mut coordinator = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new"));
    let handle = coordinator
        .open(store, OwnerCredentials::new("jsonimportbridge-rust-tests"), 0, 100)
        .expect("open estate");
    (Arc::new(Mutex::new(coordinator)), handle)
}

pub(super) fn fixture_file() -> JsonSeedFile {
    let data = std::fs::read(fixture_seed_path()).expect("fixture readable");
    JsonSeedFile::parse(&data, &JsonImportLimits::default(), 1_790_000_000_000).expect("valid")
}

pub(super) fn capture_lineage(
    coordinator: &Mutex<EstateCoordinator>,
    handle: &EstateHandle,
    key: &str,
    sensitivity: Option<AdjectiveSensitivity>,
) -> locus_kit::drawer::Drawer {
    let mut frame = CaptureFrame::new(
        format!("occupies {key}"),
        CaptureChannel::ImportedFile,
        "rm",
        LatticeAnchor::udc("000"),
        "test",
        "no-embedding",
    );
    frame.lineage_id = Some(DrawerMapping::lineage_id(key));
    if let Some(s) = sensitivity {
        frame.sensitivity = s;
    }
    coordinator.lock().unwrap().capture(handle, frame, NOW).expect("capture")
}

pub(super) fn temp_seed_file(json: &str) -> TempPath {
    let seed = TempPath::file("jsonimport-rust-test", "json");
    std::fs::write(seed.path(), json).expect("temp seed writable");
    seed
}

pub(super) fn stored_tunnels(
    coordinator: &Mutex<EstateCoordinator>,
    handle: &EstateHandle,
    wing: &str,
) -> Vec<locus_kit::tunnel::Tunnel> {
    coordinator
        .lock()
        .unwrap()
        .recall_tunnels(handle, wing)
        .expect("tunnels")
        .into_iter()
        .filter(|t| t.added_by != "nodeTopologyProvider")
        .collect()
}

/// The SeedFileInvalid message for a seed that must fail; panics otherwise.
pub(super) fn invalid_subject_message(json: &str) -> String {
    match parse_str(json) {
        Ok(_) => panic!("expected SeedFileInvalid; parse succeeded"),
        Err(VaultKitError::SeedFileInvalid(message)) => message,
        Err(other) => panic!("expected SeedFileInvalid; got {other:?}"),
    }
}

/// One seed record's JSON. `content` and `room` vary per test; the event
/// time is derived from the index so records are distinct.
pub(super) fn resume_record(
    index: usize,
    content: Option<&str>,
    room: &str,
    kind: &str,
    subject: Option<&str>,
) -> String {
    let content = content
        .map(str::to_string)
        .unwrap_or_else(|| format!("content of record {index}"));
    let subject_field = subject
        .map(|s| format!(", \"subject\": \"{s}\""))
        .unwrap_or_default();
    format!(
        "{{\"id\": \"r{index}\", \"content\": \"{content}\", \
         \"event_time\": \"2026-02-{:02}T10:00:00Z\", \
         \"wing\": \"ResumeWing\", \"room\": \"{room}\", \"kind\": \"{kind}\"{subject_field}}}",
        index + 1
    )
}

pub(super) fn plain_record(index: usize) -> String {
    resume_record(index, None, "rm", "prose", None)
}

/// A seed of records `0..count` with a fact on every record and a tunnel
/// from each record to the next. `changing` swaps in a different record
/// JSON for one index (a seed that changed between the two calls).
pub(super) fn resume_seed_json(count: usize, changing: &[(usize, String)]) -> String {
    let records: Vec<String> = (0..count)
        .map(|i| {
            changing
                .iter()
                .find(|(index, _)| *index == i)
                .map(|(_, json)| json.clone())
                .unwrap_or_else(|| plain_record(i))
        })
        .collect();
    let facts: Vec<String> = (0..count)
        .map(|i| {
            format!(
                "{{\"subject\": \"s{i}\", \"predicate\": \"is\", \"object\": \"o{i}\", \"record_id\": \"r{i}\"}}"
            )
        })
        .collect();
    let tunnels: Vec<String> = (0..count.saturating_sub(1))
        .map(|i| format!("{{\"from\": \"r{i}\", \"to\": \"r{}\", \"kind\": \"references\"}}", i + 1))
        .collect();
    format!(
        "{{\"format_version\": 1, \"name\": \"resume-seed\", \"records\": [{}], \"facts\": [{}], \"tunnels\": [{}]}}",
        records.join(","),
        facts.join(","),
        tunnels.join(",")
    )
}

pub(super) fn import_json(
    coordinator: &Arc<Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    json: &str,
) -> Result<JsonImportReport, VaultKitError> {
    let path_guard = temp_seed_file(json);
    let path = path_guard.path();
    let result = JsonImportBridge::new(Arc::clone(coordinator)).import_seed(
        path,
        handle,
        None,
        NOW,
        None,
        genius_locus_kit::EncodeSpeed::Foreground,
    );
    result
}

pub(super) fn resume_counts(coordinator: &Mutex<EstateCoordinator>, handle: &EstateHandle) -> (usize, usize, usize) {
    let tunnels = stored_tunnels(coordinator, handle, "ResumeWing")
        .into_iter()
        .filter(|t| t.added_by == ADDED_BY)
        .count();
    let coordinator = coordinator.lock().unwrap();
    (
        coordinator.count_drawer_rows(handle).expect("drawer count"),
        coordinator.recall_kg_facts(handle).expect("facts").len(),
        tunnels,
    )
}
