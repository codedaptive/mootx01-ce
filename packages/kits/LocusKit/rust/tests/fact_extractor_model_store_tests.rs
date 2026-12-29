// codechi:test zit
use crate::scratch::ScratchDir;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::fact_extractor_model_store::{FactExtractorModelRow, FactExtractorModelStore};

const NOW: i64 = 1_700_000_000;
const PARENT: &str = "00000000-0000-4000-8000-000000000001";

fn row(recipe_id: &str) -> FactExtractorModelRow {
    FactExtractorModelRow {
        recipe_id: recipe_id.into(),
        provider_id: "test-provider".into(),
        model_id: "test-model".into(),
        model_version: "r1".into(),
        schema_version: "kgfact-extraction-v1".into(),
        extractor_kind: "closure".into(),
        maximum_input_characters: 16_384,
        maximum_facts_per_source: 16,
        state_bitmap: 0,
    }
}

fn drawer(id: &str) -> Drawer {
    let mut drawer = Drawer::new(
        id,
        "Jack's birthday is June 20th.",
        PARENT,
        "bilby",
        NOW,
        "test-v1",
    );
    drawer.udc_code = "001".into();
    drawer
}

#[test]
fn upsert_activate_and_read_one_active_recipe() {
    let store = InMemoryDrawerStore::new(NOW, None).expect("store");
    let registry = FactExtractorModelStore::new(store.storage().expect("storage"));
    assert_eq!(registry.active().unwrap(), None);
    registry.upsert(&row("apple-system-v1")).unwrap();
    registry.upsert(&row("nuextract-b1-q8-v1")).unwrap();
    assert_eq!(
        registry.active().unwrap(),
        None,
        "upsert never activates implicitly"
    );

    registry.activate("apple-system-v1").unwrap();
    assert_eq!(
        registry.active().unwrap().unwrap().recipe_id,
        "apple-system-v1"
    );
    registry.activate("nuextract-b1-q8-v1").unwrap();
    let active: Vec<String> = registry
        .all()
        .unwrap()
        .into_iter()
        .filter(|row| row.is_active())
        .map(|row| row.recipe_id)
        .collect();
    assert_eq!(active, vec!["nuextract-b1-q8-v1"]);

    let mut refreshed = row("nuextract-b1-q8-v1");
    refreshed.model_version = "r2".into();
    refreshed.state_bitmap = FactExtractorModelRow::ACTIVE_FLAG;
    registry.upsert(&refreshed).unwrap();
    assert_eq!(registry.active().unwrap().unwrap().model_version, "r2");
    assert!(registry.activate("missing").is_err());
    assert!(registry.upsert(&row("")).is_err());
}

#[test]
fn activation_and_content_writes_maintain_bit_28_debt() {
    let store = InMemoryDrawerStore::new(NOW, None).expect("store");
    let registry = FactExtractorModelStore::new(store.storage().expect("storage"));
    registry.upsert(&row("apple-system-v1")).unwrap();
    registry.upsert(&row("nuextract-b1-q8-v1")).unwrap();

    let ids = [
        "11111111-1111-4111-8111-111111111111",
        "22222222-2222-4222-8222-222222222222",
    ];
    for id in ids {
        store.add_drawer(&drawer(id), NOW).unwrap();
    }
    assert_eq!(store.count_fact_extraction_debt().unwrap(), 2);

    store.set_facts_extracted_at(ids[0], NOW).unwrap();
    assert_eq!(store.count_fact_extraction_debt().unwrap(), 1);
    assert!(store
        .get_drawer(ids[0])
        .unwrap()
        .unwrap()
        .are_facts_extracted());

    let cleared = registry.activate("nuextract-b1-q8-v1").unwrap();
    assert_eq!(cleared, 1);
    assert_eq!(store.count_fact_extraction_debt().unwrap(), 2);

    store.set_facts_extracted_at(ids[0], NOW).unwrap();
    let mut replacement = row("nuextract-b1-q8-v1");
    replacement.provider_id = "replacement-provider".into();
    replacement.model_id = "replacement-model".into();
    replacement.model_version = "r2".into();
    replacement.schema_version = "kgfact-extraction-v2".into();
    replacement.state_bitmap = FactExtractorModelRow::ACTIVE_FLAG;
    registry.upsert(&replacement).unwrap();
    assert_eq!(
        store.count_fact_extraction_debt().unwrap(),
        2,
        "changing an active recipe identity clears bit 28"
    );
    let active: Vec<String> = registry
        .all()
        .unwrap()
        .into_iter()
        .filter(|row| row.is_active())
        .map(|row| row.recipe_id)
        .collect();
    assert_eq!(
        active,
        vec!["nuextract-b1-q8-v1"],
        "active upsert preserves a single active recipe"
    );

    store.set_facts_extracted_at(ids[0], NOW).unwrap();
    replacement.state_bitmap = 0;
    registry.upsert(&replacement).unwrap();
    assert_eq!(
        store.count_fact_extraction_debt().unwrap(),
        2,
        "changing recipe activation clears bit 28"
    );

    store.set_facts_extracted_at(ids[0], NOW).unwrap();
    store
        .expunge_gated(
            ids[0],
            "bilby",
            Some("derived fact erasure"),
            NOW + 1,
            true,
            AdjectiveSensitivity::Secret, false,
        )
        .unwrap();
    assert!(
        !store
            .get_drawer(ids[0])
            .unwrap()
            .unwrap()
            .are_facts_extracted(),
        "destructive content writes clear bit 28"
    );
}

/// A live source owes extraction when its state is in the active cluster or is
/// superseded (supersession keeps the evidence extractable); a withdrawn source
/// does not. The debt count, debt batch, rejection write and rejected count all
/// read this rule, so a superseded source cannot be selected and then stranded.
#[test]
fn superseded_sources_owe_extraction_and_withdrawn_sources_do_not() {
    use std::sync::Arc;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate::Estate;
    use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
    use locus_kit::frames::{CaptureFrame, MutationKind};

    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("store"));
    let registry = FactExtractorModelStore::new(store.storage().expect("storage"));
    let mut active_row = row("apple-system-v1");
    active_row.state_bitmap = FactExtractorModelRow::ACTIVE_FLAG;
    registry.upsert(&active_row).unwrap();
    let estate = Estate::create(Arc::clone(&store) as Arc<dyn DrawerStore>,
        OwnerCredentials::new("owner"), None).expect("estate");
    let capture = |body: &str| estate.capture(CaptureFrame::new(body, CaptureChannel::Typed,
        "fact-history", LatticeAnchor::udc("001"), "bilby", "test-v1"), NOW).expect("capture");
    let active = capture("Jacke works at Kohler.");
    let superseded = capture("Jacke works at Acme.");
    let withdrawn = capture("Jacke works at Plexus.");
    estate.mutate_at(&superseded.id, MutationKind::Supersede, None, NOW).expect("supersede");
    estate.withdraw(&withdrawn.id, Some("fixture"), NOW).expect("withdraw");
    for (id, owed) in [(&active.id, true), (&superseded.id, true), (&withdrawn.id, false)] {
        assert_eq!(store.get_drawer(id).unwrap().unwrap().is_fact_extraction_source(), owed, "{id}");
    }

    assert_eq!(store.count_fact_extraction_debt().unwrap(), 2);
    let mut expected = vec![active.id.clone(), superseded.id.clone()];
    expected.sort();
    let batch: Vec<String> = store.fact_extraction_debt_batch(16, None).unwrap()
        .into_iter().map(|d| d.id).collect();
    assert_eq!(batch, expected);

    assert_eq!(store.mark_fact_extraction_rejected(&superseded.id, &superseded.content, "apple-system-v1", NOW).unwrap(),
        Some(1), "a superseded source can be settled as rejected");
    assert_eq!(store.count_fact_extraction_rejected().unwrap(), 1);
    assert_eq!(store.mark_fact_extraction_rejected(&withdrawn.id, &withdrawn.content, "apple-system-v1", NOW).unwrap(),
        None, "a withdrawn source is not a fact-extraction source");
    assert_eq!(store.count_fact_extraction_debt().unwrap(), 1);
}

/// Settling a peer result this device accepted (LOCUSKIT_SPEC § operationalBitmap bit 29,
/// `mark_fact_extraction_settled`) sets bit 28
/// alone, under the guards of the reject mark, and is reachable through `Estate` (whose store is
/// `Arc<dyn DrawerStore>`).
#[test]
fn mark_fact_extraction_settled_sets_bit_28_under_the_active_recipe() {
    use locus_kit::drawer_operational::DrawerFeatureFlags as Flags;
    use locus_kit::estate::Estate;
    use locus_kit::estate_types::OwnerCredentials;
    use std::sync::Arc;
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("store"));
    let registry = FactExtractorModelStore::new(store.storage().expect("storage"));
    registry.upsert(&row("apple-system-v1")).unwrap();
    registry.upsert(&row("nuextract-b1-q8-v1")).unwrap();
    registry.activate("apple-system-v1").unwrap();
    let estate = Estate::create(Arc::clone(&store) as Arc<dyn DrawerStore>,
        OwnerCredentials::new("owner"), None).expect("estate");
    let source = drawer("00000000-0000-4000-8000-0000000000c1");
    store.add_drawer(&source, NOW).unwrap();

    assert_eq!(estate.mark_fact_extraction_settled_at(&source.id, &source.content, "nuextract-b1-q8-v1", NOW).unwrap(),
        None, "an inactive recipe settles nothing");
    assert_eq!(estate.mark_fact_extraction_settled_at(&source.id, "other content", "apple-system-v1", NOW).unwrap(),
        None, "changed content settles nothing");
    assert_eq!(store.count_fact_extraction_debt().unwrap(), 1);
    assert_eq!(estate.mark_fact_extraction_settled_at(&source.id, &source.content, "apple-system-v1", NOW).unwrap(), Some(1));
    let bits = store.get_drawer(&source.id).unwrap().unwrap().operational_bitmap;
    assert_eq!(bits & (Flags::FACTS_EXTRACTED | Flags::FACTS_REJECTED), Flags::FACTS_EXTRACTED, "bit 28 alone");
    assert_eq!(store.count_fact_extraction_debt().unwrap(), 0);
    assert_eq!(estate.mark_fact_extraction_settled_at(&source.id, &source.content, "apple-system-v1", NOW).unwrap(),
        Some(0), "already settled");
    // The reject mark and its count reach the store's implementation through
    // `Estate`, whose store is `Arc<dyn DrawerStore>`, not the refusing defaults.
    assert_eq!(estate.count_fact_extraction_rejected().unwrap(), 0);
    let rejected = drawer("00000000-0000-4000-8000-0000000000c2");
    store.add_drawer(&rejected, NOW).unwrap();
    assert_eq!(estate.mark_fact_extraction_rejected_at(&rejected.id, &rejected.content, "apple-system-v1", NOW).unwrap(), Some(1));
    assert_eq!(estate.count_fact_extraction_rejected().unwrap(), 1);
}

/// Every drawer the paged debt scan returns, two per page so several pages are crossed.
fn paged_debt(store: &dyn DrawerStore) -> usize {
    let mut total = 0;
    let mut cursor: Option<String> = None;
    loop {
        let page = store.fact_extraction_debt_batch(2, cursor.as_deref()).unwrap();
        if page.is_empty() { return total; }
        cursor = page.last().map(|d| d.id.clone());
        total += page.len();
    }
}

/// The debt and rejected counts are single aggregates; they must equal what paging the
/// drawers one by one reports, on a store holding debt, extracted and rejected drawers.
fn assert_counts_match_paging(store: &dyn DrawerStore, registry: &FactExtractorModelStore) {
    registry.upsert(&row("apple-system-v1")).unwrap();
    registry.activate("apple-system-v1").unwrap();
    let ids: Vec<String> = (1..=7).map(|n| format!("{n}{n}{n}{n}{n}{n}{n}{n}-{n}{n}{n}{n}-4{n}{n}{n}-8{n}{n}{n}-{n}{n}{n}{n}{n}{n}{n}{n}{n}{n}{n}{n}")).collect();
    for id in &ids { store.add_drawer(&drawer(id), NOW).unwrap(); }
    assert_eq!(store.count_fact_extraction_debt().unwrap(), paged_debt(store));
    assert_eq!(store.count_fact_extraction_debt().unwrap(), 7);
    store.set_facts_extracted_at(&ids[0], NOW).unwrap();
    store.set_facts_extracted_at(&ids[1], NOW).unwrap();
    assert_eq!(store.mark_fact_extraction_rejected(&ids[2], "Jack's birthday is June 20th.", "apple-system-v1", NOW).unwrap(), Some(1));
    assert_eq!(store.count_fact_extraction_debt().unwrap(), paged_debt(store));
    assert_eq!(store.count_fact_extraction_debt().unwrap(), 4);
    assert_eq!(store.count_fact_extraction_rejected().unwrap(), 1);
}

#[test]
fn in_memory_debt_and_rejected_counts_equal_the_paged_scan() {
    let store = InMemoryDrawerStore::new(NOW, None).expect("store");
    let registry = FactExtractorModelStore::new(store.storage().expect("storage"));
    assert_counts_match_paging(&store, &registry);
}

/// The estate lives in a scratch directory that is removed on drop, on pass and
/// on panic. `registry` and `store` are declared after `scratch`, so they drop
/// first and the SQLite connection is closed before the directory goes.
#[test]
fn sqlite_debt_and_rejected_counts_equal_the_paged_scan() {
    let scratch = ScratchDir::new("fact-count");
    let path = scratch.file("estate.db");
    let store = locus_kit::drawer_store_sqlite::SqliteDrawerStore::from_path(&path, NOW, None, 5.0).expect("sqlite store");
    let registry = FactExtractorModelStore::new(store.storage().expect("storage"));
    assert_counts_match_paging(&store, &registry);
}
