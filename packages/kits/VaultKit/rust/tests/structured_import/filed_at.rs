// codechi:test rit
//! Structured import: `filed_at` is stored in epoch milliseconds.

use locus_kit::dataset_handle::IMPORT_EMBEDDING_MODEL_ID;
use vault_kit::DrawerMapping;

use super::support::{import_structured, open_one, structured_note, NOW};

/// Regression: a vault import stores `filed_at` in epoch MILLISECONDS.
/// The bridge passes `NOW` (ms) into `capture_with_mode`, which stores it directly
/// into the millisecond-typed `filed_at` column — no ÷1000 — so it must round-trip
/// as the exact millisecond value, well below PersistenceKit's RFC-3339 year-9999
/// clamp boundary.
#[test]
fn import_filed_at_is_epoch_millis() {
    let (mut coord, handle) = open_one();
    let note = structured_note();
    let mapping = DrawerMapping::new("vaultkit-test", IMPORT_EMBEDDING_MODEL_ID);

    import_structured(&mapping, &note, &mut coord, &handle);

    let drawers = coord
        .recall(
            &handle,
            locus_kit::filter::RecallFrame {
                filter_chain: vec![locus_kit::filter::Filter::Unconfirmed],
                hydration_level: locus_kit::filter::HydrationLevel::Structured,
                limit: Some(100),
                ordering: locus_kit::filter::Ordering::ByEventTimeDesc,
                as_of: None,
                trace_limit: None,
            },
            NOW,
        )
        .expect("recall");
    assert_eq!(drawers.len(), 1, "exactly one drawer must be created");
    let drawer = &drawers[0];
    // NOW is ms (1_765_000_000_000); filed_at must equal it exactly (no ÷1000).
    assert_eq!(
        drawer.filed_at,
        NOW,
        "filed_at must be the epoch-millisecond NOW, stored without conversion"
    );
    // And it must be well below the RFC-3339 year-9999 clamp boundary (ms).
    assert!(
        drawer.filed_at < 253_402_300_799_999,
        "filed_at {} must not be a clamped magnitude",
        drawer.filed_at
    );
}
