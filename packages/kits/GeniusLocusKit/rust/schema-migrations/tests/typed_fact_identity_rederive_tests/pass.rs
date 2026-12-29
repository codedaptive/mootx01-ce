// codechi:test rit
//! The pass on fixture estates: the retired identity, which results it marks and which it
//! leaves, a second run, and an estate with no derivations.
use std::collections::BTreeMap;
use std::sync::Arc;

use fact_extraction_kit::FactShapeCatalog;
use genius_locus_kit::derivations::{DerivationOutcome, FactDerivationAdapter};
use genius_locus_kit_migrations::{rederive_retired_typed_fact_results, retired_typed_target_policy_revision,
    TypedFactRederiveReport};
use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use persistence_kit::TypedValue;

use super::support::{accept_typed, accept_typed_outcome, fixture, operational, settled_source, snapshot, Fixture, TempDb, NOW};

#[test]
fn the_retired_identity_is_the_pre_2s21j_rust_revision_and_differs_from_the_current_one() {
    assert_eq!(retired_typed_target_policy_revision(), format!("fact-catalog-v1:{}:qualified-exclusions-v3", FactShapeCatalog::DIGEST));
    assert_eq!(FactDerivationAdapter::typed_target_policy_revision(),
        format!("fact-catalog-v1:{}:partial-facts-v1", FactShapeCatalog::DIGEST));
}

#[test]
fn old_identity_typed_results_are_marked_not_current_and_a_second_run_is_a_no_op() {
    let mut f = fixture();
    let retired = retired_typed_target_policy_revision();
    let current = FactDerivationAdapter::typed_target_policy_revision();
    // Filed under the retired revision only: re-derives.
    let old = settled_source(&mut f, "Ada was born in May.");
    accept_typed(&f, &old, "Ada was born in May.", &retired);
    // Already re-derived (or received) under the current revision: stays.
    let both = settled_source(&mut f, "Grace works at Acme.");
    accept_typed(&f, &both, "Grace works at Acme.", &retired);
    accept_typed(&f, &both, "Grace works at Acme.", &current);
    // Settled as rejected (bits 28 and 29): stays.
    let rejected = settled_source(&mut f, "Linus lives in Oslo.");
    accept_typed(&f, &rejected, "Linus lives in Oslo.", &retired);
    // Bit 29 written as the duty's settled rejection leaves it (bits 28 and 29 on).
    let settled = operational(&f, &rejected) | DrawerFeatureFlags::FACTS_REJECTED;
    f.storage.row_store().update("drawers", BTreeMap::from([("operationalBitmap".to_string(), TypedValue::Bitmap(settled))]),
        &persistence_kit::StoragePredicate::Eq(persistence_kit::Column::new("drawers", "id"), TypedValue::Text(rejected.clone())))
        .unwrap();
    assert!(f.store.get_drawer(&rejected).unwrap().unwrap().are_facts_rejected());
    // A retired result for content the source no longer holds: stays.
    let edited = settled_source(&mut f, "Alan writes code.");
    accept_typed(&f, &edited, "Alan wrote code.", &retired);
    // A current-only source: never read as retired.
    let fresh = settled_source(&mut f, "Edsger likes graphs.");
    accept_typed(&f, &fresh, "Edsger likes graphs.", &current);
    // An accepted partial publication: the duty resumes or defers its partial
    // checkpoint rather than restarting it, so the pass leaves it.
    let partial = settled_source(&mut f, "Barbara designs languages.");
    accept_typed_outcome(&f, &partial, &partial, "Barbara designs languages.", &retired, DerivationOutcome::Partial);
    // A current pointer whose result row is gone (deleted by sync): not
    // current, so the retired result is marked.
    let dangling = settled_source(&mut f, "Ken writes kernels.");
    accept_typed(&f, &dangling, "Ken writes kernels.", &retired);
    let gone = accept_typed(&f, &dangling, "Ken writes kernels.", &current);
    f.storage.row_store().delete("derivation_results", &persistence_kit::StoragePredicate::Eq(
        persistence_kit::Column::new("derivation_results", "id"), TypedValue::Text(gone.result_id))).unwrap();
    // A retired result whose work key spells the source id in uppercase (a
    // peer's spelling) for a drawer stored lowercase: found, so it is marked.
    let peer = settled_source(&mut f, "Margaret flies to the moon.");
    assert_ne!(peer, peer.to_uppercase(), "the stored id is lowercase UUID text");
    accept_typed_outcome(&f, &peer, &peer.to_uppercase(), "Margaret flies to the moon.", &retired, DerivationOutcome::CompleteEmpty);

    let before = snapshot(&f);
    let bits = |f: &Fixture| [&old, &both, &rejected, &edited, &fresh, &partial, &dangling, &peer].map(|id| operational(f, id));
    let prior = bits(&f);
    assert!(prior.iter().all(|bitmap| bitmap & DrawerFeatureFlags::FACTS_EXTRACTED != 0));

    let report = rederive_retired_typed_fact_results(Arc::clone(&f.storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap();
    assert_eq!(report, TypedFactRederiveReport { examined: 10, marked: 3, already_owed: 1, current: 1, incomplete: 1, superseded: 1 });
    let after = bits(&f);
    assert_eq!(after[0], prior[0] & !DrawerFeatureFlags::FACTS_EXTRACTED, "only bit 28 of the retired source changes");
    assert!(!f.store.get_drawer(&old).unwrap().unwrap().are_facts_extracted(), "the source owes extraction again");
    assert_eq!(after[6], prior[6] & !DrawerFeatureFlags::FACTS_EXTRACTED, "a dangling current pointer is not current");
    assert_eq!(after[7], prior[7] & !DrawerFeatureFlags::FACTS_EXTRACTED, "an uppercase source id finds the stored drawer");
    assert_eq!(after[1..6], prior[1..6], "every other source keeps its bits");
    let written = snapshot(&f);
    assert_eq!((written.0, written.1, written.3), (before.0, before.1, before.3), "no derivation or fact row written");
    let untouched = |(id, _): &&(String, TypedValue)| id != &old && id != &dangling && id != &peer;
    assert_eq!(written.2.iter().filter(untouched).collect::<Vec<_>>(), before.2.iter().filter(untouched).collect::<Vec<_>>());
    assert!(written.2.iter().any(|(id, _)| *id == peer.to_lowercase()), "the drawer keeps its lowercase id");
    assert!(!written.2.iter().any(|(id, _)| *id == peer.to_uppercase()), "no uppercase id is written");

    // The duty re-derives `peer` under the current revision by its stored
    // lowercase id and sets bit 28 again: the uppercase retired result is
    // then current, not marked a second time.
    accept_typed(&f, &peer, "Margaret flies to the moon.", &current);
    assert_eq!(f.store.set_facts_extracted_at(&peer, NOW).unwrap(), 1);
    let after = bits(&f);
    let written = snapshot(&f);

    let second = rederive_retired_typed_fact_results(Arc::clone(&f.storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap();
    assert_eq!(second, TypedFactRederiveReport { examined: 11, marked: 0, already_owed: 3, current: 2, incomplete: 1, superseded: 1 });
    assert_eq!(bits(&f), after);
    assert_eq!(snapshot(&f), written);
}

#[test]
fn an_estate_without_derivations_has_nothing_to_do() {
    let db = TempDb::new();
    let store = SqliteDrawerStore::from_path(&db.0, NOW, None, 5.0).unwrap();
    let storage = store.storage().unwrap();
    assert_eq!(rederive_retired_typed_fact_results(storage, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap(), TypedFactRederiveReport::default());
}
