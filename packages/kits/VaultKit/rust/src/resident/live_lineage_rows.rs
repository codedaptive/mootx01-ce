//! `live_lineage_rows`: a lineage's rows that are not tombstoned.

use locus_kit::{adjectives::State, drawer::Drawer};
use uuid::Uuid;

/// The rows of `lineage` among `drawers` with no tombstone timestamp and not in
/// the tombstoned state, in their order.
pub(super) fn live_lineage_rows(lineage: Uuid, drawers: &[Drawer]) -> impl Iterator<Item = &Drawer> {
    drawers
        .iter()
        .filter(move |row| row.lineage_id == lineage && row.tombstoned_at.is_none() && row.state() != State::Tombstoned)
}
