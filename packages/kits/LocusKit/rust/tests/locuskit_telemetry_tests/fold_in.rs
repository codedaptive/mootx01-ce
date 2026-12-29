// codechi:test rit
//! `fold_in` emits metrics stamped in epoch seconds.
//!
//! §7 Event emission — Estate::capture / capture_tunnel / capture_batch
//!
//! This test reads the Metric samples that `Estate::fold_in_transactionally`
//! (estate_verbs/consolidation.rs) leaves through the DrawerStoreCore layer; it asserts no
//! StatSample::Event.

use std::sync::Arc;

use intellectus_lib::{Intellectus, StatSample};
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::drawer_store::DrawerStore;
use uuid::Uuid;

use crate::serial::global_lock;
use super::support::{CapturingSink, TelemetryReset, capture_frame_with_content, make_estate_with_store};

/// Estate::fold_in_transactionally emits capture_latency_ms and capture_count
/// per estate, and each carries ts equal to the caller's now in epoch seconds
/// (now = 1_700_000_000_500 ms gives ts = 1_700_000_000.5). The prior is seeded
/// and the constituents captured before the sink is installed, so only the
/// fold-in emission is counted.
#[test]
fn fold_in_emits_metrics_with_epoch_seconds_timestamp() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let (estate, store) = make_estate_with_store();
    let estate_tag = estate.estate_uuid().to_string();
    let now: i64 = 1_700_000_000_500;
    let constituents: Vec<Drawer> = (0..3)
        .map(|i| {
            estate
                .capture(capture_frame_with_content(&format!("constituent {i}")), now)
                .expect("constituent capture must succeed")
        })
        .collect();
    let parent = constituents[0].parent_node_id.clone();
    let mut prior = Drawer::new(
        Uuid::new_v4().to_string(), "prior vague", parent.as_str(), "fold-in-actor", now, "test-model-v1",
    );
    prior.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
    store.add_drawer(&prior, now).expect("prior seed must succeed");
    let mut v2 = Drawer::new(
        Uuid::new_v4().to_string(), "enlarged vague", parent.as_str(), "fold-in-actor", now, "test-model-v1",
    );
    v2.lineage_id = prior.lineage_id;
    v2.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
    // adjective bits 6-11 hold AdjectiveSensitivity: raw 32 is Restricted.
    v2.adjective_bitmap |= 32 << 6;
    // provenance bits 0-5 hold SourceType: raw 8 is AmbientSample.
    v2.provenance = 1 << 3;
    let ids: Vec<&str> = constituents.iter().map(|d| d.id.as_str()).collect();

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    estate
        .fold_in_transactionally(&v2, &prior.id, &ids, "fold-caller", now)
        .expect("Estate::fold_in_transactionally must succeed");

    for name in [
        "locuskit.drawer.capture_latency_ms",
        "locuskit.drawer.capture_count",
    ] {
        let metrics = sink.samples_for_estate(name, &estate_tag);
        assert_eq!(
            metrics.len(), 1,
            "Estate::fold_in_transactionally must emit exactly one {} metric for estate {}",
            name, estate_tag
        );
        if let Some(StatSample::Metric { ts, .. }) = metrics.first() {
            assert_eq!(
                *ts, 1_700_000_000.5,
                "{} ts must be the caller's now in epoch seconds", name
            );
        } else {
            panic!("Expected StatSample::Metric; got {:?}", metrics.first());
        }
    }
}
