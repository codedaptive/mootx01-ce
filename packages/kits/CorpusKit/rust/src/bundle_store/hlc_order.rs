// hlc_order.rs: `BundleStore::hlc_order`, the total order of every time-ordered chunk read.

use super::BundleStore;
use persistence_kit::{Column, OrderClause, OrderDirection};

impl BundleStore {
    /// The total order of every time-ordered chunk read: (physical time, logical count, node,
    /// then id). The id makes the order total, so a paged read cannot repeat or skip a chunk
    /// whose stamps tie. Matches `idx_chunks_hlc`.
    pub(super) fn hlc_order() -> Vec<OrderClause> {
        ["physical_time", "logical_count", "node_id", "id"]
            .into_iter()
            .map(|column| OrderClause::new(Column::new("chunks", column), OrderDirection::Ascending))
            .collect()
    }
}
