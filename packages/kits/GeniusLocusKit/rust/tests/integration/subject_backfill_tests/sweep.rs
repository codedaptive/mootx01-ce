// The sweep with a registered producer: bounded batches drain the debt, and a
// tiered producer regenerates the deterministic tiers but never ai-v1.

use std::sync::Arc;

use genius_locus_kit::{DrainStatus, SubjectProducer, SubjectProducerError};

use super::support::{open_estate, seed_debt, NOW};

/// Deterministic stub: derives a valid register subject from the
/// content's first line.
struct StubProducer;
impl SubjectProducer for StubProducer {
    fn pipeline_version(&self) -> &str { "stub-v1" }
    fn subject_for_content(&self, content: &str) -> Result<String, SubjectProducerError> {
        Ok(content.lines().next().unwrap_or("").chars().take(120).collect())
    }
}

#[test]
fn sweep_drains_debt_with_registered_producer_and_lane_renders() {
    let (mut coord, handle) = open_estate();
    seed_debt(&coord, &handle, 5);
    {
        let estate = coord.estate_for(&handle).unwrap();
        assert_eq!(estate.count_subject_debt().unwrap(), 5);
    }
    coord
        .register_subject_producer(&handle, Arc::new(StubProducer))
        .expect("register must succeed");
    // Lane renders once the rider is registered, pending = debt.
    let drains = coord.drain_statuses_at(&handle, NOW).expect("drain_statuses");
    let lane = drains
        .iter()
        .find(|d| d.name == DrainStatus::SUBJECT_BACKFILL_NAME)
        .expect("lane must render with a rider");
    assert_eq!(lane.pending, 5);
    assert_eq!(lane.detail.as_deref(), Some("pipeline: stub-v1, refused: 0"));

    // Bounded batch: limit 3 writes 3, leaves 2.
    let first = coord.subject_backfill_sweep(&handle, 3, NOW + 10).unwrap();
    assert_eq!(first.written, 3);
    assert_eq!(first.skipped_inadmissible, 0);
    assert_eq!(first.remaining_debt, 2);
    // Settled-skip is structural: the second sweep drains the REST.
    let second = coord.subject_backfill_sweep(&handle, 10, NOW + 20).unwrap();
    assert_eq!(second.written, 2);
    assert_eq!(second.remaining_debt, 0);
    // Provenance: every written subject carries the producer's tier.
    let estate = coord.estate_for(&handle).unwrap();
    let stamped = estate
        .all_drawers()
        .unwrap()
        .into_iter()
        .filter(|d| d.subject_pipeline_version.as_deref() == Some("stub-v1"))
        .count();
    assert_eq!(stamped, 5);
    // Idempotent rerun: nothing left to enumerate.
    let third = coord.subject_backfill_sweep(&handle, 10, NOW + 30).unwrap();
    assert_eq!(third.written, 0);
}

/// Producer with regeneration tiers — regenerates the
/// deterministic tiers, never ai-v1. Twin of Swift TieredStubProducer.
struct TieredStubProducer;
impl SubjectProducer for TieredStubProducer {
    fn pipeline_version(&self) -> &str { "tiered-stub-v1" }
    fn subject_for_content(&self, content: &str) -> Result<String, SubjectProducerError> {
        Ok(content.lines().next().unwrap_or("").chars().take(120).collect())
    }
    fn regenerates_pipelines(&self) -> Vec<String> {
        vec!["consolidation-v1".to_string(), "seed-v1".to_string()]
    }
}

#[test]
fn tiered_sweep_regenerates_below_tiers_and_never_ai_v1() {
    let (mut coord, handle) = open_estate();
    // One NULL row.
    seed_debt(&coord, &handle, 1);
    // One ai-v1 row (subject at capture) and one consolidation-v1 row.
    let ai_id = {
        use locus_kit::drawer_operational::CaptureChannel;
        use locus_kit::estate_types::LatticeAnchor;
        use locus_kit::frames::CaptureFrame;
        let mut frame = CaptureFrame::new(
            "Filing-AI authored row.",
            CaptureChannel::Typed,
            "backfill-tests",
            LatticeAnchor::udc("000"),
            "subject-backfill-tests",
            "test-model-v1",
        );
        frame.subject = Some("Filing-AI subject stays untouched.".to_string());
        coord.capture(&handle, frame, NOW).unwrap().id
    };
    let cons_id = {
        use locus_kit::drawer_operational::CaptureChannel;
        use locus_kit::estate_types::LatticeAnchor;
        use locus_kit::frames::CaptureFrame;
        let frame = CaptureFrame::new(
            "Deterministic writer row.",
            CaptureChannel::Typed,
            "backfill-tests",
            LatticeAnchor::udc("000"),
            "subject-backfill-tests",
            "test-model-v1",
        );
        let id = coord.capture(&handle, frame, NOW).unwrap().id;
        let estate = coord.estate_for(&handle).unwrap();
        estate
            .set_subject_representation(&id, "Deterministic vague subject.", "consolidation-v1", NOW + 1)
            .unwrap();
        id
    };

    coord
        .register_subject_producer(&handle, Arc::new(TieredStubProducer))
        .unwrap();
    let report = coord.subject_backfill_sweep(&handle, 10, NOW + 10).unwrap();
    assert_eq!(report.written, 2, "NULL + consolidation-v1 regenerate: {report:?}");
    assert_eq!(report.remaining_debt, 0);

    let estate = coord.estate_for(&handle).unwrap();
    let after = estate.all_drawers().unwrap();
    let by_id: std::collections::BTreeMap<&str, &locus_kit::drawer::Drawer> =
        after.iter().map(|d| (d.id.as_str(), d)).collect();
    assert_eq!(
        by_id[ai_id.as_str()].subject_pipeline_version.as_deref(),
        Some("ai-v1"),
        "ai-v1 outranks the model — never overwritten"
    );
    assert_eq!(
        by_id[ai_id.as_str()].subject.as_deref(),
        Some("Filing-AI subject stays untouched.")
    );
    assert_eq!(
        by_id[cons_id.as_str()].subject_pipeline_version.as_deref(),
        Some("tiered-stub-v1")
    );
}
