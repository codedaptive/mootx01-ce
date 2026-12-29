// codechi:test rit

#[cfg(feature = "migration-v1-13-to-v1-14")]
#[path = "open_historical_layout.rs"]
mod fixture;

use std::collections::BTreeMap;
use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use fact_extraction_kit::FactTemplateLibrary;
use genius_locus_kit::coordinator::{EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::{
    backfill_derivation_quality_ranks, converge_canonical_payloads, normalize_derivation_outcome_spellings,
    reproject_template_facts, MigrationChainExt,
};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use uuid::Uuid;

use crate::scratch::ScratchDir;
use crate::undeclared_table_refusal::UndeclaredTableRefusingStorage;

const NOW: i64 = 1_790_400_000_000;
const OWNER: &str = "reopen-post-prepare";

fn models() -> Vec<EmbeddingModelConfig> { vec![EmbeddingModelConfig::Deterministic] }

fn sqlite(path: &str) -> Arc<dyn Storage> {
    Arc::new(SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    )).expect("open SQLite estate"))
}

fn assert_nothing_refused(wrapper: &UndeclaredTableRefusingStorage) {
    assert!(wrapper.ledger.refused().is_empty(), "refused: {:?}", wrapper.ledger.refused());
}

#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn post_prepare_passes_on_a_reopened_current_estate_read_declared_tables() {
    let scratch = ScratchDir::new("reopen-post-prepare");
    let path = scratch.join("estate.sqlite").to_string_lossy().into_owned();
    {
        // The classifier's token is taken on the absent file, before the drawer store creates it.
        let new_database = genius_locus_kit::estate_database_classifier::sqlite_file(std::path::Path::new(&path))
            .expect("classify the estate path")
            .expect("an absent estate file is new");
        let store = SqliteDrawerStore::from_path(&path, NOW, None, 5.0).expect("SQLite drawer store");
        let storage = store.storage().expect("a SQLite drawer store exposes its storage");
        let mut coord = EstateCoordinator::new();
        let params = EstateProvisionParams {
            estate_name: "Reopen".to_string(), kind: EstateKind::Glk, zoom_window_low: 1, zoom_window_high: 10,
            framework_profile: "KnowledgeWork".to_string(), sync_mode: SyncMode::None,
            lifetime: EstateLifetime::Ephemeral,
        };
        let handle = coord
            .provision(new_database, Arc::new(store) as Arc<dyn DrawerStore>, storage, None, OwnerCredentials::new(OWNER), params, models())
            .expect("provision");
        coord.close(&handle).expect("close");
    }

    let wrapper = UndeclaredTableRefusingStorage::wrap(sqlite(&path));
    let storage: Arc<dyn Storage> = wrapper.clone();
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_dyn_storage(Arc::clone(&storage), NOW, None).expect("drawer store over the reopened storage"),
    );
    let mut coord = EstateCoordinator::new();
    let handle = coord.open_with_policy(store, OwnerCredentials::new(OWNER), 1, 10, false, false).expect("reopen");
    coord.upgrade_estate(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), NOW, models()).expect("prepare a current estate");
    backfill_derivation_quality_ranks(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).expect("quality rank backfill");
    normalize_derivation_outcome_spellings(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).expect("outcome spelling backfill");
    converge_canonical_payloads(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).expect("canonical payload convergence");
    let library = FactTemplateLibrary::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../FactExtractionKit/Tests/Conformance/template_projection_v2_templates"), "template-projection-v2".into())
        .expect("template library");
    reproject_template_facts(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &library).expect("template fact re-projection");
    assert_nothing_refused(&wrapper);
}

#[cfg(feature = "migration-v1-13-to-v1-14")]
mod coordination {
    use super::*;
    use genius_locus_kit::derivations::*;
    use genius_locus_kit::hydration::pre_p14_composite_schema;
    use genius_locus_kit_migrations::migrate_derivation_coordination;
    use persistence_kit::{Column, ColumnType, StoragePredicate, TypedValue};

    /// A real 1.13 layout (LocusKit v20 and the frozen 1.13 composite), with
    /// one fact bound to a staged result, written on its own instance.
    fn historical_1_13(path: &str) -> String {
        let storage = sqlite(path);
        let frozen = pre_p14_composite_schema();
        let mut locus = locus_kit::schema::schema();
        locus.version = 20;
        locus.migrations.clear();
        locus.tables = frozen.tables.iter().filter(|table| locus.tables.iter().any(|owned| owned.name == table.name)).cloned().collect();
        storage.open(&locus).unwrap();
        fixture::open_historical_layout(storage.as_ref(), &frozen);
        EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::V1_13, NOW).unwrap();
        let table = frozen.tables.iter().find(|t| t.name == "kg_facts").unwrap();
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
        for (key, value) in [("id", "bound"), ("subject", "kept"), ("predicate", "is"), ("object", "unchanged"),
                             ("sourceDrawerID", "source"), ("sourceDigest", "source-digest")] {
            values.insert(key.into(), TypedValue::Text(value.into()));
        }
        storage.row_store().insert("kg_facts", values).unwrap();
        let revision = SourceRevision::new("estate", "source", "source-digest", "content-kind:0");
        let work = WorkKey::new(revision.clone(), "facts", "recipe", "catalog", "policy");
        let result = DerivationResult::new(work.clone(), "device", "package", "provider", "quality", DerivationOutcome::CompleteEmpty,
            DerivationCoverage::new(vec!["shape".into()], BTreeMap::new(), vec![], true, None), vec![], 1).unwrap();
        DerivationStore::new(Arc::clone(&storage)).stage(&result).unwrap();
        storage.row_store().insert("fact_derivation_bindings", BTreeMap::from([
            ("id".into(), TypedValue::Text("bound".into())), ("result_id".into(), TypedValue::Text(result.result_id.clone())),
            ("work_key_digest".into(), TypedValue::Text(work.digest().unwrap())),
            ("source_revision_digest".into(), TypedValue::Text(revision.digest().unwrap())), ("content_kind".into(), TypedValue::Int(0)),
        ])).unwrap();
        result.result_id
    }

    #[test]
    fn the_coordination_capsule_on_a_reopened_1_13_estate_reads_declared_tables() {
        let scratch = ScratchDir::new("reopen-1-13");
        let path = scratch.join("estate.sqlite").to_string_lossy().into_owned();
        let result_id = historical_1_13(&path);

        let wrapper = UndeclaredTableRefusingStorage::wrap_with_ladder(sqlite(&path), vec![
            locus_kit::schema::schema(),
            genius_locus_kit::preferred_worker::PreferredWorkerStore::schema_declaration(),
        ]);
        let storage: Arc<dyn Storage> = wrapper.clone();
        migrate_derivation_coordination(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).expect("1.13 -> 1.14 on a reopened estate");
        assert_nothing_refused(&wrapper);
        assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present(), Ok(Some(EstateFormatVersion::V1_14)));
        assert_eq!(storage.current_schema_version_for(locus_kit::schema::KIT_ID).unwrap(), 21);
        let fact = storage.row_store().query("kg_facts",
            Some(&StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text("bound".into()))), &[], Some(1), None)
            .unwrap().remove(0);
        assert_eq!(fact.get("derivation_result_id"), Some(&TypedValue::Text(result_id)));
    }
}
