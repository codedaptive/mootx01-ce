use std::collections::BTreeMap;
use std::sync::Arc;

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::fact_derivation_binding::{FactDerivationPublicationContext, FactDerivationPublicationDecision};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, Column, EstateConfiguration, GroupKey, RowGroupCount, Storage, StoragePredicate, TypedValue};
use uuid::Uuid;

use super::support::{wrappers, NoopMutationObserver};

#[test]
fn count_grouped_forwards_through_each_row_store() {
    let now = 1_700_000_000_000;
    let storage = Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)));
    let store = Arc::new(InMemoryDrawerStore::with_storage(storage.clone(), now, None).unwrap());
    let estate = Estate::create(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("owner"), None).unwrap();
    let mut source_id = String::new();
    for (content, sensitivity) in [("alpha", AdjectiveSensitivity::Normal), ("alpha", AdjectiveSensitivity::Normal), ("alpha", AdjectiveSensitivity::Restricted), ("beta", AdjectiveSensitivity::Normal)] {
        let mut frame = CaptureFrame::new(content, CaptureChannel::Typed, "notes", LatticeAnchor::udc("0"), "test-agent", "test-embed-v1");
        frame.sensitivity = sensitivity;
        source_id = estate.capture(frame, now).unwrap().id;
    }
    let base: Arc<dyn Storage> = storage;
    assert!(estate.install_source_mutation_observer(&base, Arc::new(NoopMutationObserver)));
    let key = GroupKey::Column("content".into());
    let predicate = StoragePredicate::Eq(Column::new("drawers", "content"), TypedValue::Text("alpha".into()));
    let mut results = Vec::new();
    for (name, wrapper) in wrappers(&base) {
        results.push((name, wrapper.row_store().count_grouped("drawers", &key, Some(&predicate))));
    }
    let context = FactDerivationPublicationContext {
        result_id: "result".into(), work_key_digest: "work".into(), source_revision_digest: "revision".into(),
        expected_content_kind: 0, source_complete: true, canonical_values: BTreeMap::new(),
    };
    let mut source_result = None;
    store.refresh_transferred_facts(&source_id, &[], now, &context, &mut |rows, _| {
        source_result = Some(rows.count_grouped("drawers", &key, Some(&predicate)));
        Ok(FactDerivationPublicationDecision::RetainExisting)
    }).unwrap();
    results.push(("SourceMutationRows", source_result.expect("source transaction callback")));
    for (name, result) in results {
        assert_eq!(result, Ok(vec![RowGroupCount { key: Some("alpha".into()), count: 3 }]), "{name}");
    }
}
