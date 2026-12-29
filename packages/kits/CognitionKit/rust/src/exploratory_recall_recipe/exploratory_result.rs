/// One recalled drawer from an exploratory walk: the drawer id and its
/// visit count (the number of walk steps that landed there). The recipe
/// returns these in descending visit-count order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExploratoryResult {
    /// The drawer's UUID string id (substrate vocabulary; matches `Drawer.id`).
    pub drawer_id: String,
    /// Number of walk steps that landed on this drawer (visit count).
    pub visit_count: u64,
}
