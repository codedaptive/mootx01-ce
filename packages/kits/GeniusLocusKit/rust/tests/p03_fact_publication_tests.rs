// codechi:test rit
use std::collections::BTreeMap;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::fact_derivation_binding::{FactDerivationBindingStore, FactDerivationPublicationContext, FactDerivationPublicationDecision};
use locus_kit::fact_extractor_model_store::{FactExtractorModelRow, FactExtractorModelStore};
use locus_kit::kg_fact::KGFact;
use genius_locus_kit::derivations::{DerivationIdentity, DerivationStore};
use persistence_kit::{Column, RowStore, StoragePredicate};
use persistence_kit::types::TypedValue;

const NOW: i64 = 1_700_000_000_000;
const DRAWER_ID: &str = "11111111-1111-4111-8111-111111111111";
const PARENT_ID: &str = "00000000-0000-4000-8000-000000000001";
const CONTENT: &str = "Jack's birthday is June 20th.";
const RECIPE: &str = "p03-tiny-test-recipe";

/// A SQLite path in its own scratch directory, removed with the file's
/// WAL/SHM sidecars when the value drops.
/// The last field is the guard: held for its drop, never read.
struct TempDb(String, #[allow(dead_code)] crate::scratch::ScratchDir);
impl TempDb {
    fn new() -> Self {
        let scratch = crate::scratch::ScratchDir::new("p03-fact-publication");
        Self(scratch.file("estate.db"), scratch)
    }
}

fn model_row() -> FactExtractorModelRow {
    FactExtractorModelRow::new(
        RECIPE.into(), "p03-test-provider".into(), "p03-tiny".into(),
        "1".into(), "kgfact-extraction-v1".into(),
        "tiny".into(), 16_384,
        8, false,
    )
}

fn setup() -> (TempDb, SqliteDrawerStore) {
    let db = TempDb::new();
    let store = SqliteDrawerStore::from_path(&db.0, NOW, None, 5.0).expect("open SQLite estate");
    let storage = store.storage().expect("SQLite storage");
    storage.open(&DerivationStore::schema_declaration()).expect("derivation schema");
    storage.open(&FactDerivationBindingStore::schema_declaration()).expect("fact binding schema");
    let registry = FactExtractorModelStore::new(store.storage().expect("SQLite storage"));
    registry.upsert(&model_row()).expect("register recipe");
    registry.activate(RECIPE).expect("activate recipe");
    let mut drawer = Drawer::new(DRAWER_ID, CONTENT, PARENT_ID, "test", NOW, "test-v1");
    drawer.udc_code = "001".into();
    store.add_drawer(&drawer, NOW).expect("add source drawer");
    (db, store)
}

fn context(result_id: &str) -> FactDerivationPublicationContext {
    FactDerivationPublicationContext::new(result_id, "work-key-digest-p03", "source-revision-digest-p03", 0)
}

fn extracted(id: &str) -> KGFact {
    let mut fact = KGFact::new(id.into(), "Jack".into(), "birthday".into(), "June 20th".into(), DRAWER_ID.into(), NOW);
    fact.added_by = "p03-tiny".into();
    fact.evidence_quote = CONTENT.into();
    fact.evidence_start = 0;
    fact.evidence_end = CONTENT.chars().count() as i64;
    fact.evidence_start_utf8_byte = 0;
    fact.evidence_end_utf8_byte = CONTENT.len() as i64;
    fact.source_digest = DerivationIdentity::content_digest(CONTENT);
    fact.extractor_provider_id = "p03-test-provider".into();
    fact.extractor_model_id = "p03-tiny".into();
    fact.extractor_model_version = "1".into();
    fact.extraction_schema_version = "kgfact-extraction-v1".into();
    fact
}

fn accept_pointer(result_id: &str, context: &FactDerivationPublicationContext, outcome: &str)
    -> impl FnMut(&dyn RowStore, &locus_kit::fact_derivation_binding::FactDerivationSourceGuard) -> Result<FactDerivationPublicationDecision, locus_kit::error::LocusKitError> + 'static {
    let result_id = result_id.to_owned();
    let context = context.clone();
    let outcome = outcome.to_owned();
    move |rows, source| {
        if source.content != CONTENT || source.source_id != DRAWER_ID { return Ok(FactDerivationPublicationDecision::Refuse); }
        let values = BTreeMap::from([
            ("id".into(), TypedValue::Text(format!("acceptance-{}", context.work_key_digest))),
            ("work_key_digest".into(), TypedValue::Text(context.work_key_digest.clone())),
            ("result_id".into(), TypedValue::Text(result_id.clone())),
            ("result_digest".into(), TypedValue::Text(format!("digest-{result_id}"))),
            ("source_revision_digest".into(), TypedValue::Text(context.source_revision_digest.clone())),
            ("quality_rank".into(), TypedValue::Int(1)),
            ("outcome".into(), TypedValue::Text(outcome.clone())),
        ]);
        rows.upsert("derivation_acceptance", values, &["id".into()])
            .map_err(|error| locus_kit::error::LocusKitError::DatabaseUnavailable(format!("accept pointer: {error}")))?;
        Ok(FactDerivationPublicationDecision::Publish)
    }
}

#[test]
fn acceptance_pointer_and_bound_fact_publish_in_one_domain_transaction() {
    let (_db, store) = setup();
    let storage = store.storage().expect("storage");
    let context = context("22222222-2222-4222-8222-222222222222");
    let mut writer = accept_pointer(&context.result_id, &context, "complete_with_results");
    let count = store.publish_extracted_facts_with_derivation(
        DRAWER_ID, CONTENT, RECIPE, &[extracted("p03-jack-birthday")], NOW, &context, &mut writer,
    ).expect("publication");
    assert_eq!(count, Some(1));

    let rows = storage.row_store();
    let pointer = rows.query("derivation_acceptance", None, &[], None, None).expect("accepted pointer");
    assert_eq!(pointer.len(), 1);
    let all = store.all_kg_facts().expect("visible facts");
    assert!(all.iter().any(|fact| fact.id == "p03-jack-birthday"));
    let bindings = rows.query("fact_derivation_bindings", None, &[], None, None).expect("fact bindings");
    assert_eq!(bindings.len(), 1);
}

#[test]
fn an_existing_unbound_fact_id_is_never_rebound_by_derivation_publication() {
    let (_db, store) = setup();
    let storage = store.storage().expect("storage");
    let mut manual = KGFact::new("p03-shared-fact-id".into(), "Jack".into(), "birthday".into(),
        "human-confirmed".into(), DRAWER_ID.into(), NOW);
    manual.added_by = "human".into();
    store.add_kg_fact(&manual).expect("add manual fact");
    let context = context("33333333-3333-4333-8333-333333333333");
    let mut writer = accept_pointer(&context.result_id, &context, "complete_with_results");
    let count = store.publish_extracted_facts_with_derivation(
        DRAWER_ID, CONTENT, RECIPE, &[extracted("p03-shared-fact-id")], NOW, &context, &mut writer,
    );
    assert!(count.is_err(), "unbound identity collision refuses the whole publication");
    assert!(storage.row_store().query("derivation_acceptance", None, &[], None, None).unwrap().is_empty());

    let facts = store.all_kg_facts_including_retired().expect("fact history");
    let preserved = facts.iter().find(|fact| fact.id == manual.id).expect("manual row remains");
    assert_eq!(preserved, &manual);
    let bindings = storage.row_store().query("fact_derivation_bindings", None, &[], None, None)
        .expect("fact bindings");
    assert!(bindings.is_empty(), "a pre-existing manual row has no derivation association");
}

#[test]
fn rejected_acceptance_rolls_back_pointer_binding_and_fact_rows() {
    let (_db, store) = setup();
    let storage = store.storage().expect("storage");
    let stale_context = context("77777777-7777-4777-8777-777777777777");
    let mut called = false;
    let stale = store.publish_extracted_facts_with_derivation(
        DRAWER_ID, "rewritten source", RECIPE, &[extracted("p03-stale-source")], NOW, &stale_context,
        &mut |_rows, _source| { called = true; Ok(FactDerivationPublicationDecision::Publish) },
    ).expect("stale source is refused without a write");
    assert_eq!(stale, None);
    assert!(!called, "source rewrite must be checked before receipt acceptance");

    let context = context("44444444-4444-4444-8444-444444444444");
    let mut writer = accept_pointer(&context.result_id, &context, "complete_with_results");
    let rejected = store.publish_extracted_facts_with_derivation(
        DRAWER_ID, CONTENT, RECIPE, &[extracted("p03-rejected-fact")], NOW, &context,
        &mut |rows, source| {
            let _ = writer(rows, source)?;
            Ok(FactDerivationPublicationDecision::Refuse)
        },
    );
    assert!(rejected.is_err() || rejected.expect("declined publication").is_none());
    assert!(storage.row_store().query("derivation_acceptance", None, &[], None, None)
        .expect("pointer rows").is_empty());
    assert!(storage.row_store().query("fact_derivation_bindings", None, &[], None, None)
        .expect("binding rows").is_empty());
    assert!(!store.all_kg_facts().expect("facts").iter().any(|fact| fact.id == "p03-rejected-fact"));
}

#[test]
fn complete_empty_replaces_selected_facts_but_preserves_manual_facts_and_history() {
    let (_db, store) = setup();
    let storage = store.storage().expect("storage");
    let mut manual = KGFact::new("p03-manual-note".into(), "Jack".into(), "birthday-note".into(),
        "human confirmed".into(), DRAWER_ID.into(), NOW);
    manual.added_by = "human".into();
    store.add_kg_fact(&manual).expect("add manual fact");

    let first = context("55555555-5555-4555-8555-555555555555");
    let mut first_writer = accept_pointer(&first.result_id, &first, "complete_with_results");
    assert_eq!(store.publish_extracted_facts_with_derivation(DRAWER_ID, CONTENT, RECIPE,
        &[extracted("p03-replaced-fact")], NOW, &first, &mut first_writer).expect("first result"), Some(1));

    let empty = context("66666666-6666-4666-8666-666666666666");
    let mut empty_writer = accept_pointer(&empty.result_id, &empty, "complete_empty");
    assert_eq!(store.publish_extracted_facts_with_derivation(DRAWER_ID, CONTENT, RECIPE,
        &[], NOW + 1, &empty, &mut empty_writer).expect("complete-empty result"), Some(0));

    let current = store.all_kg_facts().expect("current accepted facts");
    assert_eq!(current, vec![manual.clone()]);
    let history = store.all_kg_facts_including_retired().expect("durable fact history");
    assert!(!history.iter().any(|fact| fact.id == "p03-replaced-fact"));
    let retained = storage.row_store().query("kg_facts", Some(&StoragePredicate::Eq(
        Column::new("kg_facts", "id"), TypedValue::Text("p03-replaced-fact".into()))), &[], None, None)
        .expect("unselected fact remains in storage");
    assert_eq!(retained.len(), 1);
    assert!(history.iter().any(|fact| fact.id == manual.id));
    let pointer_rows = storage.row_store().query("derivation_acceptance", None, &[], None, None)
        .expect("selected result");
    assert_eq!(pointer_rows.len(), 1);
    assert_eq!(pointer_rows[0].get("result_id"), Some(&TypedValue::Text(empty.result_id.clone())));
}

#[test]
fn source_rewrite_and_deletion_refuse_derivation_publication() {
    let (_db, store) = setup();
    let storage = store.storage().expect("storage");
    let first = context("88888888-8888-4888-8888-888888888888");
    let mut initial_writer = accept_pointer(&first.result_id, &first, "complete_with_results");
    assert_eq!(store.publish_extracted_facts_with_derivation(DRAWER_ID, CONTENT, RECIPE,
        &[extracted("p03-lifecycle-original")], NOW, &first, &mut initial_writer)
        .expect("initial acceptance"), Some(1));

    storage.row_store().update("drawers", BTreeMap::from([
        ("content".into(), TypedValue::Text(format!("{CONTENT} Updated."))),
    ]), &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(DRAWER_ID.into())))
        .expect("rewrite source");
    let changed = context("99999999-9999-4999-8999-999999999999");
    let mut callback_called = false;
    assert_eq!(store.publish_extracted_facts_with_derivation(DRAWER_ID, CONTENT, RECIPE,
        &[extracted("p03-lifecycle-stale")], NOW + 1, &changed,
        &mut |_rows, _guard| { callback_called = true; Ok(FactDerivationPublicationDecision::Publish) }).expect("rewrite guard"), None);
    assert!(!callback_called, "receipt acceptance must not run for rewritten source text");
    assert!(store.all_kg_facts().expect("active facts").iter().all(|fact| fact.id != "p03-lifecycle-stale"));

    let (_db, deleted_store) = setup();
    let deleted_storage = deleted_store.storage().expect("storage");
    deleted_storage.row_store().update("drawers", BTreeMap::from([
        ("tombstonedAt".into(), TypedValue::Timestamp(NOW + 2)),
    ]), &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(DRAWER_ID.into())))
        .expect("delete source");
    let deleted = context("aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa");
    callback_called = false;
    assert_eq!(deleted_store.publish_extracted_facts_with_derivation(DRAWER_ID, CONTENT, RECIPE,
        &[extracted("p03-deleted-source")], NOW + 2, &deleted,
        &mut |_rows, _guard| { callback_called = true; Ok(FactDerivationPublicationDecision::Publish) }).expect("deletion guard"), None);
    assert!(!callback_called, "receipt acceptance must not run for a deleted source");
    assert!(deleted_store.all_kg_facts().expect("active facts").is_empty());
}

#[test]
fn superseded_source_keeps_accepted_fact_in_durable_history() {
    let (_db, store) = setup();
    let storage = store.storage().expect("storage");
    let accepted = context("bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb");
    let mut writer = accept_pointer(&accepted.result_id, &accepted, "complete_with_results");
    assert_eq!(store.publish_extracted_facts_with_derivation(DRAWER_ID, CONTENT, RECIPE,
        &[extracted("p03-superseded-history")], NOW, &accepted, &mut writer)
        .expect("publish before superseding"), Some(1));

    // State::Superseded is raw 16; 18 would be Withdrawn, which retires history.
    storage.row_store().update("drawers", BTreeMap::from([
        ("adjectiveBitmap".into(), TypedValue::Bitmap(16)),
    ]), &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(DRAWER_ID.into())))
        .expect("supersede source without changing content");
    let history = store.all_kg_facts_including_retired().expect("fact history");
    assert!(history.iter().any(|fact| fact.id == "p03-superseded-history"),
        "source supersession preserves the accepted fact for historical reads");
}
