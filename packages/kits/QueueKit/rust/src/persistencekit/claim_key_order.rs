use persistence_kit::predicate::OrderClause;

use super::PersistenceKitBackend;

impl PersistenceKitBackend {
    pub(super) fn claim_key_order() -> [OrderClause; 3] {
        ["physical_time", "logical_count", "node_id"].map(|name| OrderClause::ascending(Self::col(name)))
    }
}
