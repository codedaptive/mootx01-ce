//! `drawer_id_by_lineage`: each exported drawer's lineage to its row `id`.

use locus_kit::drawer::Drawer;
use std::collections::HashMap;
use uuid::Uuid;

/// Each drawer's `lineage_id` to its `id`. When two rows share a lineage, the
/// first in `drawers` is kept, as Swift's `Dictionary(_:uniquingKeysWith:)`
/// keeps the first in recall order.
pub(crate) fn drawer_id_by_lineage(drawers: &[Drawer]) -> HashMap<Uuid, String> {
    let mut map = HashMap::new();
    for drawer in drawers {
        map.entry(drawer.lineage_id).or_insert_with(|| drawer.id.clone());
    }
    map
}
