// codechi:test rit
//! Template-fact re-projection (CONTRACT C15, contract 2.0.0 C1b) over a
//! fixture estate. Every fact is stored as `other_fact` / shape `other`: four
//! v3 payloads the pass converts to v4 fields and re-projects (two generic
//! templates, a work template that gains a named predicate and shape, and
//! purchase, which gains its fixed action and keeps its price as an extra), one
//! v4 payload already carrying its projection, and the facts the pass must
//! leave alone. Twin of Swift `TemplateFactReprojectionTests`.
use std::{collections::BTreeMap, sync::Arc};
use fact_extraction_kit::{FactSearchProjection, FactShapeCatalog, FactTemplateLibrary};
use genius_locus_kit::hydration::{open_estate_layout, replication_schema};
use genius_locus_kit_migrations::{reproject_template_facts, TemplateFactReprojectionReport};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use locus_kit::fact_query::KGFactCanonicalValue;
use locus_kit::adjectives::State;
use locus_kit::kg_fact::KGFact;
use persistence_kit::{BackendConfiguration, Column, ColumnType, EstateConfiguration, SqliteStorage, Storage, StoragePredicate, TypedValue};

const NOW: i64 = 1_790_200_000_000;
/// Every seeded fact's operational bitmap: a confidence band, bit 14
/// (`FACT_VECTORS_INDEXED_FLAG`, its span vectors exist) and bit 15
/// (`is_provisional`). A rewritten triple clears bit 14 only; a fact left alone
/// keeps all three.
const SEEDED_OPERATIONAL: i64 = (4 << 10) | KGFact::FACT_VECTORS_INDEXED_FLAG | KGFact::PROVISIONAL_MASK;

// Per-test scratch directories removed on drop, pass or panic.
use crate::scratch;

/// A SQLite path in its own scratch directory; the directory, with the file's
/// `-wal` / `-shm` and every sibling the estate writes beside it, goes when
/// the value drops.
/// The last field is the guard: held for its drop, never read.
struct TempDb(std::path::PathBuf, #[allow(dead_code)] scratch::ScratchDir);
impl TempDb {
    fn new() -> Self { let dir = scratch::ScratchDir::new("template-fact-reprojection"); Self(dir.join("estate.sqlite"), dir) }
    fn path(&self) -> String { self.0.to_string_lossy().into_owned() }
}

/// The 40 templates-v4 templates shared with FactExtractionKit's conformance vector.
fn library() -> FactTemplateLibrary {
    FactTemplateLibrary::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../FactExtractionKit/Tests/Conformance/template_projection_v2_templates"), "template-projection-v2".into()).unwrap()
}

struct Stored {
    id: &'static str, template: &'static str, fields: Vec<(&'static str, &'static str)>,
    subject: &'static str, object: &'static str,
    /// The fact's derivation result; "accepted" has an acceptance row, "pending" has none.
    result: &'static str,
    /// False for a canonical row whose `kg_facts` row is gone.
    has_fact_row: bool,
}
fn stored() -> Vec<Stored> {
    let fact = |id, template, fields, subject, object| Stored { id, template, fields, subject, object, result: "accepted", has_fact_row: true };
    vec![
        fact("fact-decision", "decision", vec![("topic", "the release"), ("decider", "Bob"), ("decision", "ship on Friday")], "the release", "Bob"),
        fact("fact-metric", "metric", vec![("subject", "the build"), ("measure", "duration"), ("value", "12 minutes")], "the build", "duration"),
        fact("fact-project", "project_status", vec![("project", "the parser"), ("status", "in review")], "", "the parser"),
        fact("fact-purchase", "purchase", vec![("buyer", "I"), ("item", "a bike"), ("price", "$300"), ("seller", ""),
            ("date_as_written", ""), ("recipient", "")], "I", "$300"),
        // A v4 payload whose stored triple is stale: re-projected, not converted.
        fact("fact-reproject", "age", vec![("subject", "Ann"), ("value", "34"), ("qualifier", "")], "Ann", "stale"),
        fact("fact-assistant", "assistant_info", vec![("object", "Email"), ("action", "Email suits detailed conversations.")],
            "Email", "Email suits detailed conversations."),
        fact("fact-retired", "retired_template", vec![("subject", "Ann"), ("value", "x")], "Ann", "x"),
        fact("fact-unprojectable", "issue", vec![("cue", "a cue")], "", "a cue"),
        Stored { has_fact_row: false, ..fact("fact-orphan", "decision", vec![("topic", "t"), ("decision", "d")], "t", "d") },
        Stored { result: "pending", ..fact("fact-pending", "decision",
            vec![("topic", "the launch"), ("decider", "Ann"), ("decision", "wait")], "the launch", "Ann") },
    ]
}

fn seed(storage: &Arc<dyn Storage>) {
    open_estate_layout(storage.as_ref()).unwrap();
    let composite = replication_schema();
    storage.row_store().insert("derivation_acceptance", BTreeMap::from([
        ("id".to_string(), TypedValue::Text("acceptance-1".into())), ("work_key_digest".into(), TypedValue::Text("work-1".into())),
        ("result_id".into(), TypedValue::Text("accepted".into())), ("result_digest".into(), TypedValue::Text("digest-1".into())),
        ("source_revision_digest".into(), TypedValue::Text("revision-1".into())), ("quality_rank".into(), TypedValue::Int(1)),
        ("outcome".into(), TypedValue::Text("completeWithResults".into()))])).unwrap();
    let table = composite.tables.iter().find(|t| t.name == "kg_facts").unwrap();
    for fact in stored() {
        if fact.has_fact_row {
            let mut values = BTreeMap::new();
            for column in &table.columns {
                let value = if column.nullable { TypedValue::Null } else if let Some(v) = &column.default_value { v.clone() } else {
                    match column.column_type {
                        ColumnType::Text => TypedValue::Text(String::new()),
                        ColumnType::Int => TypedValue::Int(0),
                        ColumnType::Bitmap => TypedValue::Bitmap(0),
                        ColumnType::Timestamp => TypedValue::Timestamp(NOW),
                        ColumnType::Float => TypedValue::Float(0.0),
                        other => panic!("unexpected required fact column {other:?}"),
                    }
                };
                values.insert(column.name.clone(), value);
            }
            let mut quote: Vec<&str> = fact.fields.iter().map(|(_, v)| *v).collect();
            quote.sort();
            for (key, value) in [("id", fact.id.to_string()), ("subject", fact.subject.into()), ("predicate", "other_fact".into()),
                ("object", fact.object.into()), ("evidenceQuote", quote.join(" ")),
                ("searchProjection", FactSearchProjection::build(fact.subject, "other_fact", fact.object, &[])),
                ("searchProjectionVersion", FactSearchProjection::VERSION.into()), ("derivation_result_id", fact.result.into())] {
                values.insert(key.into(), TypedValue::Text(value));
            }
            values.insert("operationalBitmap".into(), TypedValue::Bitmap(SEEDED_OPERATIONAL));
            storage.row_store().insert("kg_facts", values).unwrap();
        }
        let payload = serde_json::from_value(serde_json::json!({
            "template": fact.template, "parent": "P",
            "fields": fact.fields.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<BTreeMap<_, _>>(),
            "speaker": "user", "sourceRowID": "source#0", "libraryDigest": "switch-era", "bit": 20
        })).unwrap();
        FactCanonicalValueStore::insert(storage.row_store().as_ref(), fact.id, &KGFactCanonicalValue {
            template_payload: Some(payload), source_attribution_proof: None,
            catalog_id: FactShapeCatalog::CATALOG_ID.into(), catalog_digest: FactShapeCatalog::DIGEST.into(),
            shape_id: "other".into(), predicate_id: "other_fact".into(), value_type: "text".into(),
            normalized_value: fact.object.into(), temporal_precision: None, assertion_kind: locus_kit::kg_fact_operational::KGAssertionKind::Asserted,
            polarity: "positive".into(), modality: "factual".into(), attribution: Some("user".into()), payload_version: 3,
        }).unwrap();
    }
}

type Snapshot = BTreeMap<String, (Option<BTreeMap<String, TypedValue>>, KGFactCanonicalValue)>;

fn read(storage: &dyn Storage) -> Snapshot {
    let ids: Vec<String> = stored().iter().map(|s| s.id.to_string()).collect();
    let values = FactCanonicalValueStore::values(storage.row_store().as_ref(), &ids).unwrap();
    ids.iter().map(|id| {
        let row = storage.row_store().query("kg_facts", Some(&StoragePredicate::Eq(Column::new("kg_facts", "id"),
            TypedValue::Text(id.clone()))), &[], Some(1), None).unwrap().into_iter().next().map(|r| r.values);
        (id.clone(), (row, values[id].clone()))
    }).collect()
}

fn expected_first() -> TemplateFactReprojectionReport {
    TemplateFactReprojectionReport { examined: 10, rewritten: 5, converted: 4, unchanged: 1, missing_template: 1,
        unprojectable: 1, missing_fact: 1, awaiting_acceptance: 1 }
}

fn assert_corrected(after: &Snapshot, before: &Snapshot) {
    // (id, subject, predicate, object, converted v4 fields: the model lab's
    // reference implementation `shared/common/shapes.py` `to_v4` of the stored v3 payload; `None` for a payload only re-projected, which
    // keeps its fields).
    let corrected: [(&str, &str, &str, &str, Option<&[(&str, &str)]>); 5] = [
        ("fact-decision", "Bob", "other_fact", "ship on Friday",
            Some(&[("actor", "Bob"), ("action", "ship on Friday"), ("object", "the release")])),
        ("fact-metric", "the build", "other_fact", "12 minutes",
            Some(&[("subject", "the build"), ("value", "12 minutes"), ("qualifier", "duration")])),
        ("fact-project", "the parser", "working_on", "in review", Some(&[("object", "the parser"), ("action", "in review")])),
        ("fact-purchase", "I", "purchased", "a bike",
            Some(&[("actor", "I"), ("action", "bought"), ("object", "a bike"), ("price", "$300")])),
        ("fact-reproject", "Ann", "other_fact", "34", None),
    ];
    for (id, subject, predicate, object, fields) in corrected {
        let shape = FactShapeCatalog::shape_for_predicate(predicate).unwrap().id;
        let (row, value) = &after[id];
        let row = row.as_ref().unwrap();
        assert_eq!(row["subject"], TypedValue::Text(subject.into()), "{id}");
        assert_eq!(row["predicate"], TypedValue::Text(predicate.into()), "{id}");
        assert_eq!(row["object"], TypedValue::Text(object.into()), "{id}");
        assert_eq!(row["searchProjection"], TypedValue::Text(FactSearchProjection::build(subject, predicate, object, &[])), "{id}");
        assert_eq!(row["searchProjectionVersion"], TypedValue::Text(FactSearchProjection::VERSION.into()), "{id}");
        // The triple changed, so its span vectors are stale: bit 14 is cleared, every other bit kept.
        assert_eq!(row["operationalBitmap"], TypedValue::Bitmap(SEEDED_OPERATIONAL & !KGFact::FACT_VECTORS_INDEXED_FLAG), "{id}");
        assert_eq!((value.normalized_value.as_str(), value.predicate_id.as_str(), value.shape_id.as_str()), (object, predicate, shape), "{id}");
        // A converted payload holds v4 fields and the installed library's
        // digest; a payload only re-projected keeps its fields and its digest.
        // Other keys, the id and everything else are kept.
        let old = before[id].0.as_ref().unwrap();
        let mut payload = serde_json::to_value(&value.template_payload).unwrap();
        let mut old_payload = serde_json::to_value(&before[id].1.template_payload).unwrap();
        match fields {
            Some(fields) => {
                let fields: BTreeMap<String, String> = fields.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
                assert_eq!(payload["fields"], serde_json::to_value(&fields).unwrap(), "{id}");
                assert_eq!(old_payload["libraryDigest"], "switch-era", "{id}");
                assert_eq!(payload["libraryDigest"], "template-projection-v2", "{id}");
                for key in ["fields", "libraryDigest"] {
                    payload.as_object_mut().unwrap().remove(key);
                    old_payload.as_object_mut().unwrap().remove(key);
                }
            }
            None => {}
        }
        assert_eq!(payload, old_payload, "{id}");
        assert_eq!(row["evidenceQuote"], old["evidenceQuote"], "{id}");
        assert_eq!(row["derivation_result_id"], old["derivation_result_id"], "{id}");
    }
    for id in ["fact-assistant", "fact-retired", "fact-unprojectable", "fact-orphan", "fact-pending"] {
        assert_eq!(after[id].0, before[id].0, "{id}");
        assert_eq!(after[id].1, before[id].1, "{id}");
    }
}

#[test]
fn corrected_triples_every_left_alone_case_counted_and_a_second_run_changes_nothing() {
    let db = TempDb::new();
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.path(), busy_timeout_secs: 5.0 })).unwrap());
    seed(&storage);
    let library = library();
    let before = read(storage.as_ref());

    assert_eq!(reproject_template_facts(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &library).unwrap(), expected_first());
    let after = read(storage.as_ref());
    assert_corrected(&after, &before);

    let second = reproject_template_facts(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &library).unwrap();
    assert_eq!(second, TemplateFactReprojectionReport { rewritten: 0, converted: 0, unchanged: 6, ..expected_first() });
    assert_eq!(read(storage.as_ref()), after);
}

/// Re-projection reads payloads through the shared decoder and
/// identity check, as readers do, so a canonical row whose columns disagree
/// with its payload (which readers skip and the canonical payload convergence
/// leaves alone) is not rewritten here either. Swift twin:
/// `TemplateFactReprojectionTests.mismatchedIdentityColumnsAreLeftAlone`.
#[test]
fn a_canonical_row_whose_identity_columns_disagree_is_left_alone() {
    let db = TempDb::new();
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.path(), busy_timeout_secs: 5.0 })).unwrap());
    seed(&storage);
    let canonical_id = StoragePredicate::Eq(Column::new("kg_fact_canonical_values", "fact_id"), TypedValue::Text("fact-reproject".into()));
    storage.row_store().update("kg_fact_canonical_values",
        BTreeMap::from([("normalized_value".to_string(), TypedValue::Text("something else".into()))]), &canonical_id).unwrap();
    let fact_id = StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text("fact-reproject".into()));
    let rows = || (storage.row_store().query("kg_facts", Some(&fact_id), &[], Some(1), None).unwrap().remove(0).values,
        storage.row_store().query("kg_fact_canonical_values", Some(&canonical_id), &[], Some(1), None).unwrap().remove(0).values);
    let before = rows();
    let first = expected_first();
    assert_eq!(reproject_template_facts(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &library()).unwrap(),
        TemplateFactReprojectionReport { examined: first.examined - 1, rewritten: first.rewritten - 1, ..first });
    assert_eq!(rows(), before);
}

#[test]
fn a_rewrite_that_leaves_the_triple_unchanged_keeps_operational_bit_14() {
    let db = TempDb::new();
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.path(), busy_timeout_secs: 5.0 })).unwrap());
    seed(&storage);
    // fact-assistant already carries its projection; a stale search projection
    // is the only thing the pass rewrites on it.
    let id = StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text("fact-assistant".into()));
    storage.row_store().update("kg_facts", BTreeMap::from([("searchProjection".to_string(), TypedValue::Text("stale".into()))]), &id).unwrap();
    let first = expected_first();
    assert_eq!(reproject_template_facts(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &library()).unwrap(),
        TemplateFactReprojectionReport { rewritten: first.rewritten + 1, unchanged: first.unchanged - 1, ..first });
    let row = storage.row_store().query("kg_facts", Some(&id), &[], Some(1), None).unwrap().into_iter().next().unwrap();
    assert_ne!(row.get("searchProjection"), Some(&TypedValue::Text("stale".into())));
    assert_eq!(row.get("operationalBitmap"), Some(&TypedValue::Bitmap(SEEDED_OPERATIONAL)));
}

#[test]
fn a_retired_facts_rewritten_triple_keeps_operational_bit_14_for_the_sweep() {
    let db = TempDb::new();
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.path(), busy_timeout_secs: 5.0 })).unwrap());
    seed(&storage);
    // fact-decision is re-projected to a new triple; withdrawn, its set bit 14
    // means vector rows still await deletion, so the rewrite must keep it.
    let id = StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text("fact-decision".into()));
    storage.row_store().update("kg_facts", BTreeMap::from([("adjectiveBitmap".to_string(),
        TypedValue::Bitmap(State::Withdrawn.raw_value()))]), &id).unwrap();
    assert_eq!(reproject_template_facts(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &library()).unwrap(), expected_first());
    let row = storage.row_store().query("kg_facts", Some(&id), &[], Some(1), None).unwrap().into_iter().next().unwrap();
    assert_eq!(row.get("subject"), Some(&TypedValue::Text("Bob".into())));
    assert_eq!(row.get("operationalBitmap"), Some(&TypedValue::Bitmap(SEEDED_OPERATIONAL)));
}

/// The path `mootx01 upgrade` takes: the estate opened through its drawer
/// store, re-projected on that store's storage, closed; the rewritten triple
/// is what a fresh open reads.
#[test]
fn through_the_drawer_store_storage_the_upgrade_opens_surviving_reopen() {
    let db = TempDb::new();
    let before = {
        let store = SqliteDrawerStore::from_path(&db.path(), NOW, None, 5.0).unwrap();
        let storage = store.storage().unwrap();
        seed(&storage);
        read(storage.as_ref())
    };
    {
        let store = SqliteDrawerStore::from_path(&db.path(), NOW, None, 5.0).unwrap();
        assert_eq!(reproject_template_facts(store.storage().unwrap(), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &library()).unwrap(), expected_first());
    }
    let store = SqliteDrawerStore::from_path(&db.path(), NOW, None, 5.0).unwrap();
    assert_corrected(&read(store.storage().unwrap().as_ref()), &before);
}
