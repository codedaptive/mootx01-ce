// codechi:test rit
// The sweep act with its AC-5 surface, idempotence, the D5 minimum and the
// D3 quiet gate.

use genius_locus_kit::brain::consolidation_cycle::ConsolidationConfig;
use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::recall_trace_item::RecallTraceItem;
use persistence_kit::timestamp::format_iso8601;
use uuid::Uuid;

use super::support::{
    capture_at, consolidated_estate, fingerprint_all, open_one, CLUSTER_BODIES, DAY,
    DISTINCT_BODIES, NOW,
};

#[test]
fn sweep_consolidates_cluster_and_marks_constituents() {
    let (coord, handle, cluster_ids, _aged, produced) = consolidated_estate();
    assert_eq!(produced, 1, "exactly the one similar cluster consolidates");

    // AC-5 surface: constituents remain fetchable, non-vague, bit-21 marked.
    for cid in &cluster_ids {
        let ids: Vec<&str> = vec![cid.as_str()];
        let rows = coord
            .get_drawers(&handle, &ids)
            .expect("get drawers");
        let d = rows.first().expect("constituent row present");
        assert_ne!(d.operational_bitmap & DrawerFeatureFlags::REPRESENTED_BY_VAGUE, 0);
        assert_eq!(d.operational_bitmap & DrawerFeatureFlags::IS_VAGUE, 0);
        assert!(!d.content.is_empty());
    }
    let rows = coord.estate_for(&handle).expect("estate").all_drawers().expect("drawers");
    let vague = rows.iter().find(|d| d.operational_bitmap & DrawerFeatureFlags::IS_VAGUE != 0)
        .expect("consolidated drawer");
    // Complete source bodies retain grammar and document boundaries.
    let rendered: std::collections::BTreeSet<&str> = vague.content.split("\n\n").collect();
    let original: std::collections::BTreeSet<&str> = CLUSTER_BODIES.into_iter().collect();
    assert_eq!(rendered, original);
}

#[test]
fn sweep_is_idempotent() {
    let (coord, handle, _ids, aged, produced) = consolidated_estate();
    assert_eq!(produced, 1);
    let second = coord
        .consolidation_sweep(&handle, aged + 3_600_000, &ConsolidationConfig::default(), None)
        .expect("second sweep");
    assert_eq!(second, 0, "re-running the sweep must not re-consolidate");
}

#[test]
fn d5_minimum_cluster_size_holds() {
    let (coord, handle) = open_one();
    for (i, body) in CLUSTER_BODIES[..2].iter().enumerate() {
        let _ = capture_at(&coord, &handle, body, NOW + i as i64 * 1000);
    }
    for (i, body) in DISTINCT_BODIES.iter().enumerate() {
        let _ = capture_at(&coord, &handle, body, NOW + (100 + i as i64) * 1000);
    }
    fingerprint_all(&coord, &handle, NOW);
    let produced = coord
        .consolidation_sweep(&handle, NOW + 91 * DAY, &ConsolidationConfig::default(), None)
        .expect("sweep");
    assert_eq!(produced, 0);
}

#[test]
fn d3_recent_recall_blocks_consolidation() {
    let (coord, handle) = open_one();
    let mut ids = Vec::new();
    for (i, body) in CLUSTER_BODIES.iter().enumerate() {
        ids.push(capture_at(&coord, &handle, body, NOW + i as i64 * 1000));
    }
    fingerprint_all(&coord, &handle, NOW);
    let aged = NOW + 91 * DAY;
    // Two hot members drop the 4-cluster below D5 (one would leave 3,
    // which correctly still consolidates) — twin of the Swift arithmetic.
    let mk = |target: &String, at: i64| {
        RecallTraceItem::new(Uuid::new_v4().to_string(), target.clone(), format_iso8601(at), None, 0)
    };
    coord
        .insert_recall_traces_at(&handle, &[mk(&ids[0], aged - DAY), mk(&ids[1], aged - DAY / 2)], aged)
        .expect("seed traces");
    let produced = coord
        .consolidation_sweep(&handle, aged, &ConsolidationConfig::default(), None)
        .expect("sweep");
    assert_eq!(produced, 0, "two hot members shrink the cluster below D5");
}
