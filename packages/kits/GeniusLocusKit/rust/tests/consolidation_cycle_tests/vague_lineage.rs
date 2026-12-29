// codechi:test rit
// Vague recall over the consolidated item: AC-3 K/M bounds, §5.1 fold-in and
// §5.2 defrag.

use genius_locus_kit::brain::consolidation_cycle::ConsolidationConfig;
use locus_kit::drawer_operational::DrawerFeatureFlags;
use uuid::Uuid;

use super::support::{capture_at, consolidated_estate, fingerprint_all, DAY, NOW};

#[test]
fn ac3_vague_recall_bounded_by_k_and_m() {
    let (coord, handle, cluster_ids, _aged, produced) = consolidated_estate();
    assert_eq!(produced, 1);

    let full = coord
        .vague_recall(&handle, "Project Falcon rollout checklist", 8, 8, 32)
        .expect("vague recall");
    assert_eq!(full.vague_hits.len(), 1);
    assert!(full
        .vague_hits
        .iter()
        .all(|d| (d.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) != 0));
    let got: std::collections::BTreeSet<&str> =
        full.constituents.iter().map(|d| d.id.as_str()).collect();
    let want: std::collections::BTreeSet<&str> =
        cluster_ids.iter().map(|s| s.as_str()).collect();
    assert_eq!(got, want, "hop 2 hydrates the full constituent set");

    let k_bound = coord
        .vague_recall(&handle, "Project Falcon rollout checklist", 8, 2, 32)
        .expect("k bound");
    assert_eq!(k_bound.constituents.len(), 2);

    let m_bound = coord
        .vague_recall(&handle, "Project Falcon rollout checklist", 8, 8, 1)
        .expect("m bound");
    assert_eq!(m_bound.constituents.len(), 1);
}

#[test]
fn fold_in_enlarges_the_vague_lineage() {
    let (coord, handle, cluster_ids, aged, produced) = consolidated_estate();
    assert_eq!(produced, 1);

    let fifth = capture_at(
        &coord,
        &handle,
        "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria still owns the Falcon rollout checklist.",
        NOW + 200_000,
    );
    fingerprint_all(&coord, &handle, aged + 3_600_000);

    // Explicit D4 ceiling (configured wins — the ratified alternative to the
    // per-sweep derivation), mirroring the Swift test: the combined-distillate
    // fingerprint sits ~59 bits from a member's per-item fingerprint on this
    // fixture in BOTH ports (word segmentation is space-only with empties
    // dropped in both twins — see SubstrateML distillation_pipeline.rs
    // default_extractor), while unrelated items sit near the ~128-bit random
    // expectation. 90 pins the fold MECHANICS with margin AND fails if the
    // ports' combined renderings ever diverge again.
    let mut config = ConsolidationConfig::default();
    config.hamming_ceiling = Some(90);
    let report = coord
        .consolidation_sweep_report(&handle, aged + 92 * DAY, &config, None)
        .expect("fold sweep");
    assert_eq!(report.fold_ins, 1, "the neighbor folds into the vague item");

    let v2 = coord
        .vague_recall(&handle, "Project Falcon rollout checklist", 8, 8, 32)
        .expect("recall v2");
    assert_eq!(v2.vague_hits.len(), 1, "exactly one ACTIVE vague version");
    let got: std::collections::BTreeSet<&str> =
        v2.constituents.iter().map(|d| d.id.as_str()).collect();
    let mut want: Vec<&str> = cluster_ids.iter().map(|s| s.as_str()).collect();
    want.push(fifth.as_str());
    let want: std::collections::BTreeSet<&str> = want.into_iter().collect();
    assert_eq!(got, want, "the enlarged constituent set hydrates");
}

#[test]
fn defrag_recomposes_without_orphans() {
    let (coord, handle, cluster_ids, aged, produced) = consolidated_estate();
    assert_eq!(produced, 1);
    let hit = coord
        .vague_recall(&handle, "Project Falcon rollout checklist", 8, 8, 32)
        .expect("hit");
    let vague_id = hit.vague_hits.first().expect("vague hit").id.clone();

    // A fractional second discriminates unchanged millisecond forwarding.
    let defrag_at_ms = aged + DAY + 123;
    let report = coord
        .defrag_vague_item(&handle, &vague_id, defrag_at_ms, &ConsolidationConfig::default())
        .expect("defrag");
    // The expunge of the drifted vague row is its one "tombstone" audit event;
    // the reason persisted on that event is the defrag reason.
    let vague_uuid = Uuid::parse_str(&vague_id).expect("vague id is a UUID");
    let events = coord.audit_events(&handle, None, 10_000).expect("audit_events");
    let tombstones: Vec<_> = events
        .iter()
        .filter(|e| e.row_id.0 == vague_uuid.as_u128() && e.verb == "tombstone")
        .collect();
    assert_eq!(tombstones.len(), 1, "defrag expunges the drifted vague row exactly once");
    assert_eq!(tombstones[0].hlc.physical_time, defrag_at_ms);
    assert_eq!(
        tombstones[0].reason.as_deref(),
        Some("defrag: cluster drift exceeded the D10 threshold"),
    );
    assert_eq!(report.new_vague_items, 1, "the reverted pool re-consolidates");

    let rebuilt = coord
        .vague_recall(&handle, "Project Falcon rollout checklist", 8, 8, 32)
        .expect("rebuilt");
    assert_eq!(rebuilt.vague_hits.len(), 1);
    assert_eq!(rebuilt.vague_hits[0].filed_at, defrag_at_ms);
    assert_eq!(rebuilt.vague_hits[0].subject_at, Some(defrag_at_ms));
    assert_eq!(coord.vector_store_for(&handle).expect("vector store")
        .vectors_for_item(&rebuilt.vague_hits[0].id).expect("rebuilt vectors")
        .iter().filter(|v| v.model_id == "distillation-features-v1")
        .map(|v| v.filed_at).collect::<Vec<_>>(), vec![defrag_at_ms]);
    assert_ne!(rebuilt.vague_hits[0].id, vague_id, "drifted vague item expunged");
    let got: std::collections::BTreeSet<&str> =
        rebuilt.constituents.iter().map(|d| d.id.as_str()).collect();
    let want: std::collections::BTreeSet<&str> =
        cluster_ids.iter().map(|s| s.as_str()).collect();
    assert_eq!(got, want, "constituents represented by the rebuilt item");
}
