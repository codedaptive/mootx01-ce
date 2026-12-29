// codechi:test rit
// Checks shared conflict-policy vectors through Federation's receive path.
// The Swift twin, ConflictPolicyVectorTests.swift, reads the same file.
// Expected outcomes come from SPEC B-4.

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use convergence_kit::{
    ConflictPolicy, FederationRelay, FederationSyncEngine, HyperplaneFamilySpec, LocalIdentity,
    SyncDirection, SyncEngine, SyncEventKind, SyncManifest, SyncRecord, SyncValueMap, SyncedTable,
};
use persistence_kit::{
    inmemory::InMemoryStorage, Column, ColumnDeclaration, ColumnType, SchemaDeclaration, Storage,
    StoragePredicate, TableDeclaration, TypedValue,
};
use serde::Deserialize;
use substrate_types::hlc::HLC;
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Fixture {
    #[serde(rename = "description")]
    _description: String,
    #[serde(rename = "kitID")]
    kit_id: String,
    schema_version: i32,
    table: String,
    vectors: Vec<Vector>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Vector {
    name: String,
    policy: String,
    allows_tombstones: bool,
    #[serde(rename = "rule")]
    _rule: String,
    #[serde(rename = "note")]
    _note: Option<String>,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
struct Step {
    event: String,
    value: Option<String>,
    hlc: i64,
    expect: Expected,
}

#[derive(Deserialize)]
struct Expected {
    value: Option<String>,
    pulled: usize,
    conflicts: usize,
}

fn fixture() -> Fixture {
    serde_json::from_str(include_str!("../../conflict-policy-vectors.json"))
        .expect("decode conflict policy fixture")
}

fn policy(name: &str) -> ConflictPolicy {
    match name {
        "lastWriterWinsByHLC" => ConflictPolicy::LastWriterWinsByHLC,
        "appendOnly" => ConflictPolicy::AppendOnly,
        "remoteWins" => ConflictPolicy::RemoteWins,
        "localWins" => ConflictPolicy::LocalWins,
        _ => panic!("unknown conflict policy: {name}"),
    }
}

fn storage(fixture: &Fixture) -> Arc<dyn Storage> {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&SchemaDeclaration::new(
        &fixture.kit_id,
        fixture.schema_version,
        vec![TableDeclaration::new(
            &fixture.table,
            vec![
                ColumnDeclaration::new("id", ColumnType::Uuid),
                ColumnDeclaration::new("note", ColumnType::Text),
            ],
            vec!["id".to_string()],
        )],
    )).expect("open items schema");
    storage
}

#[test]
fn fixture_coverage() {
    let fixture = fixture();
    let expected_names: HashSet<String> = [("L", 10), ("A", 5), ("T", 6), ("R", 4), ("W", 4)]
        .into_iter()
        .flat_map(|(prefix, count)| (1..=count).map(move |n| format!("{prefix}{n}")))
        .collect();
    assert_eq!(fixture.vectors.len(), 29);
    assert_eq!(fixture.vectors.iter().map(|v| v.name.clone()).collect::<HashSet<_>>(), expected_names);
    let groups: HashSet<_> = fixture.vectors.iter().map(|v| (v.policy.as_str(), v.allows_tombstones)).collect();
    assert_eq!(groups, HashSet::from([
        ("lastWriterWinsByHLC", false), ("appendOnly", false), ("appendOnly", true),
        ("remoteWins", false), ("localWins", false),
    ]));
}

#[test]
fn each_conflict_policy_vector() {
    let fixture = fixture();
    for vector in &fixture.vectors {
        let relay = Arc::new(FederationRelay::new());
        let mut sender = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
        let mut receiver = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay);
        let receiver_storage = storage(&fixture);
        let mut table = SyncedTable::new(&fixture.table, "id")
            .with_direction(SyncDirection::Bidirectional)
            .with_conflict_policy(policy(&vector.policy));
        if vector.allows_tombstones {
            table = table.with_tombstones();
        }
        let manifest = || SyncManifest::new(
            &fixture.kit_id, fixture.schema_version, "conflict-policy-vectors", vec![table.clone()],
        );
        sender.enable(manifest(), storage(&fixture)).expect("enable sender");
        receiver.enable(manifest(), receiver_storage.clone()).expect("enable receiver");
        let family = HyperplaneFamilySpec::new(0x5217_01);
        sender.pair(&receiver, family).expect("pair sender");
        receiver.pair(&sender, family).expect("pair receiver");
        let id = Uuid::new_v4();
        for (index, step) in vector.steps.iter().enumerate() {
            let label = format!("{} step {}", vector.name, index + 1);
            let event = match step.event.as_str() {
                "insert" => SyncEventKind::Insert,
                "update" => SyncEventKind::Update,
                "delete" => SyncEventKind::Delete,
                other => panic!("{label}: unknown event {other}"),
            };
            let values = step.value.as_ref().map(|note| SyncValueMap::from_typed(BTreeMap::from([
                ("id".to_string(), TypedValue::Uuid(id)),
                ("note".to_string(), TypedValue::Text(note.clone())),
            ])));
            sender.enqueue(SyncRecord::new(
                &fixture.table, event, id, values, HLC::new(step.hlc, 0, 1),
                fixture.schema_version, &fixture.kit_id,
            )).unwrap_or_else(|e| panic!("{label}: enqueue: {e}"));
            sender.push().unwrap_or_else(|e| panic!("{label}: push: {e}"));
            let receipt = receiver.pull().unwrap_or_else(|e| panic!("{label}: pull: {e}"));
            assert_eq!(receipt.pulled, step.expect.pulled, "{label}: pulled");
            assert_eq!(receipt.conflicts, step.expect.conflicts, "{label}: conflicts");
            let predicate = StoragePredicate::Eq(Column::new(&fixture.table, "id"), TypedValue::Uuid(id));
            let rows = receiver_storage.row_store()
                .query(&fixture.table, Some(&predicate), &[], None, None)
                .unwrap_or_else(|e| panic!("{label}: query: {e}"));
            match &step.expect.value {
                Some(expected) => {
                    assert_eq!(rows.len(), 1, "{label}: row exists");
                    assert_eq!(rows[0].get("note"), Some(&TypedValue::Text(expected.clone())), "{label}: note");
                }
                None => assert!(rows.is_empty(), "{label}: row absent, got {rows:?}"),
            }
        }
        sender.disable().expect("disable sender");
        receiver.disable().expect("disable receiver");
    }
}
