// codechi:test rit
use super::*;
use crate::grants::{GrantStore, GrantStoreError};
use crate::matrix::{MatrixRecordError, MatrixRecordStore};
use persistence_kit::{inmemory::InMemoryStorage, Storage, StorageError};
use std::sync::Arc;

const COMPONENT_KIT_IDS: [&str; 18] = [
    "LocusKit", "SynapseKit", "SynapseKitClaims", "CorpusKitIndexState", "CorpusKitProviderCoverage",
    "CorpusKitProviderConfiguration", "InvertedIndexStore", "CorpusKitBasis", "CorpusKitCounts",
    "CorpusKitAttached", "GLKEstateFormat",
    "GeniusLocusKit.grants", "GeniusLocusKitMatrixRecords", "GeniusLocusKitDerivations",
    "LocusKitFactDerivations", "CorpusKitWingLexicon", "LocusKitCanonicalFactValues",
    "GeniusLocusKitPreferredWorker",
];

#[test]
fn fresh_estate_opens_at_composite_version() {
    let storage = InMemoryStorage::with_estate(uuid::Uuid::nil());
    for _ in 0..2 {
        open_estate_layout(&storage).unwrap();
        for kit_id in COMPONENT_KIT_IDS {
            assert!(storage.current_schema_version_for(kit_id).unwrap() > 0, "{kit_id}");
        }
        assert_eq!(storage.current_schema_version_for("GeniusLocusKit").unwrap(), composite_schema().version);
        assert_eq!(storage.row_store().count("grants", None).unwrap(), 0);
    }
}

#[test]
fn current_composite_refuses_a_missing_component_and_creates_none() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::nil()));
    storage.open(&composite_schema()).unwrap();
    let locus = locus_kit::schema::SCHEMA_VERSION;
    let missing = |kit_id: &str, declared_version| Err(MatrixRecordError::Storage(StorageError::FrozenSchemaRequiresMigration {
        kit_id: kit_id.into(), stored_version: 0, declared_version,
    }));
    for (name, opened, expected) in [
        ("estate layout", open_estate_layout(storage.as_ref()).map_err(MatrixRecordError::Storage), missing("LocusKit", locus)),
        ("frozen estate layout", open_frozen_estate_layout(storage.as_ref()).map_err(MatrixRecordError::Storage), missing("LocusKit", locus)),
        ("matrix records", MatrixRecordStore::new(Arc::clone(&storage)).attach(),
            missing("GeniusLocusKitMatrixRecords", 2)),
    ] {
        assert_eq!(opened, expected, "{name}");
    }
    assert_eq!(GrantStore::existing(Arc::clone(&storage)).map(|_| ()), Err(GrantStoreError::StorageFailure(format!(
        "GeniusLocusKit.grants schema 0 requires migration to {}; run mootx01 upgrade with the estate stopped", locus + 1))));
    for kit_id in COMPONENT_KIT_IDS {
        assert_eq!(storage.current_schema_version_for(kit_id).unwrap(), 0, "{kit_id}");
    }
    for table in ["drawers", "grants", "matrix_cells"] {
        assert!(!storage.table_exists(table).unwrap(), "{table}");
    }
}

#[test]
fn upgrade_store_entries_create_and_runtime_entries_refuse_only_under_the_current_composite() {
    fn runtime(storage: &Arc<dyn Storage>) -> [bool; 2] {
        [GrantStore::existing(Arc::clone(storage)).is_ok(), MatrixRecordStore::new(Arc::clone(storage)).attach().is_ok()]
    }
    fn upgrade(storage: &Arc<dyn Storage>) -> [bool; 2] {
        [GrantStore::new(Arc::clone(storage)).is_ok(), MatrixRecordStore::new(Arc::clone(storage)).prepare().is_ok()]
    }
    let current = composite_schema().version;
    let rows: [(&str, fn(&Arc<dyn Storage>) -> [bool; 2], Option<i32>, bool); 4] = [
        ("runtime without a composite", runtime, None, true),
        ("runtime under an older composite", runtime, Some(47), true),
        ("runtime under the current composite", runtime, Some(current), false),
        ("upgrade under the current composite", upgrade, Some(current), true),
    ];
    for (name, open, composite, creates) in rows {
        let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::nil()));
        if let Some(version) = composite {
            storage.open(&persistence_kit::schema::SchemaDeclaration::new("GeniusLocusKit", version, vec![])).unwrap();
        }
        assert_eq!(open(&storage), [creates; 2], "{name}");
        for table in ["grants", "matrix_cells"] {
            assert_eq!(storage.table_exists(table).unwrap(), creates, "{name}: {table}");
        }
    }
}

#[test]
fn pre_p11_p06_p03_hold_across_locus_hops_after_v20() {
    let locus = locus_kit::schema::SCHEMA_VERSION;
    let composite = composite_schema().version;
    let canonical = locus_kit::fact_enumeration::FactCanonicalValueStore::schema_declaration().version;
    let wing = corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration().version;
    let bindings = locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration().version;
    let derivations = crate::derivations::DerivationStore::schema_declaration().version;
    let workers = crate::preferred_worker::PreferredWorkerStore::schema_declaration().version;
    let pre_p14 = pre_p14_composite_schema().version;
    let pre_p11 = pre_p11_composite_schema().version;
    let pre_p06 = pre_p06_composite_schema().version;
    let pre_p03 = pre_p03_composite_schema().version;

    assert_eq!(pre_p14 - pre_p11, canonical);
    assert_eq!(pre_p11 - pre_p06, wing);
    assert_eq!(pre_p06 - pre_p03, 1 + bindings);
    assert_eq!(pre_p11, composite - (locus - 20) - (corpus_kit::attached_declaration().version - 15)
        - (derivations - 1) - workers - canonical);
}

#[test]
fn composite_version_equals_component_sum() {
    let lk = locus_kit::schema::SCHEMA_VERSION;
    let vk = synapsekit::VectorStore::schema_declaration().version;
    let claims = synapsekit::VectorRepresentationClaims::schema_declaration().version;
    let ck = corpus_kit::attached_declaration().version;
    let mx = MatrixRecordStore::schema_declaration().version;
    let s = replication_schema();
    let format = crate::estate_format::EstateFormatStore::schema_declaration().version;
    assert_eq!(s.version, lk + vk + claims + ck + format + 1 + mx
        + crate::derivations::DerivationStore::schema_declaration().version
        + locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration().version
        + corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration().version
        + locus_kit::fact_enumeration::FactCanonicalValueStore::schema_declaration().version
        + crate::preferred_worker::PreferredWorkerStore::schema_declaration().version);
    assert!(s.tables.iter().any(|t| t.name == "grants"));
    assert!(s.tables.iter().any(|t| t.name == "matrix_cells"));
    assert!(s.tables.iter().any(|t| t.name == "glk_estate_format"));
    assert_eq!(s.kit_id, "GeniusLocusKit");
}

#[test]
fn historical_thresholds_hold_at_shipped_values() {
    assert_eq!(pre_quality_rank_composite_schema().version, 54, "1.15");
    assert_eq!(pre_template_mask_composite_schema().version, 53, "1.14");
    assert_eq!(pre_p14_composite_schema().version, 51, "1.13");
    assert_eq!(pre_p11_composite_schema().version, 50, "1.12");
    assert_eq!(pre_p06_composite_schema().version, 49, "1.11");
    assert_eq!(pre_p03_composite_schema().version, 47, "1.10");
}

#[test]
fn frozen_selection_picks_each_layout() {
    use persistence_kit::layout_signature::layout_signature_text;
    let has = |schema: &persistence_kit::schema::SchemaDeclaration, table: &str, column: &str| schema.tables.iter()
        .any(|t| t.name == table && t.columns.iter().any(|c| c.name == column));
    let rows = [("pre_p03", pre_p03_composite_schema()), ("pre_p06", pre_p06_composite_schema()),
        ("pre_p11", pre_p11_composite_schema()), ("pre_p14", pre_p14_composite_schema()),
        ("pre_template_mask", pre_template_mask_composite_schema()),
        ("pre_quality_rank", pre_quality_rank_composite_schema())];
    for (name, row) in &rows {
        let picked = frozen_composite_schema(row.version).expect(name);
        assert_eq!(picked.version, row.version, "{name}");
        assert_eq!(layout_signature_text(&picked), layout_signature_text(row), "{name}");
    }
    for version in [composite_schema().version, composite_schema().version + 1] {
        assert!(frozen_composite_schema(version).is_none(), "{version}");
    }
    let picked_1_15 = frozen_composite_schema(rows[5].1.version).unwrap();
    assert!(has(&picked_1_15, "kg_facts", "template_bitmap"), "pre_quality_rank: kg_facts.template_bitmap");
    assert!(!has(&picked_1_15, "derivation_results", "quality_rank"), "pre_quality_rank: derivation_results.quality_rank");
    let picked_1_14 = frozen_composite_schema(rows[4].1.version).unwrap();
    assert!(!has(&picked_1_14, "kg_facts", "template_bitmap"), "pre_template_mask: kg_facts.template_bitmap");
    let picked_1_13 = frozen_composite_schema(rows[3].1.version).unwrap();
    assert!(!has(&picked_1_13, "kg_facts", "derivation_result_id"), "pre_p14: kg_facts.derivation_result_id");
    assert!(!picked_1_13.tables.iter().any(|t| ["model_provider_registrations", "derivation_work_claims"].contains(&t.name.as_str())),
        "pre_p14: preferred-worker tables");
}
