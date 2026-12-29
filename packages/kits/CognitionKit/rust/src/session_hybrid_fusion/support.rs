//! Test setup for session_hybrid_fusion: the millisecond clock anchor and a minimal drawer builder.

use locus_kit::drawer::Drawer;

// Millisecond epoch anchor for tests. 1_000_000 * 1000 = 1_000_000_000 ms.
pub(super) const NOW_MS: i64 = 1_000_000_000;

/// Build a minimal Drawer with the given id, event_time, and provenance.
pub(super) fn make_drawer(id: &str, event_time_ms: i64, provenance: i64) -> Drawer {
    let mut d = Drawer::new(
        id.to_string(),
        id.to_string(),    // content (unused in boost logic)
        "room-1",
        "user",
        event_time_ms,     // filed_at (event_time is set = filed_at by default)
        "test-v1",
    );
    d.event_time = event_time_ms;
    d.provenance = provenance;
    d
}
