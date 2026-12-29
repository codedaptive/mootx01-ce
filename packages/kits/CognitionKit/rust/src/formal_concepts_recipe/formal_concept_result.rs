/// One mining result concept with drawer IDs substituted for raw row indices,
/// and the intent as human-readable attribute strings.
#[derive(Debug, Clone, PartialEq)]
pub struct FormalConceptResult {
    /// Intent attributes as "{namespace}.{key}={value}" strings
    /// (e.g. "locus.kind=prose"), sorted ascending.
    pub intent: Vec<String>,
    /// Drawer IDs of the concept's extent, in row-index order.
    pub extent_drawer_ids: Vec<String>,
    /// Number of drawers in the extent.
    pub support: usize,
}
