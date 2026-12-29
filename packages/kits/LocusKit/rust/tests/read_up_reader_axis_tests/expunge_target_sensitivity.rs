// codechi:test zit
//! Vector 1: the expunge target's sensitivity is read up against every ceiling.

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use super::support::*;

// --- expunge: the target's sensitivity, read up -----------------------------

/// The declared living state raws (Cluster A). Only these are expunged by the
/// target-sensitivity vector.
const LIVING_STATES: [i64; 3] = [0, 1, 2];

/// Vector 1. A live target at sensitivity raw `s` is skipped (not tombstoned,
/// row unchanged, one skipped above the unlock) iff its tier read up is above the
/// caller's ceiling. Otherwise it is tombstoned and scrubbed. Under every ceiling
/// below Secret, raws 33-63 are skipped.
#[test]
fn expunge_target_sensitivity_is_read_up_against_every_ceiling() {
    let mut mismatches = Vec::new();
    for (label, ceiling_raw) in TIERS {
        let ceiling = AdjectiveSensitivity::from_raw(ceiling_raw);
        for state in LIVING_STATES {
            // Each independent state/ceiling sweep has 64 distinct lineages. Batch
            // their capture once; no case needs earlier sweeps' rows or Merkle rollups.
            let f = fixture("r128-target");
            let frames = RAW_RANGE.map(|raw| {
                let mut frame = CaptureFrame::new(
                    format!("r128 target {label} state {state} raw {raw}"),
                    CaptureChannel::Typed, "r128", LatticeAnchor::udc("004"), "test-agent", "test-v1",
                );
                frame.capture_date = Some(NOW + raw);
                frame
            }).collect();
            let targets = f.estate.capture_batch(frames, NOW).expect("capture target sweep");
            assert_eq!(targets.len(), RAW_RANGE.count(), "the batch supplies every sensitivity raw");
            for (raw, target) in RAW_RANGE.zip(targets) {
                let id = target.id;
                set_access(&f, &id, state, raw);
                let before = before_state(&f, &id);
                let skip = tier_up(raw) > ceiling_raw;
                let observed = expunge_view(&f, &id, ceiling, NOW + 10_000 + raw, &before);
                let expected = if skip { skipped_view() } else { tombstoned_view() };
                if observed != Ok(expected.clone()) {
                    mismatches.push(format!(
                        "ceiling {label}, state {state}, sensitivity raw {raw}: observed {observed:?}, expected {expected:?}"
                    ));
                }
            }
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
