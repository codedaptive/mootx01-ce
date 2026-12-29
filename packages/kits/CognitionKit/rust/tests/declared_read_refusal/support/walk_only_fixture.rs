use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;
use locus_kit::tunnel::Tunnel;
use uuid::Uuid;

use super::{capture_at, Estate, FILLERS, NOW, WING};

/// The walk-only fixture: the walk target in
/// room "archive" filed first (with `target_sensitivity`), then `FILLERS`
/// drawers and the anchor, all `Normal`, then one tunnel anchor → target.
/// Returns `(anchor, target)`.
pub(crate) fn walk_only_fixture(estate: &Estate, target_sensitivity: AdjectiveSensitivity) -> (Drawer, Drawer) {
    let target = capture_at(
        estate,
        NOW,
        "archive",
        "garden furniture catalogue for the spring sale",
        target_sensitivity,
    );
    for i in 0..FILLERS {
        capture_at(
            estate,
            NOW + 1 + i as i64,
            "daybook",
            &format!("daybook entry number {i} about the weekly errands"),
            AdjectiveSensitivity::Normal,
        );
    }
    let anchor = capture_at(
        estate,
        NOW + 1 + FILLERS as i64,
        "ledger",
        "ledger reconciliation closed the March batch",
        AdjectiveSensitivity::Normal,
    );
    let mut tunnel = Tunnel::new(
        Uuid::from_u128(0x7001).to_string(),
        WING.to_string(),
        "ledger".to_string(),
        WING.to_string(),
        "archive".to_string(),
        "bridge".to_string(),
        "alice".to_string(),
        NOW,
    );
    tunnel.source_drawer_id = Some(anchor.id.clone());
    tunnel.target_drawer_id = Some(target.id.clone());
    estate.store.add_tunnel(&tunnel).unwrap();
    (anchor, target)
}
