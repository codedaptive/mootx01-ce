//! Shared helper for the operational bitmap conformance tests.

use locus_kit::drawer::Drawer;

/// Helper that matches the `sample()` pattern in `drawer_operational/tests.rs` unit tests.
pub(super) fn conformance_drawer(operational_bitmap: i64) -> Drawer {
    let mut d = Drawer::new("conf-d1", "content", "test-parent", "test", 1_700_000_000, "test-v1");
    d.operational_bitmap = operational_bitmap;
    d
}
