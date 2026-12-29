//! `believed_drawer`: a lineage's current row among a set of drawers.

use locus_kit::drawer::Drawer;
use uuid::Uuid;

/// The believed drawer of `lineage` among `drawers`: the first row carrying
/// that lineage whose state is currently believed, if there is one.
pub fn believed_drawer<'a>(lineage: Uuid, drawers: impl IntoIterator<Item = &'a Drawer>) -> Option<&'a Drawer> {
    drawers.into_iter().find(|drawer| drawer.lineage_id == lineage && drawer.is_currently_believed())
}
