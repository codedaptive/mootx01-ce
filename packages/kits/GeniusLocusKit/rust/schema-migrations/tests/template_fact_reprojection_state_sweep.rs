// codechi:test rit
//! Template-fact re-projection liveness sweep (spotlight-parse-defects-2, Rust
//! port). When the pass rewrites a fact's triple, it clears the fact's span-vector
//! bit (`FACT_VECTORS_INDEXED_FLAG`, bit 14) only while the fact's row state is
//! live. The contract reads liveness through LocusKit's typed state decode, so the
//! live set is Cluster A = {0, 1, 2, 3}. Every raw 0..64 is seeded on one stale
//! decision fact, the pass runs once over all of them, and the set whose bit 14
//! was cleared is asserted against the contract exactly.
//!
//! Fixture shape follows `template_fact_reprojection_tests.rs`: one accepted
//! derivation result, one v3 `decision` payload whose stored triple is stale.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use fact_extraction_kit::{FactSearchProjection, FactShapeCatalog, FactTemplateLibrary};
use genius_locus_kit::hydration::{open_estate_layout, replication_schema};
use genius_locus_kit_migrations::reproject_template_facts;
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use locus_kit::fact_query::KGFactCanonicalValue;
use locus_kit::kg_fact::KGFact;
use persistence_kit::{BackendConfiguration, Column, ColumnType, EstateConfiguration, SqliteStorage, Storage, StoragePredicate, TypedValue};

const NOW: i64 = 1_790_200_000_000;

/// Seeded operational bitmap: a confidence band, bit 14 (`KGFact::FACT_VECTORS_INDEXED_FLAG`)
/// and bit 15 (`is_provisional`). A rewritten triple clears bit 14 only.
const SEEDED_OPERATIONAL: i64 = (4 << 10) | KGFact::FACT_VECTORS_INDEXED_FLAG | KGFact::PROVISIONAL_MASK;

// Per-test scratch directories removed on drop, pass or panic.
use crate::scratch;

/// A SQLite path in its own scratch directory; the directory goes when the value drops.
/// The last field is the guard: held for its drop, never read.
struct TempDb(std::path::PathBuf, #[allow(dead_code)] scratch::ScratchDir);
impl TempDb {
    fn new() -> Self {
        let dir = scratch::ScratchDir::new("template-fact-reprojection-state-sweep");
        Self(dir.join("estate.sqlite"), dir)
    }
    fn path(&self) -> String {
        self.0.to_string_lossy().into_owned()
    }
}

/// The 40 templates-v4 templates shared with FactExtractionKit's conformance vector.
fn library() -> FactTemplateLibrary {
    FactTemplateLibrary::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../FactExtractionKit/Tests/Conformance/template_projection_v2_templates"), "template-projection-v2".into()).unwrap()
}

/// Every state raw in 0..64.
fn raws() -> std::ops::Range<i64> {
    0..64
}

/// Contract Cluster A: the declared live raws.
fn cluster_a() -> BTreeSet<i64> {
    BTreeSet::from([0, 1, 2, 3])
}

fn fact_id(raw: i64) -> String {
    format!("fact-raw-{raw}")
}

/// Seeds one decision fact per raw, written directly as stored rows. Each fact
/// carries its raw in the adjective bitmap's low six bits and an accepted
/// derivation result, and its stored triple is stale, so the pass examines it and
/// rewrites its triple for every raw.
fn seed(storage: &Arc<dyn Storage>) {
    open_estate_layout(storage.as_ref()).unwrap();
    let composite = replication_schema();
    storage.row_store().insert("derivation_acceptance", BTreeMap::from([
        ("id".to_string(), TypedValue::Text("acceptance-1".into())), ("work_key_digest".into(), TypedValue::Text("work-1".into())),
        ("result_id".into(), TypedValue::Text("accepted".into())), ("result_digest".into(), TypedValue::Text("digest-1".into())),
        ("source_revision_digest".into(), TypedValue::Text("revision-1".into())), ("quality_rank".into(), TypedValue::Int(1)),
        ("outcome".into(), TypedValue::Text("completeWithResults".into()))])).unwrap();
    let table = composite.tables.iter().find(|t| t.name == "kg_facts").unwrap();
    // The decision fixture of `template_fact_reprojection_tests.rs`, repeated per raw.
    let fields = [("topic", "the release"), ("decider", "Bob"), ("decision", "ship on Friday")];
    let subject = "the release";
    let object = "Bob";
    let mut quote: Vec<&str> = fields.iter().map(|(_, v)| *v).collect();
    quote.sort();
    for raw in raws() {
        let id = fact_id(raw);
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
        for (key, value) in [("id", id.clone()), ("subject", subject.into()), ("predicate", "other_fact".into()),
            ("object", object.into()), ("evidenceQuote", quote.join(" ")),
            ("searchProjection", FactSearchProjection::build(subject, "other_fact", object, &[])),
            ("searchProjectionVersion", FactSearchProjection::VERSION.into()), ("derivation_result_id", "accepted".into())] {
            values.insert(key.into(), TypedValue::Text(value));
        }
        values.insert("operationalBitmap".into(), TypedValue::Bitmap(SEEDED_OPERATIONAL));
        // The state raw under test: the low six bits of the adjective bitmap.
        values.insert("adjectiveBitmap".into(), TypedValue::Bitmap(raw));
        storage.row_store().insert("kg_facts", values).unwrap();
        let payload = serde_json::from_value(serde_json::json!({
            "template": "decision", "parent": "P",
            "fields": fields.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<BTreeMap<_, _>>(),
            "speaker": "user", "sourceRowID": "source#0", "libraryDigest": "switch-era", "bit": 20
        })).unwrap();
        FactCanonicalValueStore::insert(storage.row_store().as_ref(), &id, &KGFactCanonicalValue {
            template_payload: Some(payload), source_attribution_proof: None,
            catalog_id: FactShapeCatalog::CATALOG_ID.into(), catalog_digest: FactShapeCatalog::DIGEST.into(),
            shape_id: "other".into(), predicate_id: "other_fact".into(), value_type: "text".into(),
            normalized_value: object.into(), temporal_precision: None, assertion_kind: locus_kit::kg_fact_operational::KGAssertionKind::Asserted,
            polarity: "positive".into(), modality: "factual".into(), attribution: Some("user".into()), payload_version: 3,
        }).unwrap();
    }
}

/// The operational bitmap of one seeded fact, read back from storage.
fn operational_bitmap(storage: &dyn Storage, id: &str) -> i64 {
    let row = storage.row_store()
        .query("kg_facts", Some(&StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(id.into()))), &[], Some(1), None)
        .unwrap()
        .remove(0)
        .values;
    match row.get("operationalBitmap") {
        Some(TypedValue::Bitmap(value)) | Some(TypedValue::Int(value)) => *value,
        other => panic!("{id}: operationalBitmap is not an integer: {other:?}"),
    }
}

/// Re-projection clears bit 14 on a rewritten fact only for raws in Cluster A.
/// Other raws keep bit 14: their span vectors await deletion by the retired-fact
/// sweep and clearing the bit would orphan them.
#[test]
fn g5_span_vector_bit_is_cleared_exactly_for_cluster_a_facts() {
    let db = TempDb::new();
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.path(), busy_timeout_secs: 5.0 })).unwrap());
    seed(&storage);

    let report = reproject_template_facts(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &library()).unwrap();
    // Control: every seeded fact is examined and its stale triple rewritten, so a
    // kept bit 14 can only mean the pass left a rewritten fact's bit alone.
    assert_eq!(
        (report.examined, report.rewritten),
        (64, 64),
        "control: every seeded fact must be examined and rewritten; got {report:?}"
    );

    let cleared: BTreeSet<i64> = raws()
        .filter(|&raw| operational_bitmap(storage.as_ref(), &fact_id(raw)) & KGFact::FACT_VECTORS_INDEXED_FLAG == 0)
        .collect();
    let expected = cluster_a();
    let extra: Vec<i64> = cleared.difference(&expected).copied().collect();
    let missing: Vec<i64> = expected.difference(&cleared).copied().collect();
    assert_eq!(
        cleared, expected,
        "G5 template reprojection: bit 14 cleared for raws outside the contract. \
         Cleared but not in contract: {extra:?}. In contract but not cleared: {missing:?}."
    );
}
