// codechi:test rit
// Local acceptance: an accepted peer result settles the source under the same
// recipe, and every declared delivery order waits for facts and acceptance.

use std::sync::{Arc, atomic::Ordering};

use fact_extraction_kit::{FactExtractor, FactShapeCatalog};
use genius_locus_kit::{
    derivation_receiver::DerivationReceiverPolicies,
    derivations::DerivationDisposition};
use locus_kit::{drawer_store::DrawerStore, fact_query::{FactQuery, FactSourceScope, FactSourceState}};

use crate::p14_derivation_sync_support::*;

use super::support::assert_no_echo;

/// A peer result this device accepts settles the source here, through the
/// duty, when it is the same configuration: a complete
/// accepted result under this device's active recipe, at or above the local
/// publication rank, sets bit 28 without running the extractor. Another
/// recipe, or an acceptance at a lower rank, leaves the source owed, and the
/// duty extracts it itself. Swift twin:
/// `anAcceptedPeerResultSettlesTheSourceUnderTheSameRecipe`.
#[test]
fn an_accepted_peer_result_settles_the_source_under_the_same_recipe() {
    use locus_kit::drawer_operational::DrawerFeatureFlags as Flags;
    for (recipe, rank, settles) in [("p14-fixture-recipe", 1, true), ("p14-other-recipe", 1, false), ("p14-fixture-recipe", 0, false)] {
        let (mut a, mut b, source_id, result_id, policies) = produced();
        let mut sequence = 0;
        send_all(&mut a, &mut b, &mut sequence);
        let mut policy = policies.accepted[0].clone();
        policy.quality_ranks = policy.quality_ranks.keys().map(|profile| (profile.clone(), rank)).collect();
        let ranked = DerivationReceiverPolicies::new(vec![policy], vec![]);
        assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &ranked, NOW).unwrap(),
            DerivationDisposition::Accepted, "{recipe} rank {rank}");
        assert!(rows(&b, "_fed_outbox").is_empty(), "the receiver's acceptance ships nothing");
        b.coordinator.activate_fact_extractor(b.extractor.clone() as Arc<dyn FactExtractor>, recipe, &b.handle).unwrap();
        let report = b.coordinator.run_fact_extraction_batch(&b.handle, 1, NOW + 10_000).unwrap();
        let calls = b.extractor.calls.load(Ordering::SeqCst);
        let bits = b.store.get_drawer(&source_id).unwrap().unwrap().operational_bitmap;
        if settles {
            assert_eq!(calls, 0, "same recipe: the peer's result settles it, no extraction here");
            assert_eq!(report.skipped_sources, 1);
            assert_ne!(bits & Flags::FACTS_EXTRACTED, 0, "bit 28 set by the duty");
            assert_eq!(bits & Flags::FACTS_REJECTED, 0, "a settlement, not a rejection");
        } else {
            assert_eq!(calls, 1, "{recipe} rank {rank}: not the same configuration, so this device extracts");
        }
    }
}

#[test]
// slow: produced() captures through the coordinator, whose SSC facts write reaches eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn all_declared_source_result_orders_wait_for_fact_families_and_local_acceptance() {
    let f = fixture();
    for order in f["deliveryOrders"].as_array().unwrap() {
        let (mut a, mut b, source_id, result_id, policies) = produced();
        let mut sequence = 0;
        for name in order.as_array().unwrap() {
            send(&mut a, &mut b, name.as_str().unwrap(), &mut sequence);
            if name.as_str() == Some("drawers") { send(&mut a, &mut b, "nodes", &mut sequence); }
            assert!(visible(&b, &source_id).is_empty());
            assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies,NOW).unwrap(),
                DerivationDisposition::Waiting);
        }
        for name in f["factFamilies"].as_array().unwrap() {
            send(&mut a, &mut b, name.as_str().unwrap(), &mut sequence);
            assert!(visible(&b, &source_id).is_empty(), "facts must wait for local acceptance");
        }
        assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies,NOW).unwrap(),
            DerivationDisposition::Accepted);
        let facts = visible(&b, &source_id);
        assert_eq!(facts.len(), 1);
        assert_eq!(facts[0].subject, f["subject"].as_str().unwrap());
        assert_eq!(facts[0].predicate, f["predicate"].as_str().unwrap());
        let query = FactQuery { text_query: None, object: None, predicate: None,
            max_fact_sensitivity: None, exportable_facts_only: false, template_mask: None, review_state: None, event_after: None, event_before: None, catalog_id: FactShapeCatalog::CATALOG_ID.into(),
            shape_id: Some("birthday".into()), predicate_ids: vec!["birthday_on".into()],
            subject: Some("Jack".into()), scope: FactSourceScope::Estate,
            source_states: [FactSourceState::Current].into_iter().collect(),
            assertion_kinds: ["asserted".into()].into_iter().collect(),
            polarities: ["positive".into()].into_iter().collect(),
            modalities: ["factual".into()].into_iter().collect(), limit: 10, cursor: None };
        let page = b.coordinator.query_facts(&b.handle, &query, None).unwrap();
        assert_eq!(page.facts.len(), 1);
        assert_eq!(page.facts[0].canonical_value.normalized_value, f["normalizedValue"].as_str().unwrap());
        assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies,NOW).unwrap(),
            DerivationDisposition::Retained);
        assert_eq!(visible(&b, &source_id).len(), 1);
        assert_eq!(facts[0].evidence_quote, f["sourceText"].as_str().unwrap());
        assert_eq!(a.extractor.calls.load(Ordering::SeqCst), 1);
        assert_no_echo(&mut b);
    }
}
