// codechi:test rit
//! The acceptance pointer through a source agrees with the table read, and needs neither GLK table.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use locus_kit::drawer_store::DrawerStore;
use locus_kit::fact_derivation_acceptance_source::FactDerivationAcceptancePointer;
use locus_kit::fact_derivation_binding::FactDerivationBindingStore;
use persistence_kit::*;

use super::support::{NOW, GLK_FORMAT_KIT, GLK_FORMAT_TABLE, ACCEPTANCE_TABLE, PointerSource, acceptance_schema, bound_estate, capture, add_fact, Binding, bound_fact, write_pointer_row, ids, install};

/// State raw 32 (retired): a source drawer the extraction-source guard refuses.
const RETIRED_STATE_RAW: i64 = 32;

/// Overwrites the adjective bitmap of drawer `id`, setting its state raw.
fn write_drawer_state(storage: &dyn Storage, id: &str, raw: i64) {
    storage.row_store().update("drawers",
        BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(raw))]),
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.to_string())))
        .expect("update drawer state");
}

/// The pointer answer through a source gives the same visible set as the direct
/// `derivation_acceptance` read over the same pointer rows.
#[test]
fn pointer_seam_agrees_with_the_old_read() {
    let (store, estate, storage) = bound_estate("r305-pointer");
    storage.open(&acceptance_schema()).expect("acceptance fixture schema");
    let matched = bound_fact(&*store, &estate, storage.as_ref(), "matched", NOW);
    let other_result = bound_fact(&*store, &estate, storage.as_ref(), "other-result", NOW + 1);
    let other_revision = bound_fact(&*store, &estate, storage.as_ref(), "other-revision", NOW + 2);
    let no_pointer = bound_fact(&*store, &estate, storage.as_ref(), "no-pointer", NOW + 3);
    let retired_source = bound_fact(&*store, &estate, storage.as_ref(), "retired-source", NOW + 4);
    write_drawer_state(storage.as_ref(), &retired_source.source_drawer_id, RETIRED_STATE_RAW);
    let legacy_source = capture(&estate, "r305 legacy source", NOW + 5);
    let legacy = add_fact(&estate, &legacy_source, "r305 legacy source", "legacy", NOW + 5);

    let pointer_rows = [
        ("matched", Binding::of("matched").accepting_pointer()),
        ("other-result", FactDerivationAcceptancePointer::new("result-elsewhere", Binding::of("other-result").revision)),
        ("other-revision", FactDerivationAcceptancePointer::new(Binding::of("other-revision").result_id, "revision-elsewhere")),
        ("retired-source", Binding::of("retired-source").accepting_pointer()),
    ];
    let mut pointers = BTreeMap::new();
    for (label, pointer) in pointer_rows {
        let work_key = Binding::of(label).work_key;
        write_pointer_row(storage.as_ref(), &work_key, &pointer);
        pointers.insert(work_key, pointer);
    }
    let facts = vec![matched.clone(), other_result, other_revision, no_pointer, retired_source, legacy.clone()];

    let old = FactDerivationBindingStore::filter_accepted_fact_derivations(storage.as_ref(), &*store, facts.clone())
        .expect("old read");
    assert!(store.install_fact_derivation_acceptance_source(Some(Arc::new(PointerSource { pointers }))), "installed");
    let seam = FactDerivationBindingStore::filter_accepted_fact_derivations(storage.as_ref(), &*store, facts)
        .expect("seam read");

    assert_eq!(ids(&seam), ids(&old), "the source agrees with the old read");
    assert_eq!(ids(&seam), BTreeSet::from([matched.id, legacy.id]), "only the accepted and the legacy fact");
}

/// The tested fact reads work with a source on an estate with neither GLK table.
/// A control read without the source fails on the absent acceptance table. This
/// integration test cannot wrap the store's storage to record reads; the format
/// probe's tripwire is tested separately.
#[test]
fn seam_installed_reads_neither_table() {
    let (store, estate, storage) = bound_estate("r305-neither-table");
    let matched = bound_fact(&*store, &estate, storage.as_ref(), "seam-matched", NOW);
    let mismatched = bound_fact(&*store, &estate, storage.as_ref(), "seam-mismatched", NOW + 1);
    assert!(!storage.table_exists(GLK_FORMAT_TABLE).expect("catalog"), "no glk_estate_format table");
    assert!(!storage.table_exists(ACCEPTANCE_TABLE).expect("catalog"), "no derivation_acceptance table");
    assert_eq!(storage.current_schema_version_for(GLK_FORMAT_KIT).expect("ledger"), 0, "no GLK ledger");
    assert!(estate.all_kg_facts().is_err(), "control: without a source the read queries the absent pointer table");

    let pointers = BTreeMap::from([
        (Binding::of("seam-matched").work_key, Binding::of("seam-matched").accepting_pointer()),
        (Binding::of("seam-mismatched").work_key,
            FactDerivationAcceptancePointer::new(Binding::of("seam-mismatched").result_id, "revision-elsewhere")),
    ]);
    install(&estate, Arc::new(PointerSource { pointers }));

    let expected = BTreeSet::from([matched.id.clone()]);
    assert_eq!(store.get_kg_fact(&matched.id).expect("get_kg_fact").map(|f| f.id), Some(matched.id.clone()),
        "get_kg_fact shows the accepted fact");
    assert_eq!(store.get_kg_fact(&mismatched.id).expect("get_kg_fact"), None, "get_kg_fact hides the mismatched fact");
    assert_eq!(ids(&store.kg_facts_for_drawer(&matched.source_drawer_id).expect("kg_facts_for_drawer")), expected,
        "kg_facts_for_drawer, accepted source");
    assert!(store.kg_facts_for_drawer(&mismatched.source_drawer_id).expect("kg_facts_for_drawer").is_empty(),
        "kg_facts_for_drawer, mismatched source");
    assert_eq!(ids(&store.all_kg_facts().expect("all_kg_facts")), expected, "all_kg_facts");
    assert_eq!(ids(&store.all_kg_facts_including_retired().expect("all_kg_facts_including_retired")), expected,
        "all_kg_facts_including_retired");
    assert_eq!(store.count_status_kg_facts().expect("count_status_kg_facts").active, 1, "count_status_kg_facts");
}
